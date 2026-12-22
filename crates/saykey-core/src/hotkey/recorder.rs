//! Records a new hotkey from real key presses: the largest chord held before everything is released.
//! While recording every key is swallowed, so chords like Ctrl+Win do not reach the system.

use super::machine::vk;
use crate::settings::schema::HotkeyBinding;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recorded {
    Binding(HotkeyBinding),
    /// Esc pressed on its own.
    Cancelled,
}

/// What to do with one key event while recording.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RecorderVerdict {
    pub swallow: bool,
    pub mask_win: bool,
    pub done: Option<Recorded>,
    /// The keys held now, after a new key went down (for showing them while recording).
    pub held: Option<HotkeyBinding>,
}

#[derive(Default)]
pub struct ChordRecorder {
    down: Vec<u16>,
    best: Option<HotkeyBinding>,
}

fn size(b: HotkeyBinding) -> usize {
    [b.ctrl, b.win, b.alt, b.shift, b.key.is_some()]
        .iter()
        .filter(|x| **x)
        .count()
}

impl ChordRecorder {
    pub fn new() -> Self {
        Self::default()
    }

    fn current(&self) -> HotkeyBinding {
        let has = |keys: &[u16]| self.down.iter().any(|k| keys.contains(k));
        HotkeyBinding {
            ctrl: has(&[vk::CONTROL, vk::LCONTROL, vk::RCONTROL]),
            win: has(&[vk::LWIN, vk::RWIN]),
            alt: has(&[vk::MENU, vk::LMENU]),
            shift: has(&[vk::SHIFT, vk::LSHIFT, vk::RSHIFT]),
            // Right Alt alone is a common single-key binding, so it counts as a key, not as Alt.
            key: self.down.iter().copied().find(|k| !is_plain_modifier(*k)),
        }
    }

    pub fn on_key(&mut self, key: u16, is_down: bool) -> RecorderVerdict {
        let mut v = RecorderVerdict {
            swallow: true,
            ..RecorderVerdict::default()
        };
        if is_down {
            if key == vk::ESCAPE && self.down.is_empty() {
                v.done = Some(Recorded::Cancelled);
                return v;
            }
            if self.down.contains(&key) {
                return v;
            }
            self.down.push(key);
            let now = self.current();
            v.held = Some(now);
            if self.best.is_none_or(|b| size(now) >= size(b)) {
                self.best = Some(now);
            }
            return v;
        }
        self.down.retain(|k| *k != key);
        v.mask_win = matches!(key, vk::LWIN | vk::RWIN);
        if self.down.is_empty() {
            v.done = self
                .best
                .take()
                .filter(HotkeyBinding::is_valid)
                .map(Recorded::Binding);
        }
        v
    }
}

fn is_plain_modifier(k: u16) -> bool {
    matches!(
        k,
        vk::CONTROL
            | vk::LCONTROL
            | vk::RCONTROL
            | vk::LWIN
            | vk::RWIN
            | vk::MENU
            | vk::LMENU
            | vk::SHIFT
            | vk::LSHIFT
            | vk::RSHIFT
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use vk::*;

    fn record(events: &[(u16, bool)]) -> Option<Recorded> {
        let mut r = ChordRecorder::new();
        events.iter().filter_map(|&(k, d)| r.on_key(k, d).done).last()
    }

    #[test]
    fn records_the_largest_chord() {
        let got = record(&[(LCONTROL, true), (LWIN, true), (LWIN, false), (LCONTROL, false)]);
        assert_eq!(got, Some(Recorded::Binding(HotkeyBinding::default())));
    }

    #[test]
    fn records_modifier_plus_key() {
        let got = record(&[
            (LCONTROL, true),
            (LSHIFT, true),
            (0x44, true),
            (0x44, false),
            (LSHIFT, false),
            (LCONTROL, false),
        ]);
        let want = HotkeyBinding {
            ctrl: true,
            win: false,
            alt: false,
            shift: true,
            key: Some(0x44),
        };
        assert_eq!(got, Some(Recorded::Binding(want)));
    }

    #[test]
    fn right_alt_is_a_single_key() {
        let got = record(&[(RMENU, true), (RMENU, false)]);
        let want = HotkeyBinding {
            ctrl: false,
            win: false,
            alt: false,
            shift: false,
            key: Some(RMENU),
        };
        assert_eq!(got, Some(Recorded::Binding(want)));
    }

    #[test]
    fn reports_held_keys_once_per_new_key() {
        let mut r = ChordRecorder::new();
        let ctrl = HotkeyBinding {
            ctrl: true,
            win: false,
            alt: false,
            shift: false,
            key: None,
        };
        assert_eq!(r.on_key(LCONTROL, true).held, Some(ctrl));
        assert_eq!(r.on_key(LCONTROL, true).held, None);
        assert_eq!(r.on_key(LCONTROL, false).held, None);
    }

    #[test]
    fn escape_cancels() {
        assert_eq!(record(&[(ESCAPE, true)]), Some(Recorded::Cancelled));
    }
}
