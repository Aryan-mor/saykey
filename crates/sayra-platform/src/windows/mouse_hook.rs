//! The low-level mouse hook. Everything here runs on the hook thread of [`super::hook`].

use std::cell::{Cell, RefCell};

use windows::Win32::Foundation::{LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetWindowThreadProcessId, HC_ACTION, HHOOK, KillTimer, LLMHF_INJECTED, MSLLHOOKSTRUCT,
    PostThreadMessageW, SetTimer, WH_MOUSE_LL, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_RBUTTONDOWN, WM_RBUTTONUP,
    WindowFromPoint,
};

use super::hook::{INJECT_MOUSE, install_hook, refresh_hook, remove_hook};
use super::inject::{OWN_INPUT_TAG, send_mouse};
use super::uipi;
use crate::types::{MouseButton, MouseEvent, MouseHandler, MouseInput, MouseResponse, PlatformError};

thread_local! {
    static HANDLER: RefCell<Option<MouseHandler>> = const { RefCell::new(None) };
    static HOOK: Cell<Option<HHOOK>> = const { Cell::new(None) };
    static TIMER: Cell<Option<usize>> = const { Cell::new(None) };
    static TO_INJECT: RefCell<Vec<MouseInput>> = const { RefCell::new(Vec::new()) };
}

fn button_input(msg: u32) -> Option<MouseInput> {
    let (button, down) = match msg {
        WM_LBUTTONDOWN => (MouseButton::Left, true),
        WM_LBUTTONUP => (MouseButton::Left, false),
        WM_RBUTTONDOWN => (MouseButton::Right, true),
        WM_RBUTTONUP => (MouseButton::Right, false),
        _ => return None,
    };
    Some(MouseInput { button, down })
}

/// Whether a swallowed press could be replayed into the window at this point.
fn can_replay(at: POINT) -> bool {
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(WindowFromPoint(at), Some(&raw mut pid)) };
    uipi::is_within_reach(pid)
}

unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32
        && let Some(input) = button_input(wparam.0 as u32)
    {
        let ms = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
        let own = ms.flags & LLMHF_INJECTED != 0 && ms.dwExtraInfo == OWN_INPUT_TAG;
        let skip = own || (input.down && !can_replay(ms.pt));
        let event = MouseEvent::Button {
            input,
            time_ms: ms.time,
        };
        if !skip && handle(event).swallow {
            return LRESULT(1);
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

fn handle(event: MouseEvent) -> MouseResponse {
    let response = HANDLER
        .with(|h| h.borrow_mut().as_mut().map(|f| f(event)))
        .unwrap_or_default();
    if !response.inject.is_empty() {
        TO_INJECT.with(|q| q.borrow_mut().extend_from_slice(response.inject));
        wake_to_inject();
    }
    if let Some(ms) = response.wait_ms {
        stop_timer();
        TIMER.set(Some(unsafe { SetTimer(None, 0, ms, None) }));
    }
    response
}

/// Leaves the injection to the message loop: `SendInput` inside the callback stalls it until Windows
/// stops waiting and passes the event we meant to swallow.
fn wake_to_inject() {
    let posted = unsafe { PostThreadMessageW(GetCurrentThreadId(), INJECT_MOUSE, WPARAM(0), LPARAM(0)) };
    if let Err(e) = posted {
        log::error!("mouse input not queued: {e}");
    }
}

pub fn inject_queued() {
    let inputs = TO_INJECT.take();
    send_mouse(&inputs);
}

fn stop_timer() {
    if let Some(id) = TIMER.take() {
        let _ = unsafe { KillTimer(None, id) };
    }
}

/// Handles a timer message; false if the timer is not ours.
pub fn on_timer(id: usize) -> bool {
    if TIMER.get() != Some(id) {
        return false;
    }
    stop_timer();
    handle(MouseEvent::Timeout);
    // Now, not queued: a real release handled in between would leave the button stuck down.
    inject_queued();
    true
}

pub fn set_handler(handler: MouseHandler) {
    HANDLER.with(|h| *h.borrow_mut() = Some(handler));
}

fn install() -> Result<HHOOK, PlatformError> {
    install_hook(WH_MOUSE_LL, Some(mouse_proc))
}

pub fn set_installed(on: bool) {
    if on == HOOK.get().is_some() {
        return;
    }
    if !on {
        remove_hook(&HOOK);
        stop_timer();
        handle(MouseEvent::Timeout);
        inject_queued();
        log::info!("mouse hook removed");
        return;
    }
    match install() {
        Ok(hook) => {
            HOOK.set(Some(hook));
            log::info!("mouse hook installed");
        }
        Err(e) => log::error!("the mouse hook could not be installed: {e}"),
    }
}

/// Re-installs the hook if it is in use.
pub fn refresh() {
    if HOOK.get().is_some() {
        refresh_hook(&HOOK, install);
    }
}
