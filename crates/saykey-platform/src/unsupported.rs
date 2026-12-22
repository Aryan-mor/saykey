//! Stubs with the Windows API's shape for platforms that are not implemented yet, so the rest of
//! the workspace builds everywhere. Every operation reports `PlatformError::Unsupported` or a
//! neutral value.

pub mod clipboard {
    use std::time::Duration;

    use crate::types::PlatformError;

    /// The clipboard's contents (never captured on this platform).
    #[derive(Debug)]
    pub struct Snapshot;

    pub fn snapshot(
        _max_bytes: usize,
        _retries: u32,
        _delay: Duration,
    ) -> Result<Option<Snapshot>, PlatformError> {
        Err(PlatformError::Unsupported)
    }

    pub fn set_private_text(_text: &str, _retries: u32, _delay: Duration) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported)
    }

    pub fn restore(_snapshot: &Snapshot, _retries: u32, _delay: Duration) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported)
    }

    pub fn sequence() -> u32 {
        0
    }
}

pub mod focus {
    use crate::types::{Foreground, Rect};

    pub fn foreground() -> Option<Foreground> {
        None
    }

    pub fn work_area(_raw: Option<isize>) -> Rect {
        Rect::default()
    }
}

pub mod hook {
    use crate::types::{KeyHandler, MouseHandler, PlatformError};

    /// The global input hook (not available on this platform).
    #[derive(Debug)]
    pub struct InputHook;

    impl InputHook {
        pub fn install(_on_key: KeyHandler, _on_mouse: MouseHandler) -> Result<Self, PlatformError> {
            Err(PlatformError::Unsupported)
        }

        pub fn watch_mouse(&self, _on: bool) {}
    }
}

pub mod hud_window {
    use crate::types::PlatformError;

    pub fn make_hud(_raw: isize) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported)
    }

    pub fn position(_raw: isize, _top: bool, _margin: i32) -> (i32, i32) {
        (0, 0)
    }

    pub fn show(_raw: isize, _top: bool, _margin: i32) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported)
    }

    pub fn hide(_raw: isize) {}
}

pub mod inject {
    use std::time::Duration;

    use crate::types::PlatformError;

    pub fn send_mask_key() {}

    pub fn release_modifiers(_wait: Duration) {}

    pub fn send_paste() -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported)
    }

    pub fn type_text(_text: &str, _batch: usize) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported)
    }
}

pub mod system {
    pub fn keyboard_languages() -> Vec<String> {
        Vec::new()
    }

    pub fn ui_language() -> Option<String> {
        None
    }

    pub fn total_ram_bytes() -> u64 {
        0
    }

    pub fn on_battery() -> bool {
        false
    }
}

pub mod uipi {
    pub fn own_level() -> Option<u32> {
        None
    }

    pub fn is_above_us(_pid: u32) -> bool {
        false
    }
}
