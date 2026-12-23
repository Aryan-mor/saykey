//! Typing and pasting through the remote-desktop portal, which also carries the clipboard. The user
//! allows it once; the desktop then gives out a token that opens it again without asking.

use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Duration;

use ashpd::desktop::clipboard::{Clipboard, RequestClipboardOptions, SetSelectionOptions};
use ashpd::desktop::remote_desktop::{
    DeviceType, KeyState, NotifyKeyboardKeycodeOptions, NotifyKeyboardKeysymOptions, RemoteDesktop,
    SelectDevicesOptions, StartOptions,
};
use ashpd::desktop::{CreateSessionOptions, PersistMode, Session};
use futures_util::StreamExt;
use tokio::time::sleep;

use super::{register, runtime, wait};
use crate::linux::keymap;
use crate::types::PlatformError;

/// Clipboard contents by MIME type.
pub type Offer = Vec<(String, Arc<[u8]>)>;

const TOKEN_FILE: &str = "typing-permission";
/// evdev codes; the desktop looks keys up by position, so they work in every layout.
const KEY_LEFTCTRL: i32 = 29;
const KEY_V: i32 = 47;
const KEY_ENTER: i32 = 28;
const KEY_SPACE: i32 = 57;
const BETWEEN_KEYS: Duration = Duration::from_millis(4);
const TEXT_TYPES: [&str; 4] = ["text/plain;charset=utf-8", "text/plain", "UTF8_STRING", "STRING"];
/// What a snapshot keeps. Apps offer many more types, but these are enough to paste anywhere.
const KEPT_TYPES: [&str; 7] = [
    "text/plain;charset=utf-8",
    "text/plain",
    "UTF8_STRING",
    "text/html",
    "text/uri-list",
    "image/png",
    "x-special/gnome-copied-files",
];

struct Remote {
    desktop: RemoteDesktop,
    session: Session<RemoteDesktop>,
    clipboard: Option<Clipboard>,
}

static REMOTE: Mutex<Option<Arc<Remote>>> = Mutex::new(None);
static OPENING: AtomicBool = AtomicBool::new(false);
static TOKEN_PATH: OnceLock<PathBuf> = OnceLock::new();
/// What we put on the clipboard; apps ask for it when they paste.
static OFFERED: Mutex<Offer> = Mutex::new(Vec::new());
/// The types another app put there.
static AVAILABLE: Mutex<Vec<String>> = Mutex::new(Vec::new());
static OWNER_CHANGES: AtomicU32 = AtomicU32::new(0);

fn locked<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn current() -> Result<Arc<Remote>, PlatformError> {
    locked(&REMOTE).clone().ok_or(PlatformError::NotAllowed)
}

pub fn is_open() -> bool {
    locked(&REMOTE).is_some()
}

pub fn has_clipboard() -> bool {
    locked(&REMOTE).as_ref().is_some_and(|r| r.clipboard.is_some())
}

/// How often another app has taken the clipboard over.
pub fn owner_changes() -> u32 {
    OWNER_CHANGES.load(Ordering::Relaxed)
}

fn saved_token() -> Option<String> {
    let token = std::fs::read_to_string(TOKEN_PATH.get()?).ok()?;
    Some(token.trim().to_string()).filter(|t| !t.is_empty())
}

fn save_token(token: Option<&str>) {
    let Some(path) = TOKEN_PATH.get() else { return };
    // Each token works once.
    let saved = match token {
        Some(token) => std::fs::write(path, token),
        None => std::fs::remove_file(path),
    };
    if let Err(e) = saved {
        log::warn!("the typing permission was not saved: {e}");
    }
}

pub fn init(data_dir: &Path) {
    let _ = TOKEN_PATH.set(data_dir.join(TOKEN_FILE));
    if saved_token().is_some() {
        open_in_background();
    }
}

/// Opens the portal unless it is open or being opened. Without a token the desktop asks the user.
pub fn open_in_background() {
    if is_open() || OPENING.swap(true, Ordering::AcqRel) {
        return;
    }
    let Ok(runtime) = runtime() else {
        OPENING.store(false, Ordering::Release);
        return;
    };
    runtime.spawn(async {
        register().await;
        match open().await {
            Ok(remote) => {
                let remote = Arc::new(remote);
                *locked(&REMOTE) = Some(Arc::clone(&remote));
                log::info!("the desktop allows typing");
                OPENING.store(false, Ordering::Release);
                serve(&remote).await;
                *locked(&REMOTE) = None;
                log::warn!("the desktop took back the permission to type");
            }
            Err(e) => {
                OPENING.store(false, Ordering::Release);
                log::warn!("typing is not allowed: {e}");
            }
        }
    });
}

async fn open() -> Result<Remote, ashpd::Error> {
    let desktop = RemoteDesktop::new().await?;
    let session = desktop.create_session(CreateSessionOptions::default()).await?;
    let token = saved_token();
    let devices = SelectDevicesOptions::default()
        .set_devices(DeviceType::KEYBOARD)
        .set_persist_mode(PersistMode::ExplicitlyRevoked)
        .set_restore_token(token.as_deref());
    desktop.select_devices(&session, devices).await?.response()?;
    let clipboard = match Clipboard::new().await {
        Ok(c) => c
            .request(&session, RequestClipboardOptions::default())
            .await
            .map(|()| c)
            .ok(),
        Err(_) => None,
    };
    let answer = desktop
        .start(&session, None, StartOptions::default())
        .await?
        .response()?;
    save_token(answer.restore_token());
    Ok(Remote {
        desktop,
        session,
        clipboard: clipboard.filter(|_| answer.is_clipboard_enabled()),
    })
}

/// Answers for the clipboard until the session ends.
async fn serve(remote: &Arc<Remote>) {
    let Ok(closed) = remote.session.receive_closed().await else {
        return;
    };
    let mut closed = Box::pin(closed);
    let tasks = remote.clipboard.is_some().then(|| {
        let (transfers, changes) = (Arc::clone(remote), Arc::clone(remote));
        [
            tokio::spawn(async move { serve_pastes(&transfers).await }),
            tokio::spawn(async move { follow_owner(&changes).await }),
        ]
    });
    closed.next().await;
    for task in tasks.into_iter().flatten() {
        task.abort();
    }
}

async fn serve_pastes(remote: &Remote) {
    let Some(clipboard) = &remote.clipboard else {
        return;
    };
    let Ok(requests) = clipboard.receive_selection_transfer::<RemoteDesktop>().await else {
        return;
    };
    let mut requests = Box::pin(requests);
    while let Some((_, mime, serial)) = requests.next().await {
        let data = locked(&OFFERED)
            .iter()
            .find(|(m, _)| *m == mime)
            .map(|(_, data)| Arc::clone(data));
        let written = match (data, clipboard.selection_write(&remote.session, serial).await) {
            (Some(data), Ok(fd)) => write_all(OwnedFd::from(fd), data).await,
            _ => false,
        };
        let _ = clipboard
            .selection_write_done(&remote.session, serial, written)
            .await;
    }
}

async fn write_all(fd: OwnedFd, data: Arc<[u8]>) -> bool {
    let write = move || File::from(fd).write_all(&data).is_ok();
    tokio::task::spawn_blocking(write).await.unwrap_or(false)
}

async fn follow_owner(remote: &Remote) {
    let Some(clipboard) = &remote.clipboard else {
        return;
    };
    let Ok(changes) = clipboard.receive_selection_owner_changed::<RemoteDesktop>().await else {
        return;
    };
    let mut changes = Box::pin(changes);
    while let Some((_, change)) = changes.next().await {
        if change.session_is_owner() != Some(true) {
            *locked(&AVAILABLE) = change.mime_types().to_vec();
            OWNER_CHANGES.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// `text` for every type apps ask for, with KDE's mark for contents a clipboard manager must not keep.
pub fn private_text(text: &str) -> Offer {
    let data: Arc<[u8]> = Arc::from(text.as_bytes());
    let mut offer: Offer = TEXT_TYPES
        .iter()
        .map(|t| ((*t).to_string(), Arc::clone(&data)))
        .collect();
    offer.push(("x-kde-passwordManagerHint".into(), Arc::from(&b"secret"[..])));
    offer
}

/// Puts `offer` on the clipboard.
pub fn offer(offer: Offer) -> Result<(), PlatformError> {
    let remote = current()?;
    let types: Vec<String> = offer.iter().map(|(mime, _)| mime.clone()).collect();
    (*locked(&AVAILABLE)).clone_from(&types);
    *locked(&OFFERED) = offer;
    wait(async move {
        let Some(clipboard) = &remote.clipboard else {
            return Ok(());
        };
        let types: Vec<&str> = types.iter().map(String::as_str).collect();
        let options = SetSelectionOptions::default().set_mime_types(&types);
        clipboard.set_selection(&remote.session, options).await
    })
}

/// Everything worth keeping on the clipboard; `None` if that is nothing or over `max_bytes`.
pub fn read_clipboard(max_bytes: usize) -> Result<Option<Offer>, PlatformError> {
    let remote = current()?;
    let types: Vec<String> = locked(&AVAILABLE)
        .iter()
        .filter(|t| KEPT_TYPES.contains(&t.as_str()))
        .cloned()
        .collect();
    let mut offer = Offer::new();
    let mut left = max_bytes;
    for mime in types {
        let Some(data) = read_type(&remote, mime.clone(), left + 1)? else {
            continue;
        };
        if data.len() > left {
            log::warn!("clipboard over {max_bytes} bytes; it will not be restored");
            return Ok(None);
        }
        left -= data.len();
        offer.push((mime, Arc::from(data)));
    }
    Ok((!offer.is_empty()).then_some(offer))
}

fn read_type(remote: &Arc<Remote>, mime: String, limit: usize) -> Result<Option<Vec<u8>>, PlatformError> {
    let remote = Arc::clone(remote);
    wait(async move {
        let Some(clipboard) = &remote.clipboard else {
            return Ok(None);
        };
        let fd = OwnedFd::from(clipboard.selection_read(&remote.session, &mime).await?);
        let read = move || {
            let mut data = Vec::new();
            let read = File::from(fd).take(limit as u64).read_to_end(&mut data);
            read.is_ok().then_some(data)
        };
        Ok(tokio::task::spawn_blocking(read).await.ok().flatten())
    })
}

enum Key {
    Code(i32),
    Symbol(i32),
}

async fn send(remote: &Remote, key: &Key, state: KeyState) -> Result<(), ashpd::Error> {
    let Remote { desktop, session, .. } = remote;
    match *key {
        Key::Code(code) => {
            desktop
                .notify_keyboard_keycode(session, code, state, NotifyKeyboardKeycodeOptions::default())
                .await
        }
        Key::Symbol(symbol) => {
            desktop
                .notify_keyboard_keysym(session, symbol, state, NotifyKeyboardKeysymOptions::default())
                .await
        }
    }
}

/// Ctrl+V. Wayland does not tell which app is focused, so terminals get it too.
pub fn paste() -> Result<(), PlatformError> {
    let remote = current()?;
    wait(async move {
        let (ctrl, v) = (Key::Code(KEY_LEFTCTRL), Key::Code(KEY_V));
        send(&remote, &ctrl, KeyState::Pressed).await?;
        let pressed = send(&remote, &v, KeyState::Pressed).await;
        let released = send(&remote, &v, KeyState::Released).await;
        // Always let go of Ctrl: left down, it would change every key the user presses.
        send(&remote, &ctrl, KeyState::Released).await?;
        pressed.and(released)
    })
}

fn key_of(c: char) -> Key {
    match c {
        '\n' => Key::Code(KEY_ENTER),
        ' ' => Key::Code(KEY_SPACE),
        c => Key::Symbol(keymap::keysym_of(c) as i32),
    }
}

pub fn type_text(text: &str) -> Result<(), PlatformError> {
    let remote = current()?;
    let keys: Vec<Key> = text.chars().filter(|&c| c != '\r').map(key_of).collect();
    // In parts, so that long texts do not run into the time limit for an answer.
    let mut keys = keys.into_iter().peekable();
    while keys.peek().is_some() {
        let part: Vec<Key> = keys.by_ref().take(100).collect();
        let remote = Arc::clone(&remote);
        wait(async move {
            for key in &part {
                send(&remote, key, KeyState::Pressed).await?;
                send(&remote, key, KeyState::Released).await?;
                sleep(BETWEEN_KEYS).await;
            }
            Ok(())
        })?;
    }
    Ok(())
}
