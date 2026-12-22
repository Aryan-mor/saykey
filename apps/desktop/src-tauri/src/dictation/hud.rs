//! The HUD window: shown without activation, fed events, hidden when a final state has been seen.

use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};
use std::time::Duration;

use saykey_core::dictation::hud::HudEvent;
use saykey_platform::hud_window;
use tauri::{AppHandle, Emitter};

use crate::events::{HUD_EVENT, HUD_LEVELS, HudMessage};
use crate::windows::HUD;

/// Distance between the HUD and the taskbar (or the top of the screen), px.
const MARGIN_PX: i32 = 16;

/// How long each final state stays visible.
fn ttl(event: &HudEvent) -> Option<u32> {
    match event {
        HudEvent::Inserted { .. } | HudEvent::Cancelled => Some(700),
        HudEvent::NoSpeech => Some(1100),
        HudEvent::Copied { .. } => Some(2500),
        HudEvent::Error { .. } => Some(3200),
        HudEvent::Hidden => Some(0),
        HudEvent::Listening { .. }
        | HudEvent::Preview { .. }
        | HudEvent::Language { .. }
        | HudEvent::Pinned { .. }
        | HudEvent::Locked
        | HudEvent::Processing => None,
    }
}

pub struct Hud {
    app: AppHandle,
    hwnd: AtomicIsize,
    generation: std::sync::Arc<AtomicU64>,
    top: AtomicBool,
}

impl Hud {
    pub fn new(app: AppHandle) -> Self {
        Self {
            app,
            hwnd: AtomicIsize::new(0),
            generation: std::sync::Arc::default(),
            top: AtomicBool::new(false),
        }
    }

    pub fn attach(&self, hwnd: isize) {
        self.hwnd.store(hwnd, Ordering::Relaxed);
    }

    pub fn set_top(&self, top: bool) {
        self.top.store(top, Ordering::Relaxed);
    }

    /// Shows the HUD on the monitor of the foreground window, without taking focus.
    pub fn show(&self) {
        self.generation.fetch_add(1, Ordering::Relaxed);
        let hwnd = self.hwnd.load(Ordering::Relaxed);
        if hwnd != 0
            && let Err(e) = hud_window::show(hwnd, self.top.load(Ordering::Relaxed), MARGIN_PX)
        {
            log::warn!("showing the HUD failed: {e}");
        }
    }

    /// Sends a state to the HUD; a final state hides it after its time unless a new recording started.
    pub fn emit(&self, event: HudEvent) {
        let ttl_ms = ttl(&event);
        let _ = self.app.emit_to(HUD, HUD_EVENT, HudMessage { event, ttl_ms });
        let Some(ms) = ttl_ms else { return };
        let generation = self.generation.load(Ordering::Relaxed);
        let current = std::sync::Arc::clone(&self.generation);
        let hwnd = self.hwnd.load(Ordering::Relaxed);
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(u64::from(ms)));
            if current.load(Ordering::Relaxed) == generation && hwnd != 0 {
                hud_window::hide(hwnd);
            }
        });
    }

    /// Shows a message without a recording (e.g. "finish setup first").
    pub fn flash(&self, event: HudEvent) {
        self.show();
        self.emit(event);
    }

    pub fn levels(&self, bars: &[f32]) {
        let _ = self.app.emit_to(HUD, HUD_LEVELS, bars);
    }
}
