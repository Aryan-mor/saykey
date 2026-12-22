//! The HUD window: shown without activation, fed events, hidden when a final state has been seen.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use saykey_core::dictation::hud::HudEvent;
use tauri::{AppHandle, Emitter};

use super::hud_surface::HudSurface;
use crate::events::{HUD_EVENT, HUD_LEVELS, HudMessage};
use crate::windows::HUD;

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
    surface: OnceLock<HudSurface>,
    generation: std::sync::Arc<AtomicU64>,
    top: AtomicBool,
}

impl Hud {
    pub fn new(app: AppHandle) -> Self {
        Self {
            app,
            surface: OnceLock::new(),
            generation: std::sync::Arc::default(),
            top: AtomicBool::new(false),
        }
    }

    pub fn attach(&self, surface: HudSurface) {
        let _ = self.surface.set(surface);
    }

    pub fn set_top(&self, top: bool) {
        self.top.store(top, Ordering::Relaxed);
    }

    /// Shows the HUD on the monitor of the foreground window, without taking focus.
    pub fn show(&self) {
        self.generation.fetch_add(1, Ordering::Relaxed);
        if let Some(surface) = self.surface.get() {
            surface.show(self.top.load(Ordering::Relaxed));
        }
    }

    /// Sends a state to the HUD; a final state hides it after its time unless a new recording started.
    pub fn emit(&self, event: HudEvent) {
        let ttl_ms = ttl(&event);
        let _ = self.app.emit_to(HUD, HUD_EVENT, HudMessage { event, ttl_ms });
        let Some(ms) = ttl_ms else { return };
        let generation = self.generation.load(Ordering::Relaxed);
        let current = std::sync::Arc::clone(&self.generation);
        let surface = self.surface.get().cloned();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(u64::from(ms)));
            if current.load(Ordering::Relaxed) == generation
                && let Some(surface) = surface
            {
                surface.hide();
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
