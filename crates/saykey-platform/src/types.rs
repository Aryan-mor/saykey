//! Types shared by every platform implementation.

/// One physical key event from the global hook.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyEvent {
    /// Windows virtual-key code; the other platforms translate theirs.
    pub vk: u16,
    pub down: bool,
    /// The event's timestamp (ms, wraps).
    pub time_ms: u32,
}

/// The key code reported for the shortcut a Wayland desktop watches for us (unassigned on Windows).
pub const DESKTOP_SHORTCUT_VK: u16 = 0xE8;

/// A hotkey with a non-modifier key, which the focused app must not see.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(clippy::struct_excessive_bools, reason = "one flag per modifier key")]
pub struct Chord {
    pub ctrl: bool,
    pub win: bool,
    pub alt: bool,
    pub shift: bool,
    /// Virtual-key code.
    pub key: u16,
}

/// Whether the system lets Saykey see the hotkey and type into other apps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypingPermission {
    /// This system does not ask.
    NotNeeded,
    Granted,
    Missing,
}

/// The shortcut as the desktop knows it, on systems where the desktop watches it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DesktopShortcut {
    /// The keys, in the desktop's words (`Press <Control><Super>space`).
    pub label: Option<String>,
    /// Why there is no shortcut.
    pub error: Option<String>,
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
    /// Executable file name (`notepad.exe`, `gedit`, `TextEdit`).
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

impl Rect {
    pub fn contains(&self, (x, y): (i32, i32)) -> bool {
        (self.left..self.right).contains(&x) && (self.top..self.bottom).contains(&y)
    }

    /// The part both cover, or `self` if they do not meet.
    #[must_use]
    pub fn intersection(self, other: Self) -> Self {
        let both = Self {
            left: self.left.max(other.left),
            top: self.top.max(other.top),
            right: self.right.min(other.right),
            bottom: self.bottom.min(other.bottom),
        };
        if both.left < both.right && both.top < both.bottom {
            both
        } else {
            self
        }
    }

    /// The top-left corner that centres a window of `size` in here, `margin` px from the bottom or top.
    pub fn place(&self, (width, height): (i32, i32), top: bool, margin: i32) -> (i32, i32) {
        let x = self.left + (self.right - self.left - width) / 2;
        let y = if top {
            self.top + margin
        } else {
            self.bottom - height - margin
        };
        (x, y)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum PlatformError {
    #[error("not supported here: {0}")]
    Unsupported(&'static str),
    #[error("the system has not allowed Saykey to type into other apps")]
    NotAllowed,
    #[error("the clipboard is busy")]
    ClipboardBusy,
    #[error("{0}")]
    Os(String),
}

#[cfg(test)]
mod tests {
    use super::Rect;

    const SCREEN: Rect = Rect {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };

    #[test]
    fn the_hud_is_centred_at_an_edge() {
        assert_eq!(SCREEN.place((480, 84), false, 16), (720, 980));
        assert_eq!(SCREEN.place((480, 84), true, 16), (720, 16));
    }

    #[test]
    fn a_work_area_elsewhere_does_not_empty_the_monitor() {
        let elsewhere = Rect {
            left: 1920,
            right: 3840,
            ..SCREEN
        };
        assert_eq!(SCREEN.intersection(elsewhere), SCREEN);
        let below_panel = Rect { top: 32, ..SCREEN };
        assert_eq!(SCREEN.intersection(below_panel), below_panel);
    }
}
