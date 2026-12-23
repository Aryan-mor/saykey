//! The app that has the keyboard focus.

use objc2_app_kit::{NSRunningApplication, NSWorkspace};

use crate::types::Foreground;

/// Parts of the system that come to the front without a text field.
const SHELL: [&str; 3] = [
    "com.apple.dock",
    "com.apple.loginwindow",
    "com.apple.ScreenSaver.Engine",
];

fn exe_name(app: &NSRunningApplication) -> Option<String> {
    Some(app.executableURL()?.lastPathComponent()?.to_string())
}

pub fn foreground() -> Option<Foreground> {
    let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
    let pid = u32::try_from(app.processIdentifier()).unwrap_or(0);
    let bundle = app.bundleIdentifier().map(|b| b.to_string());
    Some(Foreground {
        hwnd: 0,
        pid,
        exe: exe_name(&app),
        is_shell: bundle.is_some_and(|b| SHELL.contains(&b.as_str())),
        is_own: pid == std::process::id(),
    })
}
