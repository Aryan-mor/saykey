//! Direct X11: watching keys, sending input, finding windows. Also used under Wayland for facts
//! about the X11 windows `XWayland` shows.

pub mod hook;
pub mod input;
mod keys;
pub mod window;

use std::sync::OnceLock;

use x11rb::connection::Connection as _;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, Window};
use x11rb::rust_connection::RustConnection;

use super::os_err;
use crate::types::PlatformError;

x11rb::atom_manager! {
    pub Atoms: AtomsCookie {
        CLIPBOARD,
        _NET_ACTIVE_WINDOW,
        _NET_WM_PID,
        _NET_WM_WINDOW_TYPE,
        _NET_WM_WINDOW_TYPE_DESKTOP,
        _NET_WM_WINDOW_TYPE_DOCK,
        _NET_WORKAREA,
        _XKB_RULES_NAMES,
    }
}

pub struct X11 {
    pub conn: RustConnection,
    pub root: Window,
    pub atoms: Atoms,
}

impl X11 {
    pub fn connect() -> Result<Self, PlatformError> {
        let (conn, screen) = x11rb::connect(None).map_err(os_err)?;
        let root = conn.setup().roots[screen].root;
        let atoms = Atoms::new(&conn).map_err(os_err)?.reply().map_err(os_err)?;
        Ok(Self { conn, root, atoms })
    }

    /// The 32-bit values of a window property.
    fn numbers(&self, window: Window, property: u32) -> Option<Vec<u32>> {
        let reply = self
            .conn
            .get_property(false, window, property, AtomEnum::ANY, 0, 64)
            .ok()?
            .reply()
            .ok()?;
        Some(reply.value32()?.collect())
    }

    /// Waits until the server has handled everything sent so far.
    fn sync(&self) -> Result<(), PlatformError> {
        self.conn
            .get_input_focus()
            .map_err(os_err)?
            .reply()
            .map_err(os_err)?;
        Ok(())
    }
}

/// The connection for everything but the hook, which waits on its own.
fn shared() -> Result<&'static X11, PlatformError> {
    static SHARED: OnceLock<Option<X11>> = OnceLock::new();
    SHARED
        .get_or_init(|| X11::connect().map_err(|e| log::warn!("no X11 display: {e}")).ok())
        .as_ref()
        .ok_or(PlatformError::Unsupported("there is no X11 display"))
}

/// The configured keyboard layouts (`us`, `ir`), from the property every X server keeps.
pub fn keyboard_layouts() -> Vec<String> {
    let Ok(x) = shared() else { return Vec::new() };
    let reply = x
        .conn
        .get_property(false, x.root, x.atoms._XKB_RULES_NAMES, AtomEnum::STRING, 0, 256)
        .ok()
        .and_then(|c| c.reply().ok());
    let Some(reply) = reply else { return Vec::new() };
    // rules, model, layouts, variants, options.
    let names = String::from_utf8_lossy(&reply.value).into_owned();
    let layouts = names.split('\0').nth(2).unwrap_or_default();
    layouts
        .split(',')
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect()
}
