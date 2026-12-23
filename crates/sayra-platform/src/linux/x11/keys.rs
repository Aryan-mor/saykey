//! The keyboard mapping of the X server.

use x11rb::connection::Connection as _;
use x11rb::protocol::xproto::{ConnectionExt as _, Keycode};

use super::X11;
use crate::linux::{keymap, os_err};
use crate::types::PlatformError;

pub struct Keys {
    first: Keycode,
    per_key: usize,
    keysyms: Vec<u32>,
}

impl Keys {
    pub fn load(x: &X11) -> Result<Self, PlatformError> {
        let setup = x.conn.setup();
        let first = setup.min_keycode;
        let count = setup.max_keycode - first + 1;
        let reply = x
            .conn
            .get_keyboard_mapping(first, count)
            .map_err(os_err)?
            .reply()
            .map_err(os_err)?;
        Ok(Self {
            first,
            per_key: usize::from(reply.keysyms_per_keycode).max(1),
            keysyms: reply.keysyms,
        })
    }

    pub fn per_key(&self) -> u8 {
        self.per_key as u8
    }

    fn rows(&self) -> impl DoubleEndedIterator<Item = (Keycode, &[u32])> {
        self.keysyms
            .chunks(self.per_key)
            .enumerate()
            .map(|(i, row)| (self.first + i as u8, row))
    }

    pub fn vk(&self, keycode: Keycode) -> Option<u16> {
        let index = usize::from(keycode.checked_sub(self.first)?) * self.per_key;
        keymap::to_vk(keycode, *self.keysyms.get(index)?)
    }

    /// Every key with this virtual-key code.
    pub fn with_vk(&self, vk: u16) -> impl Iterator<Item = Keycode> {
        self.rows()
            .filter(move |(code, row)| keymap::to_vk(*code, row[0]) == Some(vk))
            .map(|(code, _)| code)
    }

    /// The key that types `keysym` in the layout `group` (0 or 1), and whether it needs Shift.
    pub fn typing(&self, keysym: u32, group: usize) -> Option<(Keycode, bool)> {
        let level = |row: &[u32]| (0..2).find(|l| row.get(group * 2 + l) == Some(&keysym));
        self.rows().find_map(|(code, row)| Some((code, level(row)? == 1)))
    }

    /// Keys without any meaning, which can be given one for a moment.
    pub fn spare(&self) -> Vec<Keycode> {
        self.rows()
            .rev()
            .filter(|(_, row)| row.iter().all(|&k| k == 0))
            .map(|(code, _)| code)
            .collect()
    }
}
