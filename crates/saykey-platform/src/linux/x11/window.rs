//! Windows and monitors.

use x11rb::connection::Connection as _;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::xproto::{ChangeWindowAttributesAux, ConnectionExt as _, Window};

use super::{X11, shared};
use crate::linux::os_err;
use crate::types::{Foreground, PlatformError, Rect};

fn active_window(x: &X11) -> Option<Window> {
    let window = x.numbers(x.root, x.atoms._NET_ACTIVE_WINDOW)?.first().copied()?;
    (window != x11rb::NONE).then_some(window)
}

fn exe_name(pid: u32) -> Option<String> {
    let path = std::fs::read_link(format!("/proc/{pid}/exe")).ok()?;
    let name = path.file_name()?.to_string_lossy().into_owned();
    // The kernel marks programs replaced by an update.
    Some(name.trim_end_matches(" (deleted)").to_string())
}

/// The active window, if it is an X11 one.
pub fn foreground() -> Option<Foreground> {
    let x = shared().ok()?;
    let window = active_window(x)?;
    let first = |property| x.numbers(window, property).and_then(|v| v.first().copied());
    let pid = first(x.atoms._NET_WM_PID).unwrap_or(0);
    let kind = first(x.atoms._NET_WM_WINDOW_TYPE);
    let shell = [
        x.atoms._NET_WM_WINDOW_TYPE_DESKTOP,
        x.atoms._NET_WM_WINDOW_TYPE_DOCK,
    ];
    Some(Foreground {
        hwnd: window as isize,
        pid,
        exe: exe_name(pid),
        is_shell: kind.is_some_and(|k| shell.contains(&k)),
        is_own: pid == std::process::id(),
    })
}

/// The window that answers for the clipboard; another one after every copy in another app.
pub fn clipboard_owner() -> u32 {
    let owner = || {
        let x = shared().ok()?;
        let reply = x.conn.get_selection_owner(x.atoms.CLIPBOARD).ok()?.reply().ok()?;
        Some(reply.owner)
    };
    owner().unwrap_or(0)
}

/// Unmanaged windows are placed exactly, stay out of every list and never get the focus.
pub fn bypass_manager(window: Window) -> Result<(), PlatformError> {
    let x = shared()?;
    let unmanaged = ChangeWindowAttributesAux::new().override_redirect(1);
    x.conn
        .change_window_attributes(window, &unmanaged)
        .map_err(os_err)?
        .check()
        .map_err(os_err)?;
    x.conn.flush().map_err(os_err)
}

fn centre_of(x: &X11, window: Window) -> Option<(i32, i32)> {
    let size = x.conn.get_geometry(window).ok()?.reply().ok()?;
    let (w, h) = (size.width as i16 / 2, size.height as i16 / 2);
    let at = x
        .conn
        .translate_coordinates(window, x.root, w, h)
        .ok()?
        .reply()
        .ok()?;
    Some((i32::from(at.dst_x), i32::from(at.dst_y)))
}

fn pointer(x: &X11) -> Option<(i32, i32)> {
    let at = x.conn.query_pointer(x.root).ok()?.reply().ok()?;
    Some((i32::from(at.root_x), i32::from(at.root_y)))
}

/// Every monitor, the primary one first.
fn monitors(x: &X11) -> Vec<Rect> {
    let reply = x
        .conn
        .randr_get_monitors(x.root, true)
        .ok()
        .and_then(|c| c.reply().ok());
    let mut monitors = reply.map_or_else(Vec::new, |r| r.monitors);
    monitors.sort_by_key(|m| !m.primary);
    monitors
        .iter()
        .map(|m| Rect {
            left: m.x.into(),
            top: m.y.into(),
            right: i32::from(m.x) + i32::from(m.width),
            bottom: i32::from(m.y) + i32::from(m.height),
        })
        .collect()
}

/// The screen without its panels, as far as the window manager tells.
fn without_panels(x: &X11, monitor: Rect) -> Rect {
    let area = x.numbers(x.root, x.atoms._NET_WORKAREA).unwrap_or_default();
    let &[left, top, width, height, ..] = area.as_slice() else {
        return monitor;
    };
    monitor.intersection(Rect {
        left: left as i32,
        top: top as i32,
        right: (left + width) as i32,
        bottom: (top + height) as i32,
    })
}

/// The usable area of the monitor with the active window, else with the pointer.
pub fn work_area() -> Rect {
    let Ok(x) = shared() else { return Rect::default() };
    let monitors = monitors(x);
    let point = active_window(x)
        .and_then(|w| centre_of(x, w))
        .or_else(|| pointer(x));
    let monitor = point
        .and_then(|p| monitors.iter().find(|m| m.contains(p)))
        .or(monitors.first())
        .copied()
        .unwrap_or_default();
    without_panels(x, monitor)
}
