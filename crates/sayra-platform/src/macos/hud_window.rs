//! Makes a window a HUD: above everything, on every space, and never activated, even when clicked.
//! `raw` is the `NSWindow`; all of this must run on the main thread.

use objc2::runtime::NSObjectProtocol;
use objc2::{MainThreadMarker, msg_send, sel};
use objc2_app_kit::{NSScreen, NSStatusWindowLevel, NSWindow, NSWindowCollectionBehavior};
use objc2_foundation::NSPoint;

use crate::types::PlatformError;

fn window(raw: isize) -> Result<(&'static NSWindow, MainThreadMarker), PlatformError> {
    let main = MainThreadMarker::new().ok_or(PlatformError::Unsupported("not on the main thread"))?;
    // The HUD window is created once and lives as long as the app.
    let window = unsafe { (raw as *const NSWindow).as_ref() };
    let window = window.ok_or(PlatformError::Unsupported("the window has no handle"))?;
    Ok((window, main))
}

pub fn make_hud(raw: isize) -> Result<(), PlatformError> {
    let (window, _) = window(raw)?;
    window.setLevel(NSStatusWindowLevel);
    window.setHidesOnDeactivate(false);
    window.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle
            | NSWindowCollectionBehavior::FullScreenAuxiliary,
    );
    // Only panels can publicly refuse activation, and Tauri does not make panels.
    if window.respondsToSelector(sel!(_setPreventsActivation:)) {
        let _: () = unsafe { msg_send![window, _setPreventsActivation: true] };
    }
    Ok(())
}

/// Shows the HUD on the screen with the focused window, `margin` points from the Dock or the menu bar.
pub fn show(raw: isize, top: bool, margin: i32) -> Result<(), PlatformError> {
    let (window, main) = window(raw)?;
    if let Some(screen) = NSScreen::mainScreen(main) {
        let (area, size) = (screen.visibleFrame(), window.frame().size);
        let x = area.origin.x + (area.size.width - size.width) / 2.0;
        // The origin is at the bottom left.
        let y = if top {
            area.origin.y + area.size.height - size.height - f64::from(margin)
        } else {
            area.origin.y + f64::from(margin)
        };
        window.setFrameOrigin(NSPoint::new(x, y));
    }
    window.orderFrontRegardless();
    Ok(())
}

pub fn hide(raw: isize) {
    if let Ok((window, _)) = window(raw) {
        window.orderOut(None);
    }
}
