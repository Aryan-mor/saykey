//! The global input hook: an event tap on its own thread, which can also hold events back.
//!
//! macOS switches off a tap that answers slowly, so the handlers must only update state and queue
//! work. Until the user allows it there is no tap; the thread waits for the permission.

use std::cell::{Cell, RefCell};
use std::ptr::{NonNull, null_mut};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use objc2_core_foundation::{
    CFMachPort, CFRetained, CFRunLoop, kCFRunLoopCommonModes, kCFRunLoopDefaultMode,
};
use objc2_core_graphics::{
    CGEvent, CGEventField, CGEventMask, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement,
    CGEventTapProxy, CGEventType,
};

use super::inject::{OWN_INPUT_TAG, send_mouse};
use super::keymap::{Modifier, to_vk};
use super::permission::is_trusted;
use crate::types::{
    Chord, DesktopShortcut, KeyEvent, KeyHandler, MouseButton, MouseEvent, MouseHandler, MouseInput,
    MouseResponse, PlatformError,
};

pub const SUPPORTS_MOUSE_CHORD: bool = true;

/// How often the thread looks whether it should end, or whether the permission has come.
const IDLE: Duration = Duration::from_secs(1);

thread_local! {
    static ON_KEY: RefCell<Option<KeyHandler>> = const { RefCell::new(None) };
    static ON_MOUSE: RefCell<Option<MouseHandler>> = const { RefCell::new(None) };
    static MOUSE_DEADLINE: Cell<Option<Instant>> = const { Cell::new(None) };
    static TO_INJECT: RefCell<Vec<MouseInput>> = const { RefCell::new(Vec::new()) };
    static WATCHES_MOUSE: Cell<bool> = const { Cell::new(false) };
    /// The system switched the tap off.
    static SWITCHED_OFF: Cell<bool> = const { Cell::new(false) };
    static STARTED: Instant = Instant::now();
}

fn now_ms() -> u32 {
    STARTED.with(|s| s.elapsed().as_millis() as u32)
}

/// macOS itself watches the keys.
pub fn desktop_shortcut() -> Option<DesktopShortcut> {
    None
}

fn key_event(kind: CGEventType, event: &CGEvent) -> Option<KeyEvent> {
    let keycode = CGEvent::integer_value_field(Some(event), CGEventField::KeyboardEventKeycode) as u16;
    let (vk, down) = match kind {
        CGEventType::KeyDown => (to_vk(keycode)?, true),
        CGEventType::KeyUp => (to_vk(keycode)?, false),
        _ => {
            let modifier = Modifier::of(keycode)?;
            (modifier.vk, modifier.is_down(CGEvent::flags(Some(event)).0))
        }
    };
    Some(KeyEvent {
        vk,
        down,
        time_ms: now_ms(),
    })
}

fn mouse_input(kind: CGEventType) -> Option<MouseInput> {
    let (button, down) = match kind {
        CGEventType::LeftMouseDown => (MouseButton::Left, true),
        CGEventType::LeftMouseUp => (MouseButton::Left, false),
        CGEventType::RightMouseDown => (MouseButton::Right, true),
        CGEventType::RightMouseUp => (MouseButton::Right, false),
        _ => return None,
    };
    Some(MouseInput { button, down })
}

fn handle_key(event: KeyEvent) -> bool {
    ON_KEY.with(|h| h.borrow_mut().as_mut().is_some_and(|f| f(event).swallow))
}

fn handle_mouse(event: MouseEvent) -> MouseResponse {
    let response = ON_MOUSE
        .with(|h| h.borrow_mut().as_mut().map(|f| f(event)))
        .unwrap_or_default();
    // Sent after the callback: events posted inside it overtake the one being decided.
    TO_INJECT.with(|q| q.borrow_mut().extend_from_slice(response.inject));
    if let Some(ms) = response.wait_ms {
        MOUSE_DEADLINE.set(Some(Instant::now() + Duration::from_millis(ms.into())));
    }
    response
}

fn swallows(kind: CGEventType, event: &CGEvent) -> bool {
    if CGEvent::integer_value_field(Some(event), CGEventField::EventSourceUserData) == OWN_INPUT_TAG {
        return false;
    }
    if let Some(input) = mouse_input(kind) {
        let time_ms = now_ms();
        return WATCHES_MOUSE.get() && handle_mouse(MouseEvent::Button { input, time_ms }).swallow;
    }
    key_event(kind, event).is_some_and(handle_key)
}

unsafe extern "C-unwind" fn on_event(
    _proxy: CGEventTapProxy,
    kind: CGEventType,
    event: NonNull<CGEvent>,
    _info: *mut core::ffi::c_void,
) -> *mut CGEvent {
    if matches!(
        kind,
        CGEventType::TapDisabledByTimeout | CGEventType::TapDisabledByUserInput
    ) {
        SWITCHED_OFF.set(true);
    } else if swallows(kind, unsafe { event.as_ref() }) {
        return null_mut();
    }
    event.as_ptr()
}

fn create_tap() -> Option<CFRetained<CFMachPort>> {
    let kinds = [
        CGEventType::KeyDown,
        CGEventType::KeyUp,
        CGEventType::FlagsChanged,
        CGEventType::LeftMouseDown,
        CGEventType::LeftMouseUp,
        CGEventType::RightMouseDown,
        CGEventType::RightMouseUp,
    ];
    let mask: CGEventMask = kinds.iter().fold(0, |mask, kind| mask | (1 << kind.0));
    let tap = unsafe {
        CGEvent::tap_create(
            CGEventTapLocation::SessionEventTap,
            CGEventTapPlacement::HeadInsertEventTap,
            CGEventTapOptions::Default,
            mask,
            Some(on_event),
            null_mut(),
        )
    }?;
    let source = CFMachPort::new_run_loop_source(None, Some(&tap), 0)?;
    CFRunLoop::current()?.add_source(Some(&source), unsafe { kCFRunLoopCommonModes });
    Some(tap)
}

fn inject_queued() {
    send_mouse(&TO_INJECT.take());
}

fn end_mouse_wait() {
    MOUSE_DEADLINE.set(None);
    handle_mouse(MouseEvent::Timeout);
}

fn follow_mouse_setting(shared: &Shared) {
    let wanted = shared.watch_mouse.load(Ordering::Relaxed);
    if WATCHES_MOUSE.replace(wanted) && !wanted {
        end_mouse_wait();
    }
}

/// Runs the tap until the app ends or the permission is taken back. A tap that stays without the
/// permission would freeze all input.
fn run_tap(tap: &CFMachPort, shared: &Shared) {
    while !shared.stop.load(Ordering::Relaxed) {
        let wait = MOUSE_DEADLINE
            .get()
            .map_or(IDLE, |at| at.saturating_duration_since(Instant::now()));
        CFRunLoop::run_in_mode(unsafe { kCFRunLoopDefaultMode }, wait.as_secs_f64(), true);
        follow_mouse_setting(shared);
        if MOUSE_DEADLINE.get().is_some_and(|at| at <= Instant::now()) {
            end_mouse_wait();
        }
        inject_queued();
        if SWITCHED_OFF.replace(false) {
            if !is_trusted() {
                return;
            }
            log::warn!("macOS switched the event tap off; switching it on again");
            CGEvent::tap_enable(tap, true);
        }
    }
}

fn run(shared: &Shared) {
    let mut told = false;
    while !shared.stop.load(Ordering::Relaxed) {
        let tap = is_trusted().then(create_tap).flatten();
        let Some(tap) = tap else {
            if !told {
                log::warn!("the hotkey waits for the Accessibility permission");
                told = true;
            }
            std::thread::sleep(IDLE);
            continue;
        };
        told = false;
        log::info!("event tap installed");
        run_tap(&tap, shared);
        tap.invalidate();
        log::info!("event tap removed");
    }
}

#[derive(Default)]
struct Shared {
    stop: AtomicBool,
    watch_mouse: AtomicBool,
}

/// The running hook; dropping it removes the tap and ends its thread.
pub struct InputHook {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl InputHook {
    /// `on_mouse` runs only while [`Self::watch_mouse`] is on.
    pub fn install(on_key: KeyHandler, on_mouse: MouseHandler) -> Result<Self, PlatformError> {
        let shared = Arc::new(Shared::default());
        let seen = Arc::clone(&shared);
        let thread = std::thread::Builder::new()
            .name("saykey-hook".into())
            .spawn(move || {
                ON_KEY.with(|h| *h.borrow_mut() = Some(on_key));
                ON_MOUSE.with(|h| *h.borrow_mut() = Some(on_mouse));
                run(&seen);
            })
            .map_err(|e| PlatformError::Os(e.to_string()))?;
        Ok(Self {
            shared,
            thread: Some(thread),
        })
    }

    pub fn watch_mouse(&self, on: bool) {
        self.shared.watch_mouse.store(on, Ordering::Relaxed);
    }

    /// The tap holds keys back as they come.
    pub fn reserve(&self, _chord: Option<Chord>) {}

    pub fn set_recording(&self, _on: bool) {}
}

impl Drop for InputHook {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
