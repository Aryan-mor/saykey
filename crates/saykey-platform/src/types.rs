//! Types shared by every platform implementation.

/// One physical key event from the global hook.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyEvent {
    /// Virtual-key code.
    pub vk: u16,
    pub down: bool,
    /// The event's timestamp (ms, wraps).
    pub time_ms: u32,
}

/// The hook's answer to one key event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HookResponse {
    pub swallow: bool,
    /// Inject a masking key first, so this Win key-up does not open the Start menu.
    pub mask_win: bool,
}

/// Runs on the hook thread for every key; must return within a millisecond.
pub type KeyHandler = Box<dyn FnMut(KeyEvent) -> HookResponse + Send>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
}

/// One left or right button going down or up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MouseInput {
    pub button: MouseButton,
    pub down: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseEvent {
    Button {
        input: MouseInput,
        /// The event's timestamp (ms, wraps).
        time_ms: u32,
    },
    /// The wait an earlier [`MouseResponse`] asked for is over.
    Timeout,
}

/// The hook's answer to one mouse event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MouseResponse {
    pub swallow: bool,
    /// Sent to the system before the hook returns.
    pub inject: &'static [MouseInput],
    /// Answer with [`MouseEvent::Timeout`] after this many milliseconds.
    pub wait_ms: Option<u32>,
}

/// Runs on the hook thread for every left or right button event; must return within a millisecond.
pub type MouseHandler = Box<dyn FnMut(MouseEvent) -> MouseResponse + Send>;

/// The window that has the keyboard focus.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Foreground {
    pub hwnd: isize,
    pub pid: u32,
    /// Executable file name (`notepad.exe`).
    pub exe: Option<String>,
    /// The desktop or the taskbar: nothing to type into.
    pub is_shell: bool,
    /// One of Saykey's own windows.
    pub is_own: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Debug, thiserror::Error)]
pub enum PlatformError {
    #[error("not supported on this platform yet")]
    Unsupported,
    #[error("the clipboard is busy")]
    ClipboardBusy,
    #[error("{0}")]
    Os(String),
}
