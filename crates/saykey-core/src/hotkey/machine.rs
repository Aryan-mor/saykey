//! The hotkey state machine (hold to talk, tap for hands-free, Esc to cancel), as pure logic.
//!
//! The platform hook feeds every physical key event in and gets back what to do and whether to
//! swallow the key. It never looks at the clock itself: times come with the events.

use super::mouse::{Button, ButtonVerdict, ChordChange, MouseChord, Replay};
use crate::settings::schema::{HotkeyBinding, HotkeyMode};

pub mod vk {
    pub const SHIFT: u16 = 0x10;
    pub const CONTROL: u16 = 0x11;
    pub const MENU: u16 = 0x12;
    pub const ESCAPE: u16 = 0x1B;
    pub const SPACE: u16 = 0x20;
    pub const LWIN: u16 = 0x5B;
    pub const RWIN: u16 = 0x5C;
    pub const LSHIFT: u16 = 0xA0;
    pub const RSHIFT: u16 = 0xA1;
    pub const LCONTROL: u16 = 0xA2;
    pub const RCONTROL: u16 = 0xA3;
    pub const LMENU: u16 = 0xA4;
    pub const RMENU: u16 = 0xA5;
}

fn is_ctrl(k: u16) -> bool {
    matches!(k, vk::CONTROL | vk::LCONTROL | vk::RCONTROL)
}
fn is_win(k: u16) -> bool {
    matches!(k, vk::LWIN | vk::RWIN)
}
fn is_alt(k: u16) -> bool {
    matches!(k, vk::MENU | vk::LMENU | vk::RMENU)
}
fn is_shift(k: u16) -> bool {
    matches!(k, vk::SHIFT | vk::LSHIFT | vk::RSHIFT)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Start recording.
    Start,
    /// The chord was part of another shortcut: discard silently.
    Abort,
    /// Stop recording and insert.
    Finish,
    /// Stop recording and discard.
    Cancel,
    /// Recording continues hands-free.
    Lock,
    /// Cycle the pinned language.
    CyclePin,
}

/// What the hook should do with one key event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Verdict {
    pub action: Option<Action>,
    /// Do not pass the key on to the system.
    pub swallow: bool,
    /// Inject a masking key before this Win key-up so the Start menu stays closed.
    pub mask_win: bool,
}

/// What the hook should do with one mouse button event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MouseVerdict {
    pub action: Option<Action>,
    pub swallow: bool,
    pub replay: Option<Replay>,
    /// Call [`HotkeyMachine::on_mouse_timeout`] once the chord window has passed.
    pub wait: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Idle,
    /// Chord down since `t0`: a hold if it lasts past the threshold, else a tap.
    Pressed {
        t0: u32,
    },
    /// Recording without holding; `released` once the chord keys are all up again.
    HandsFree {
        released: bool,
    },
    /// Both mouse buttons down since `t0`: always hold to talk.
    MouseHeld {
        t0: u32,
    },
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "independent flags of one key-tracking state"
)]
pub struct HotkeyMachine {
    binding: HotkeyBinding,
    mode: HotkeyMode,
    hold_ms: u32,
    paused: bool,
    phase: Phase,
    down: [bool; 256],
    swallowed: [bool; 256],
    /// Ignore the chord until its keys are all released (after a finish, cancel or abort).
    wait_release: bool,
    /// The chord used the Win key: mask its key-up.
    win_dirty: bool,
    shift_tap: bool,
    mouse: MouseChord,
}

impl HotkeyMachine {
    pub fn new(binding: HotkeyBinding, mode: HotkeyMode, hold_ms: u32) -> Self {
        Self {
            binding,
            mode,
            hold_ms,
            paused: false,
            phase: Phase::Idle,
            down: [false; 256],
            swallowed: [false; 256],
            wait_release: false,
            win_dirty: false,
            shift_tap: false,
            mouse: MouseChord::default(),
        }
    }

    pub fn configure(&mut self, binding: HotkeyBinding, mode: HotkeyMode, hold_ms: u32) {
        self.binding = binding;
        self.mode = mode;
        self.hold_ms = hold_ms;
        self.reset();
    }

    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
        self.reset();
    }

    pub fn is_recording(&self) -> bool {
        self.phase != Phase::Idle
    }

    /// Recording ended from elsewhere (end of utterance, time limit, the HUD's ✕).
    pub fn reset(&mut self) {
        self.phase = Phase::Idle;
        self.shift_tap = false;
        self.wait_release = self.any_chord_key_down();
    }

    fn is_chord_key(&self, k: u16) -> bool {
        let b = &self.binding;
        b.key == Some(k)
            || (b.ctrl && is_ctrl(k))
            || (b.win && is_win(k))
            || (b.alt && is_alt(k))
            || (b.shift && is_shift(k))
    }

    fn any(&self, pred: fn(u16) -> bool) -> bool {
        (0u16..256).any(|k| self.down[k as usize] && pred(k))
    }

    /// Exactly the binding's modifiers are held, plus its key if it has one.
    fn chord_held(&self) -> bool {
        let b = &self.binding;
        b.ctrl == self.any(is_ctrl)
            && b.win == self.any(is_win)
            && b.alt == self.any(is_alt)
            && b.shift == self.any(is_shift)
            && b.key.is_none_or(|k| self.down[k as usize])
    }

    fn any_chord_key_down(&self) -> bool {
        (0u16..256).any(|k| self.down[k as usize] && self.is_chord_key(k))
    }

    fn held_long(&self, t0: u32, now: u32) -> bool {
        now.wrapping_sub(t0) >= self.hold_ms
    }

    fn end(&mut self, action: Action) -> Action {
        self.phase = Phase::Idle;
        self.shift_tap = false;
        self.wait_release = self.any_chord_key_down();
        action
    }

    /// Feeds one mouse button event. A press shorter than the hold threshold is discarded.
    pub fn on_mouse(&mut self, button: Button, is_down: bool, at_ms: u32) -> MouseVerdict {
        let ready = !self.paused && !self.is_recording();
        let ButtonVerdict {
            change,
            swallow,
            replay,
            wait,
        } = self.mouse.on_button(button, is_down, at_ms, ready);
        MouseVerdict {
            action: change.and_then(|c| self.mouse_action(c, at_ms)),
            swallow,
            replay,
            wait,
        }
    }

    pub fn on_mouse_timeout(&mut self) -> Option<Replay> {
        self.mouse.on_timeout()
    }

    fn mouse_action(&mut self, change: ChordChange, now: u32) -> Option<Action> {
        match (change, self.phase) {
            (ChordChange::Began, _) => {
                self.phase = Phase::MouseHeld { t0: now };
                Some(Action::Start)
            }
            (ChordChange::Ended, Phase::MouseHeld { t0 }) if self.held_long(t0, now) => {
                Some(self.end(Action::Finish))
            }
            (ChordChange::Ended, Phase::MouseHeld { .. }) => Some(self.end(Action::Abort)),
            (ChordChange::Ended, _) => None,
        }
    }

    /// Feeds one physical key event (`at_ms`: the event's timestamp).
    pub fn on_key(&mut self, key: u16, is_down: bool, at_ms: u32) -> Verdict {
        let k = usize::from(key.min(255));
        let repeat = is_down && self.down[k];
        self.down[k] = is_down;
        let mut v = Verdict::default();
        if !is_down && self.swallowed[k] {
            self.swallowed[k] = false;
            v.swallow = true;
        }
        if is_win(key) && !is_down && self.win_dirty {
            v.mask_win = true;
            self.win_dirty = false;
        }
        if self.paused || repeat {
            v.swallow |= repeat && self.swallowed[k];
            return v;
        }
        if self.wait_release && !self.any_chord_key_down() {
            self.wait_release = false;
        }
        v.action = match self.phase {
            Phase::Idle => self.idle(key, is_down, at_ms, &mut v),
            Phase::Pressed { t0 } => self.pressed(key, is_down, t0, at_ms, &mut v),
            Phase::HandsFree { released } => self.hands_free(key, is_down, released, &mut v),
            Phase::MouseHeld { .. } => self.mouse_held(key, is_down, &mut v),
        };
        if v.swallow && is_down {
            self.swallowed[k] = true;
        }
        v
    }

    fn completes_chord(&self, key: u16) -> bool {
        self.is_chord_key(key) && self.chord_held()
    }

    fn mark_chord_used(&mut self, key: u16, v: &mut Verdict) {
        v.swallow |= self.binding.key == Some(key);
        self.win_dirty |= self.binding.win || self.any(is_win);
    }

    fn idle(&mut self, key: u16, is_down: bool, now: u32, v: &mut Verdict) -> Option<Action> {
        if !is_down || self.wait_release || !self.completes_chord(key) {
            return None;
        }
        self.mark_chord_used(key, v);
        self.phase = match self.mode {
            HotkeyMode::ToggleOnly => Phase::HandsFree { released: false },
            HotkeyMode::HoldAndTap | HotkeyMode::HoldOnly => Phase::Pressed { t0: now },
        };
        Some(Action::Start)
    }

    fn pressed(&mut self, key: u16, is_down: bool, t0: u32, now: u32, v: &mut Verdict) -> Option<Action> {
        if is_down {
            return self.pressed_key_down(key, t0, now, v);
        }
        if is_shift(key) && self.shift_tap {
            self.shift_tap = false;
            v.swallow = true;
            return Some(Action::CyclePin);
        }
        if !self.is_chord_key(key) {
            return None;
        }
        if self.held_long(t0, now) || self.mode == HotkeyMode::HoldOnly {
            return Some(self.end(Action::Finish));
        }
        self.phase = Phase::HandsFree {
            released: !self.any_chord_key_down(),
        };
        Some(Action::Lock)
    }

    fn pressed_key_down(&mut self, key: u16, t0: u32, now: u32, v: &mut Verdict) -> Option<Action> {
        let long = self.held_long(t0, now);
        if key == vk::ESCAPE {
            v.swallow = true;
            return Some(self.end(Action::Cancel));
        }
        if key == vk::SPACE && long && self.mode == HotkeyMode::HoldAndTap {
            v.swallow = true;
            self.phase = Phase::HandsFree { released: false };
            return Some(Action::Lock);
        }
        if is_shift(key) && !self.binding.shift && long {
            v.swallow = true;
            self.shift_tap = true;
            return None;
        }
        if self.is_chord_key(key) {
            return None;
        }
        Some(self.end(Action::Abort))
    }

    fn hands_free(&mut self, key: u16, is_down: bool, released: bool, v: &mut Verdict) -> Option<Action> {
        if !is_down {
            if !released && !self.any_chord_key_down() {
                self.phase = Phase::HandsFree { released: true };
            }
            return None;
        }
        if key == vk::ESCAPE {
            v.swallow = true;
            return Some(self.end(Action::Cancel));
        }
        if released && self.completes_chord(key) {
            self.mark_chord_used(key, v);
            return Some(self.end(Action::Finish));
        }
        None
    }

    fn mouse_held(&mut self, key: u16, is_down: bool, v: &mut Verdict) -> Option<Action> {
        if !is_down || key != vk::ESCAPE {
            return None;
        }
        v.swallow = true;
        Some(self.end(Action::Cancel))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vk::*;

    fn machine() -> HotkeyMachine {
        HotkeyMachine::new(HotkeyBinding::default(), HotkeyMode::HoldAndTap, 250)
    }

    fn actions(m: &mut HotkeyMachine, events: &[(u16, bool, u32)]) -> Vec<Action> {
        events
            .iter()
            .filter_map(|&(k, d, t)| m.on_key(k, d, t).action)
            .collect()
    }

    #[test]
    fn hold_then_release_finishes() {
        let mut m = machine();
        let a = actions(
            &mut m,
            &[
                (LCONTROL, true, 0),
                (LWIN, true, 10),
                (LWIN, false, 900),
                (LCONTROL, false, 910),
            ],
        );
        assert_eq!(a, [Action::Start, Action::Finish]);
        assert!(!m.is_recording());
    }

    #[test]
    fn win_release_is_masked() {
        let mut m = machine();
        m.on_key(LCONTROL, true, 0);
        m.on_key(LWIN, true, 10);
        m.on_key(LCONTROL, false, 900);
        let v = m.on_key(LWIN, false, 910);
        assert!(v.mask_win && !v.swallow);
    }

    #[test]
    fn tap_locks_then_tap_finishes() {
        let mut m = machine();
        let a = actions(
            &mut m,
            &[
                (LCONTROL, true, 0),
                (LWIN, true, 10),
                (LWIN, false, 100),
                (LCONTROL, false, 110),
                (LCONTROL, true, 3000),
                (LWIN, true, 3010),
                (LWIN, false, 3050),
                (LCONTROL, false, 3060),
            ],
        );
        assert_eq!(a, [Action::Start, Action::Lock, Action::Finish]);
        assert!(!m.is_recording());
    }

    #[test]
    fn extra_key_aborts_without_swallowing() {
        let mut m = machine();
        m.on_key(LCONTROL, true, 0);
        assert_eq!(m.on_key(LWIN, true, 5).action, Some(Action::Start));
        let v = m.on_key(0x44, true, 30);
        assert_eq!(
            v,
            Verdict {
                action: Some(Action::Abort),
                swallow: false,
                mask_win: false
            }
        );
        assert_eq!(m.on_key(0x44, false, 60).action, None);
        assert_eq!(m.on_key(LWIN, false, 80).action, None);
    }

    #[test]
    fn escape_cancels_and_is_swallowed_both_ways() {
        let mut m = machine();
        actions(&mut m, &[(LCONTROL, true, 0), (LWIN, true, 1)]);
        let v = m.on_key(ESCAPE, true, 500);
        assert_eq!((v.action, v.swallow), (Some(Action::Cancel), true));
        assert!(m.on_key(ESCAPE, false, 520).swallow);
        assert!(!m.on_key(ESCAPE, true, 2000).swallow);
    }

    #[test]
    fn space_locks_and_shift_cycles_while_holding() {
        let mut m = machine();
        actions(&mut m, &[(LCONTROL, true, 0), (LWIN, true, 1)]);
        let v = m.on_key(LSHIFT, true, 400);
        assert!(v.swallow && v.action.is_none());
        let v = m.on_key(LSHIFT, false, 450);
        assert_eq!((v.action, v.swallow), (Some(Action::CyclePin), true));
        let v = m.on_key(SPACE, true, 600);
        assert_eq!((v.action, v.swallow), (Some(Action::Lock), true));
        assert!(m.on_key(SPACE, false, 650).swallow);
        let a = actions(
            &mut m,
            &[
                (LWIN, false, 700),
                (LCONTROL, false, 710),
                (LCONTROL, true, 2000),
                (LWIN, true, 2001),
            ],
        );
        assert_eq!(a, [Action::Finish]);
    }

    #[test]
    fn autorepeat_does_not_restart() {
        let mut m = machine();
        let a = actions(
            &mut m,
            &[
                (LCONTROL, true, 0),
                (LWIN, true, 1),
                (LWIN, true, 40),
                (LCONTROL, true, 70),
                (LWIN, true, 100),
            ],
        );
        assert_eq!(a, [Action::Start]);
    }

    #[test]
    fn chord_needs_exact_modifiers() {
        let mut m = machine();
        let a = actions(&mut m, &[(LSHIFT, true, 0), (LCONTROL, true, 1), (LWIN, true, 2)]);
        assert_eq!(a.len(), 0);
    }

    #[test]
    fn single_key_binding_is_swallowed() {
        let binding = HotkeyBinding {
            ctrl: false,
            win: false,
            alt: false,
            shift: false,
            key: Some(0x7C),
        };
        let mut m = HotkeyMachine::new(binding, HotkeyMode::HoldOnly, 250);
        let v = m.on_key(0x7C, true, 0);
        assert_eq!((v.action, v.swallow), (Some(Action::Start), true));
        let v = m.on_key(0x7C, false, 100);
        assert_eq!((v.action, v.swallow), (Some(Action::Finish), true));
    }

    #[test]
    fn toggle_only_mode() {
        let mut m = HotkeyMachine::new(HotkeyBinding::default(), HotkeyMode::ToggleOnly, 250);
        let a = actions(
            &mut m,
            &[
                (LCONTROL, true, 0),
                (LWIN, true, 1),
                (LWIN, false, 2000),
                (LCONTROL, false, 2001),
                (LCONTROL, true, 4000),
                (LWIN, true, 4001),
            ],
        );
        assert_eq!(a, [Action::Start, Action::Finish]);
    }

    #[test]
    fn paused_ignores_everything() {
        let mut m = machine();
        m.set_paused(true);
        assert_eq!(actions(&mut m, &[(LCONTROL, true, 0), (LWIN, true, 1)]).len(), 0);
    }

    #[test]
    fn external_reset_needs_release_before_rearming() {
        let mut m = machine();
        actions(&mut m, &[(LCONTROL, true, 0), (LWIN, true, 1)]);
        m.reset();
        assert_eq!(actions(&mut m, &[(LWIN, true, 50)]).len(), 0);
        let a = actions(
            &mut m,
            &[
                (LWIN, false, 60),
                (LCONTROL, false, 70),
                (LCONTROL, true, 90),
                (LWIN, true, 95),
            ],
        );
        assert_eq!(a, [Action::Start]);
    }

    fn press_both(m: &mut HotkeyMachine, at: u32) -> Option<Action> {
        m.on_mouse(Button::Left, true, at);
        m.on_mouse(Button::Right, true, at + 20).action
    }

    #[test]
    fn mouse_chord_records_while_held() {
        let mut m = machine();
        assert_eq!(press_both(&mut m, 0), Some(Action::Start));
        assert_eq!(m.on_mouse(Button::Right, false, 900).action, Some(Action::Finish));
        assert_eq!(m.on_mouse(Button::Left, false, 950).action, None);
        assert!(!m.is_recording());
    }

    #[test]
    fn short_mouse_chord_is_discarded() {
        let mut m = machine();
        press_both(&mut m, 0);
        assert_eq!(m.on_mouse(Button::Left, false, 150).action, Some(Action::Abort));
    }

    #[test]
    fn escape_cancels_a_mouse_recording_and_its_releases_stay_swallowed() {
        let mut m = machine();
        press_both(&mut m, 0);
        let v = m.on_key(ESCAPE, true, 500);
        assert_eq!((v.action, v.swallow), (Some(Action::Cancel), true));
        for button in [Button::Left, Button::Right] {
            let v = m.on_mouse(button, false, 600);
            assert_eq!((v.action, v.swallow), (None, true));
        }
    }

    #[test]
    fn external_reset_keeps_mouse_releases_swallowed() {
        let mut m = machine();
        press_both(&mut m, 0);
        m.reset();
        for button in [Button::Left, Button::Right] {
            let v = m.on_mouse(button, false, 600);
            assert_eq!((v.action, v.swallow), (None, true));
        }
        assert_eq!(press_both(&mut m, 1000), Some(Action::Start));
    }

    #[test]
    fn keyboard_and_mouse_do_not_both_start() {
        let mut m = machine();
        press_both(&mut m, 0);
        let keys = [(LCONTROL, true, 300), (LWIN, true, 310)];
        assert_eq!(actions(&mut m, &keys).len(), 0);

        let mut m = machine();
        assert_eq!(actions(&mut m, &keys), [Action::Start]);
        assert_eq!(press_both(&mut m, 400), None);
        assert!(!m.on_mouse(Button::Right, false, 500).swallow);
    }

    #[test]
    fn paused_ignores_the_mouse_chord() {
        let mut m = machine();
        m.set_paused(true);
        assert_eq!(press_both(&mut m, 0), None);
    }
}
