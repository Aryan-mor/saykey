//! The global low-level input hooks on their own thread with a message pump: the keyboard always,
//! the mouse only while asked for.
//!
//! Windows drops a hook whose callback is slow, so the handler must only update state and queue
//! work. The hooks are re-installed after the session unlocks and after resume from sleep.

use std::cell::{Cell, RefCell};
use std::sync::mpsc::sync_channel;
use std::thread::{JoinHandle, LocalKey};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::RemoteDesktop::{NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, HC_ACTION, HHOOK,
    HOOKPROC, KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW,
    RegisterClassW, SetWindowsHookExW, UnhookWindowsHookEx, WH_KEYBOARD_LL, WINDOW_EX_STYLE, WINDOW_STYLE,
    WINDOWS_HOOK_ID, WM_APP, WM_KEYDOWN, WM_POWERBROADCAST, WM_QUIT, WM_SYSKEYDOWN, WM_TIMER,
    WM_WTSSESSION_CHANGE, WNDCLASSW,
};
use windows::core::w;

use super::inject::{OWN_INPUT_TAG, send_mask_key};
use super::mouse_hook;
use crate::types::{Chord, DesktopShortcut, KeyEvent, KeyHandler, MouseHandler, PlatformError};

pub const SUPPORTS_MOUSE_CHORD: bool = true;

const WTS_SESSION_UNLOCK: usize = 0x8;
const PBT_APMRESUMEAUTOMATIC: usize = 0x12;
/// Thread message: `wparam` says whether the mouse hook should be installed.
const WATCH_MOUSE: u32 = WM_APP;
/// Thread message: the mouse hook queued input to inject.
pub(super) const INJECT_MOUSE: u32 = WM_APP + 1;

thread_local! {
    static HANDLER: RefCell<Option<KeyHandler>> = const { RefCell::new(None) };
    static HOOK: Cell<Option<HHOOK>> = const { Cell::new(None) };
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let kb = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
        let own = kb.flags.0 & LLKHF_INJECTED.0 != 0 && kb.dwExtraInfo == OWN_INPUT_TAG;
        if !own {
            let down = matches!(wparam.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
            let event = KeyEvent {
                vk: kb.vkCode as u16,
                down,
                time_ms: kb.time,
            };
            let response = HANDLER.with(|h| h.borrow_mut().as_mut().map(|f| f(event)));
            if let Some(r) = response {
                if r.mask_win {
                    send_mask_key();
                }
                if r.swallow {
                    return LRESULT(1);
                }
            }
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

pub(super) fn install_hook(id: WINDOWS_HOOK_ID, callback: HOOKPROC) -> Result<HHOOK, PlatformError> {
    let module = unsafe { GetModuleHandleW(None) }.map_err(|e| super::os_err(&e))?;
    let hook =
        unsafe { SetWindowsHookExW(id, callback, Some(module.into()), 0) }.map_err(|e| super::os_err(&e))?;
    Ok(hook)
}

fn install_keyboard() -> Result<HHOOK, PlatformError> {
    install_hook(WH_KEYBOARD_LL, Some(keyboard_proc))
}

pub(super) fn remove_hook(slot: &'static LocalKey<Cell<Option<HHOOK>>>) {
    if let Some(hook) = slot.take() {
        let _ = unsafe { UnhookWindowsHookEx(hook) };
    }
}

/// Registers a new hook before removing the old one, so no key slips through in between.
/// Windows silently drops a hook that once answered too slowly; a fresh one is called again.
pub(super) fn refresh_hook(
    slot: &'static LocalKey<Cell<Option<HHOOK>>>,
    install: fn() -> Result<HHOOK, PlatformError>,
) {
    match install() {
        Ok(fresh) => {
            if let Some(old) = slot.replace(Some(fresh)) {
                let _ = unsafe { UnhookWindowsHookEx(old) };
            }
        }
        Err(e) => log::error!("re-installing an input hook failed: {e}"),
    }
}

unsafe extern "system" fn notify_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let unlocked = msg == WM_WTSSESSION_CHANGE && wparam.0 == WTS_SESSION_UNLOCK;
    let resumed = msg == WM_POWERBROADCAST && wparam.0 == PBT_APMRESUMEAUTOMATIC;
    if unlocked || resumed {
        refresh_hook(&HOOK, install_keyboard);
        mouse_hook::refresh();
        log::info!("input hooks re-installed");
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

/// A hidden window that receives session-unlock and resume notifications.
fn create_notify_window() {
    let class = WNDCLASSW {
        lpfnWndProc: Some(notify_proc),
        lpszClassName: w!("SaykeyHookNotify"),
        ..Default::default()
    };
    unsafe {
        RegisterClassW(&raw const class);
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("SaykeyHookNotify"),
            w!(""),
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            None,
            None,
            None,
            None,
        );
        if let Ok(hwnd) = hwnd {
            let _ = WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION);
        }
    }
}

/// Messages posted to a thread without a queue are lost, and Windows creates it only on first use.
fn create_message_queue() {
    let mut msg = MSG::default();
    let _ = unsafe { PeekMessageW(&raw mut msg, None, 0, 0, PM_NOREMOVE) };
}

fn run_messages() {
    let mut msg = MSG::default();
    while unsafe { GetMessageW(&raw mut msg, None, 0, 0) }.as_bool() {
        match msg.message {
            WATCH_MOUSE => mouse_hook::set_installed(msg.wParam.0 != 0),
            INJECT_MOUSE => mouse_hook::inject_queued(),
            WM_TIMER if mouse_hook::on_timer(msg.wParam.0) => {}
            _ => {
                unsafe { DispatchMessageW(&raw const msg) };
            }
        }
    }
}

/// Windows lets Saykey watch the keys itself.
pub fn desktop_shortcut() -> Option<DesktopShortcut> {
    None
}

/// The installed hooks; dropping it removes them and ends their thread.
pub struct InputHook {
    thread_id: u32,
    thread: Option<JoinHandle<()>>,
}

impl InputHook {
    /// Installs the keyboard hook; `on_mouse` runs only while [`Self::watch_mouse`] is on.
    pub fn install(on_key: KeyHandler, on_mouse: MouseHandler) -> Result<Self, PlatformError> {
        let (ready_tx, ready_rx) = sync_channel::<Result<u32, PlatformError>>(1);
        let thread = std::thread::Builder::new()
            .name("saykey-hook".into())
            .spawn(move || {
                HANDLER.with(|h| *h.borrow_mut() = Some(on_key));
                mouse_hook::set_handler(on_mouse);
                let installed = install_keyboard().map(|hook| {
                    HOOK.set(Some(hook));
                    unsafe { GetCurrentThreadId() }
                });
                let ok = installed.is_ok();
                create_message_queue();
                let _ = ready_tx.send(installed);
                if !ok {
                    return;
                }
                log::info!("keyboard hook installed");
                create_notify_window();
                run_messages();
                mouse_hook::set_installed(false);
                remove_hook(&HOOK);
                log::info!("input hook thread ended");
            })
            .map_err(|e| PlatformError::Os(e.to_string()))?;
        let thread_id = ready_rx.recv().map_err(|e| PlatformError::Os(e.to_string()))??;
        Ok(Self {
            thread_id,
            thread: Some(thread),
        })
    }

    /// Installs or removes the mouse hook. It sees every mouse move, so it exists only when needed.
    pub fn watch_mouse(&self, on: bool) {
        let sent =
            unsafe { PostThreadMessageW(self.thread_id, WATCH_MOUSE, WPARAM(usize::from(on)), LPARAM(0)) };
        if let Err(e) = sent {
            log::error!("the input hook thread is gone: {e}");
        }
    }

    /// The hook holds keys back as they come.
    pub fn reserve(&self, _chord: Option<Chord>) {}

    pub fn set_recording(&self, _on: bool) {}
}

impl Drop for InputHook {
    fn drop(&mut self) {
        let _ = unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, WPARAM(0), LPARAM(0)) };
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
