//! Sends keys through the `XTEST` extension.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::thread::sleep;
use std::time::{Duration, Instant};

use x11rb::connection::Connection as _;
use x11rb::protocol::xkb::{self, ConnectionExt as _};
use x11rb::protocol::xproto::{ConnectionExt as _, KEY_PRESS_EVENT, KEY_RELEASE_EVENT, Keycode};
use x11rb::protocol::xtest::ConnectionExt as _;

use super::keys::Keys;
use super::{X11, shared, window};
use crate::linux::{keymap, os_err};
use crate::types::PlatformError;

const VK_RETURN: u16 = 0x0D;
const VK_LSHIFT: u16 = 0xA0;
const VK_LCONTROL: u16 = 0xA2;
const MODIFIERS: [u16; 8] = [0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0x5B, 0x5C];
/// evdev's `KEY_V`, for layouts without a Latin V: apps then look the key up by position.
const V_POSITION: Keycode = 47 + keymap::X11_OFFSET;
/// How long apps need to notice a changed keyboard mapping.
const MAPPING_SETTLE: Duration = Duration::from_millis(40);
const BETWEEN_KEYS: Duration = Duration::from_millis(2);

/// Terminals use Ctrl+V for something else.
const TERMINALS: [&str; 16] = [
    "alacritty",
    "deepin-terminal",
    "foot",
    "ghostty",
    "gnome-terminal-server",
    "kgx",
    "kitty",
    "konsole",
    "lxterminal",
    "mate-terminal",
    "ptyxis",
    "qterminal",
    "terminology",
    "tilix",
    "wezterm-gui",
    "xfce4-terminal",
];
/// Terminals that cannot paste the clipboard with a shortcut.
const NO_PASTE: [&str; 4] = ["rxvt", "st", "urxvt", "xterm"];

/// Keys just sent, so the hook can tell them from the user's: `XTEST` input carries no mark.
static SENT: Mutex<Vec<(Keycode, bool, Instant)>> = Mutex::new(Vec::new());
const SENT_LIFETIME: Duration = Duration::from_secs(1);

/// Whether this key event is one we sent (each counts once).
pub fn was_ours(key: Keycode, down: bool) -> bool {
    let mut sent = SENT.lock().unwrap_or_else(PoisonError::into_inner);
    sent.retain(|(_, _, at)| at.elapsed() < SENT_LIFETIME);
    let found = sent.iter().position(|&(k, d, _)| (k, d) == (key, down));
    found.map(|i| sent.remove(i)).is_some()
}

fn send(x: &X11, key: Keycode, down: bool) -> Result<(), PlatformError> {
    {
        let mut sent = SENT.lock().unwrap_or_else(PoisonError::into_inner);
        sent.retain(|(_, _, at)| at.elapsed() < SENT_LIFETIME);
        sent.push((key, down, Instant::now()));
    }
    let kind = if down { KEY_PRESS_EVENT } else { KEY_RELEASE_EVENT };
    x.conn
        .xtest_fake_input(kind, key, x11rb::CURRENT_TIME, x11rb::NONE, 0, 0, 0)
        .map_err(os_err)?;
    Ok(())
}

/// Presses `keys` in order and releases them in reverse.
fn combination(x: &X11, keys: &[Keycode]) -> Result<(), PlatformError> {
    for &key in keys {
        send(x, key, true)?;
    }
    for &key in keys.iter().rev() {
        send(x, key, false)?;
    }
    x.conn.flush().map_err(os_err)
}

fn key_for(keys: &Keys, vk: u16) -> Result<Keycode, PlatformError> {
    keys.with_vk(vk)
        .next()
        .ok_or(PlatformError::Unsupported("the keyboard has no such key"))
}

/// Presses a key that means nothing.
pub fn tap_spare_key() -> Result<(), PlatformError> {
    let x = shared()?;
    match Keys::load(x)?.spare().first() {
        Some(&key) => combination(x, &[key]),
        None => Ok(()),
    }
}

fn held(x: &X11, candidates: &[Keycode]) -> Result<Vec<Keycode>, PlatformError> {
    let state = x.conn.query_keymap().map_err(os_err)?.reply().map_err(os_err)?;
    let is_down = |k: &Keycode| state.keys[usize::from(k / 8)] & (1 << (k % 8)) != 0;
    Ok(candidates.iter().copied().filter(is_down).collect())
}

pub fn release_modifiers(wait: Duration) -> Result<(), PlatformError> {
    let x = shared()?;
    let keys = Keys::load(x)?;
    let modifiers: Vec<Keycode> = MODIFIERS.iter().flat_map(|&vk| keys.with_vk(vk)).collect();
    let until = Instant::now() + wait;
    let mut down = held(x, &modifiers)?;
    while !down.is_empty() && Instant::now() < until {
        sleep(Duration::from_millis(5));
        down = held(x, &modifiers)?;
    }
    if down.is_empty() {
        return Ok(());
    }
    tap_spare_key()?;
    for key in down {
        send(x, key, false)?;
    }
    x.sync()
}

/// Ctrl+V, or Ctrl+Shift+V in a terminal.
pub fn paste() -> Result<(), PlatformError> {
    let exe = window::foreground().and_then(|f| f.exe).unwrap_or_default();
    if NO_PASTE.contains(&exe.as_str()) {
        return Err(PlatformError::Unsupported("this terminal has no paste shortcut"));
    }
    let x = shared()?;
    let keys = Keys::load(x)?;
    let v = keys.typing(u32::from(b'v'), 0).map_or(V_POSITION, |(key, _)| key);
    let mut chord = vec![key_for(&keys, VK_LCONTROL)?];
    if TERMINALS.contains(&exe.as_str()) {
        chord.push(key_for(&keys, VK_LSHIFT)?);
    }
    chord.push(v);
    combination(x, &chord)?;
    x.sync()
}

/// The layout in use, as an index into the keyboard mapping.
fn active_group(x: &X11) -> usize {
    let state = x
        .conn
        .xkb_use_extension(1, 0)
        .ok()
        .and_then(|c| c.reply().ok())
        .and_then(|_| x.conn.xkb_get_state(xkb::ID::USE_CORE_KBD.into()).ok())
        .and_then(|c| c.reply().ok());
    state.map_or(0, |s| usize::from(u8::from(s.group)))
}

/// Types text with the keys the layout has, and lends spare keys to the characters it lacks.
struct Typist<'a> {
    x: &'a X11,
    keys: Keys,
    group: usize,
    shift: Keycode,
    enter: Keycode,
    spare: Vec<Keycode>,
    lent: HashMap<char, Keycode>,
}

impl Typist<'_> {
    /// The key and Shift state that type `c` now.
    fn key(&self, c: char) -> Option<(Keycode, bool)> {
        if c == '\n' {
            return Some((self.enter, false));
        }
        self.keys
            .typing(keymap::keysym_of(c), self.group)
            .or_else(|| self.lent.get(&c).map(|&key| (key, false)))
    }

    /// Lends spare keys to as many of the missing characters at the start of `text` as there are keys.
    fn lend(&mut self, text: &[char]) -> Result<(), PlatformError> {
        self.lent.clear();
        for &c in text {
            if self.key(c).is_some() {
                continue;
            }
            let Some(&key) = self.spare.get(self.lent.len()) else {
                break;
            };
            let per_key = self.keys.per_key();
            let symbols = vec![keymap::keysym_of(c); usize::from(per_key)];
            self.x
                .conn
                .change_keyboard_mapping(1, key, per_key, &symbols)
                .map_err(os_err)?;
            self.lent.insert(c, key);
        }
        self.x.sync()?;
        sleep(MAPPING_SETTLE);
        Ok(())
    }

    fn type_all(&mut self, text: &[char]) -> Result<(), PlatformError> {
        let mut at = 0;
        while let Some(&c) = text.get(at) {
            let Some((key, shifted)) = self.key(c) else {
                if self.spare.is_empty() {
                    return Err(PlatformError::Unsupported("the keyboard has no free key"));
                }
                // The keys lent before must be read by the app before they change meaning.
                sleep(MAPPING_SETTLE);
                self.lend(&text[at..])?;
                continue;
            };
            if shifted {
                combination(self.x, &[self.shift, key])?;
            } else {
                combination(self.x, &[key])?;
            }
            sleep(BETWEEN_KEYS);
            at += 1;
        }
        Ok(())
    }

    fn give_back(&self) -> Result<(), PlatformError> {
        if self.spare.is_empty() {
            return Ok(());
        }
        sleep(MAPPING_SETTLE);
        let per_key = self.keys.per_key();
        for &key in &self.spare {
            self.x
                .conn
                .change_keyboard_mapping(1, key, per_key, &vec![0; usize::from(per_key)])
                .map_err(os_err)?;
        }
        self.x.sync()
    }
}

pub fn type_text(text: &str) -> Result<(), PlatformError> {
    let x = shared()?;
    let keys = Keys::load(x)?;
    let text: Vec<char> = text.chars().filter(|&c| c != '\r').collect();
    let mut typist = Typist {
        x,
        group: active_group(x),
        shift: key_for(&keys, VK_LSHIFT)?,
        enter: key_for(&keys, VK_RETURN)?,
        spare: keys.spare(),
        keys,
        lent: HashMap::new(),
    };
    let typed = typist.type_all(&text);
    if typist.lent.is_empty() {
        return typed;
    }
    typed.and(typist.give_back())
}
