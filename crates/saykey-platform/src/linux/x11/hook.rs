//! Watches every key through raw `XInput2` events on its own thread.
//!
//! Raw events cannot be held back, so keys the focused app must not see are grabbed instead.

use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;

use x11rb::connection::{Connection as _, RequestConnection as _};
use x11rb::protocol::Event;
use x11rb::protocol::xinput::{self, ConnectionExt as _, Device, EventMask, XIEventMask};
use x11rb::protocol::xkb::{BoolCtrl, ConnectionExt as _, ID, PerClientFlag};
use x11rb::protocol::xproto::{
    ClientMessageEvent, ConnectionExt as _, CreateWindowAux, EventMask as CoreMask, GrabMode, Keycode,
    ModMask, Window, WindowClass,
};
use x11rb::wrapper::ConnectionExt as _;

use super::keys::Keys;
use super::{X11, input};
use crate::linux::os_err;
use crate::types::{Chord, KeyEvent, KeyHandler, PlatformError};

const VK_ESCAPE: u16 = 0x1B;

/// Num Lock and Caps Lock count as modifiers, so a grab is needed for each combination.
fn with_locks(modifiers: ModMask) -> [ModMask; 4] {
    let (caps, num) = (ModMask::LOCK, ModMask::M2);
    [
        modifiers,
        modifiers | caps,
        modifiers | num,
        modifiers | caps | num,
    ]
}

/// Every combination of modifiers, one by one: a single grab for "any" fails as a whole when another
/// program holds one of them, and window managers often hold Alt+Escape.
fn any_modifiers() -> Vec<ModMask> {
    let bits = [
        ModMask::SHIFT,
        ModMask::LOCK,
        ModMask::CONTROL,
        ModMask::M1,
        ModMask::M2,
        ModMask::M4,
        ModMask::M5,
    ];
    bits.iter().fold(vec![ModMask::from(0u16)], |all, &bit| {
        all.iter().flat_map(|&m| [m, m | bit]).collect()
    })
}

fn modifiers_of(chord: Chord) -> ModMask {
    let bits = [
        (chord.ctrl, ModMask::CONTROL),
        (chord.win, ModMask::M4),
        (chord.alt, ModMask::M1),
        (chord.shift, ModMask::SHIFT),
    ];
    bits.iter()
        .filter(|(on, _)| *on)
        .fold(ModMask::from(0u16), |all, (_, bit)| all | *bit)
}

type Grab = (Keycode, ModMask);

pub struct KeyWatcher {
    x: Arc<X11>,
    /// Receives the message that ends the thread.
    mailbox: Window,
    thread: Option<JoinHandle<()>>,
    reserved: Mutex<Vec<Grab>>,
    escape: Mutex<Vec<Grab>>,
}

impl KeyWatcher {
    pub fn start(on_key: KeyHandler) -> Result<Self, PlatformError> {
        let x = Arc::new(X11::connect()?);
        let mailbox = select_events(&x)?;
        one_release_per_press(&x)?;
        let keys = Keys::load(&x)?;
        let watched = Arc::clone(&x);
        let thread = std::thread::Builder::new()
            .name("saykey-hook".into())
            .spawn(move || run(&watched, keys, on_key))
            .map_err(os_err)?;
        log::info!("watching keys through X11");
        Ok(Self {
            x,
            mailbox,
            thread: Some(thread),
            reserved: Mutex::default(),
            escape: Mutex::default(),
        })
    }

    pub fn reserve(&self, chord: Option<Chord>) {
        let wanted = chord.map_or_else(Vec::new, |c| self.grabs(c.key, &with_locks(modifiers_of(c))));
        self.replace(&self.reserved, wanted);
    }

    /// While recording, Escape is ours; and a key press in between keeps the desktop from opening its
    /// overview when Super is released.
    pub fn set_recording(&self, on: bool) {
        let wanted = if on {
            self.grabs(VK_ESCAPE, &any_modifiers())
        } else {
            Vec::new()
        };
        self.replace(&self.escape, wanted);
        if on && let Err(e) = input::tap_spare_key() {
            log::warn!("the Super key was not masked: {e}");
        }
    }

    fn grabs(&self, vk: u16, modifiers: &[ModMask]) -> Vec<Grab> {
        let Ok(keys) = Keys::load(&self.x) else {
            return Vec::new();
        };
        keys.with_vk(vk)
            .flat_map(|key| modifiers.iter().map(move |&m| (key, m)))
            .collect()
    }

    fn replace(&self, slot: &Mutex<Vec<Grab>>, wanted: Vec<Grab>) {
        let mut held = slot.lock().unwrap_or_else(PoisonError::into_inner);
        for &(key, modifiers) in held.iter() {
            let _ = self.x.conn.ungrab_key(key, self.x.root, modifiers);
        }
        for &(key, modifiers) in &wanted {
            // Fails if another app holds the key; then that app sees it as well.
            let _ = self.x.conn.grab_key(
                false,
                self.x.root,
                modifiers,
                key,
                GrabMode::ASYNC,
                GrabMode::ASYNC,
            );
        }
        let _ = self.x.conn.flush();
        *held = wanted;
    }
}

impl Drop for KeyWatcher {
    fn drop(&mut self) {
        let stop = ClientMessageEvent::new(32, self.mailbox, self.x.atoms.CLIPBOARD, [0u32; 5]);
        let sent = self
            .x
            .conn
            .send_event(false, self.mailbox, CoreMask::NO_EVENT, stop);
        let sent = sent.is_ok() && self.x.conn.flush().is_ok();
        if let Some(t) = self.thread.take().filter(|_| sent) {
            let _ = t.join();
        }
    }
}

fn select_events(x: &X11) -> Result<Window, PlatformError> {
    if x.conn
        .extension_information(xinput::X11_EXTENSION_NAME)
        .map_err(os_err)?
        .is_none()
    {
        return Err(PlatformError::Unsupported("the X server has no XInput"));
    }
    x.conn
        .xinput_xi_query_version(2, 2)
        .map_err(os_err)?
        .reply()
        .map_err(os_err)?;
    let mask = EventMask {
        deviceid: Device::ALL_MASTER.into(),
        mask: vec![XIEventMask::RAW_KEY_PRESS | XIEventMask::RAW_KEY_RELEASE],
    };
    x.conn
        .xinput_xi_select_events(x.root, &[mask])
        .map_err(os_err)?
        .check()
        .map_err(os_err)?;
    let mailbox = x.conn.generate_id().map_err(os_err)?;
    x.conn
        .create_window(
            0,
            mailbox,
            x.root,
            0,
            0,
            1,
            1,
            0,
            WindowClass::INPUT_ONLY,
            0,
            &CreateWindowAux::new(),
        )
        .map_err(os_err)?;
    x.conn.sync().map_err(os_err)?;
    Ok(mailbox)
}

/// Without this, a held key that repeats also reports a release before each repeat.
fn one_release_per_press(x: &X11) -> Result<(), PlatformError> {
    x.conn
        .xkb_use_extension(1, 0)
        .map_err(os_err)?
        .reply()
        .map_err(os_err)?;
    let repeat = PerClientFlag::DETECTABLE_AUTO_REPEAT;
    let none = BoolCtrl::from(0u32);
    x.conn
        .xkb_per_client_flags(ID::USE_CORE_KBD.into(), repeat, repeat, none, none, none)
        .map_err(os_err)?
        .reply()
        .map_err(os_err)?;
    Ok(())
}

fn run(x: &X11, mut keys: Keys, mut on_key: KeyHandler) {
    let mut pressed = [false; 256];
    loop {
        let (key, time_ms, down) = match x.conn.wait_for_event() {
            Ok(Event::XinputRawKeyPress(e)) => (e.detail, e.time, true),
            Ok(Event::XinputRawKeyRelease(e)) => (e.detail, e.time, false),
            // While a key is grabbed, releases may only be reported this way.
            Ok(Event::KeyRelease(e)) => (e.detail.into(), e.time, false),
            Ok(Event::MappingNotify(_)) => {
                if let Ok(fresh) = Keys::load(x) {
                    keys = fresh;
                }
                continue;
            }
            Ok(Event::ClientMessage(_)) => return,
            Ok(_) => continue,
            Err(e) => {
                log::error!("the X11 connection ended: {e}");
                return;
            }
        };
        let Ok(keycode) = Keycode::try_from(key) else {
            continue;
        };
        if input::was_ours(keycode, down) {
            continue;
        }
        let was_pressed = std::mem::replace(&mut pressed[usize::from(keycode)], down);
        // One release can be reported twice.
        if !down && !was_pressed {
            continue;
        }
        if let Some(vk) = keys.vk(keycode) {
            on_key(KeyEvent { vk, down, time_ms });
        }
    }
}
