//! Left and right mouse button pressed together, as pure logic.
//!
//! The first button goes down before the second shows that a chord was meant. A left press passes at
//! once and is ended early when the chord completes, so nothing is dragged while talking. A right
//! press is held back for [`MOUSE_CHORD_WINDOW_MS`] and replayed if it stays alone, so no context
//! menu opens.

use crate::settings::limits::MOUSE_CHORD_WINDOW_MS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Left,
    Right,
}

/// Synthetic input that keeps the app under the cursor consistent with what was swallowed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Replay {
    LeftUp,
    RightDown,
    RightClick,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChordChange {
    Began,
    Ended,
}

/// What to do with one button event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ButtonVerdict {
    pub change: Option<ChordChange>,
    pub swallow: bool,
    pub replay: Option<Replay>,
    /// Call [`MouseChord::on_timeout`] once the chord window has passed.
    pub wait: bool,
}

#[derive(Debug, Default)]
pub struct MouseChord {
    /// When the left button went down, while its press is with the app.
    left_since: Option<u32>,
    /// When the right button went down, while its press is held back.
    right_held_back: Option<u32>,
    active: bool,
    swallow_left_up: bool,
    swallow_right_up: bool,
}

fn within_window(since: Option<u32>, now: u32) -> bool {
    since.is_some_and(|t| now.wrapping_sub(t) <= MOUSE_CHORD_WINDOW_MS)
}

impl MouseChord {
    /// Feeds one button event. `ready`: a recording may start now; otherwise presses just pass.
    pub fn on_button(&mut self, button: Button, is_down: bool, now: u32, ready: bool) -> ButtonVerdict {
        if !is_down {
            return self.on_up(button);
        }
        let lost_up = std::mem::take(self.swallow_up(button));
        let change = (lost_up && self.end()).then_some(ChordChange::Ended);
        let verdict = match button {
            Button::Left => self.on_left_down(now, ready),
            Button::Right => self.on_right_down(now, ready),
        };
        ButtonVerdict {
            change: change.or(verdict.change),
            ..verdict
        }
    }

    /// The chord window passed: a right press still held back was meant for the app.
    pub fn on_timeout(&mut self) -> Option<Replay> {
        self.right_held_back.take().map(|_| Replay::RightDown)
    }

    fn swallow_up(&mut self, button: Button) -> &mut bool {
        match button {
            Button::Left => &mut self.swallow_left_up,
            Button::Right => &mut self.swallow_right_up,
        }
    }

    fn end(&mut self) -> bool {
        std::mem::take(&mut self.active)
    }

    fn begin(&mut self, replay: Option<Replay>) -> ButtonVerdict {
        *self = Self {
            active: true,
            swallow_left_up: true,
            swallow_right_up: true,
            ..Self::default()
        };
        ButtonVerdict {
            change: Some(ChordChange::Began),
            swallow: true,
            replay,
            wait: false,
        }
    }

    fn on_left_down(&mut self, now: u32, ready: bool) -> ButtonVerdict {
        if ready && within_window(self.right_held_back, now) {
            return self.begin(None);
        }
        self.left_since = Some(now);
        ButtonVerdict {
            replay: self.on_timeout(),
            ..ButtonVerdict::default()
        }
    }

    fn on_right_down(&mut self, now: u32, ready: bool) -> ButtonVerdict {
        if ready && within_window(self.left_since, now) {
            return self.begin(Some(Replay::LeftUp));
        }
        if !ready || self.left_since.is_some() {
            return ButtonVerdict::default();
        }
        self.right_held_back = Some(now);
        ButtonVerdict {
            swallow: true,
            wait: true,
            ..ButtonVerdict::default()
        }
    }

    fn on_up(&mut self, button: Button) -> ButtonVerdict {
        if std::mem::take(self.swallow_up(button)) {
            return ButtonVerdict {
                change: self.end().then_some(ChordChange::Ended),
                swallow: true,
                ..ButtonVerdict::default()
            };
        }
        if button == Button::Left {
            self.left_since = None;
            return ButtonVerdict::default();
        }
        let held_back = self.right_held_back.take().is_some();
        ButtonVerdict {
            swallow: held_back,
            replay: held_back.then_some(Replay::RightClick),
            ..ButtonVerdict::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Button::{Left, Right};
    use super::*;

    const PASS: ButtonVerdict = ButtonVerdict {
        change: None,
        swallow: false,
        replay: None,
        wait: false,
    };

    fn swallowed(change: Option<ChordChange>, replay: Option<Replay>) -> ButtonVerdict {
        ButtonVerdict {
            change,
            swallow: true,
            replay,
            wait: false,
        }
    }

    #[test]
    fn left_first_ends_the_left_press_early() {
        let mut m = MouseChord::default();
        assert_eq!(m.on_button(Left, true, 0, true), PASS);
        assert_eq!(
            m.on_button(Right, true, 40, true),
            swallowed(Some(ChordChange::Began), Some(Replay::LeftUp))
        );
        assert_eq!(
            m.on_button(Left, false, 900, false),
            swallowed(Some(ChordChange::Ended), None)
        );
        assert_eq!(m.on_button(Right, false, 910, true), swallowed(None, None));
        assert_eq!(m.on_button(Left, true, 2000, true), PASS);
    }

    #[test]
    fn right_first_reaches_the_app_not_at_all() {
        let mut m = MouseChord::default();
        assert!(m.on_button(Right, true, 0, true).wait);
        assert_eq!(
            m.on_button(Left, true, 40, true),
            swallowed(Some(ChordChange::Began), None)
        );
        assert_eq!(m.on_timeout(), None);
        assert_eq!(
            m.on_button(Right, false, 900, false),
            swallowed(Some(ChordChange::Ended), None)
        );
        assert_eq!(m.on_button(Left, false, 910, true), swallowed(None, None));
    }

    #[test]
    fn a_quick_right_click_is_replayed_whole() {
        let mut m = MouseChord::default();
        m.on_button(Right, true, 0, true);
        assert_eq!(
            m.on_button(Right, false, 50, true),
            swallowed(None, Some(Replay::RightClick))
        );
        assert_eq!(m.on_timeout(), None);
    }

    #[test]
    fn a_held_right_button_is_replayed_after_the_window() {
        let mut m = MouseChord::default();
        m.on_button(Right, true, 0, true);
        assert_eq!(m.on_timeout(), Some(Replay::RightDown));
        assert_eq!(m.on_button(Left, true, 500, true), PASS);
        assert_eq!(m.on_button(Right, false, 900, true), PASS);
    }

    #[test]
    fn a_left_press_after_the_window_releases_the_right_one() {
        let mut m = MouseChord::default();
        m.on_button(Right, true, 0, true);
        let v = m.on_button(Left, true, MOUSE_CHORD_WINDOW_MS + 1, true);
        assert_eq!((v.swallow, v.replay), (false, Some(Replay::RightDown)));
        assert_eq!(v.change, None);
    }

    #[test]
    fn right_click_during_a_left_drag_passes() {
        let mut m = MouseChord::default();
        m.on_button(Left, true, 0, true);
        assert_eq!(m.on_button(Right, true, 1000, true), PASS);
        assert_eq!(m.on_button(Right, false, 1050, true), PASS);
        assert_eq!(m.on_button(Left, false, 1100, true), PASS);
    }

    #[test]
    fn everything_passes_when_not_ready() {
        let mut m = MouseChord::default();
        for (button, down) in [(Left, true), (Right, true), (Left, false), (Right, false)] {
            assert_eq!(m.on_button(button, down, 10, false), PASS);
        }
    }

    #[test]
    fn a_press_whose_release_was_never_seen_ends_the_chord() {
        let mut m = MouseChord::default();
        m.on_button(Left, true, 0, true);
        m.on_button(Right, true, 10, true);
        let v = m.on_button(Left, true, 5000, false);
        assert_eq!((v.change, v.swallow), (Some(ChordChange::Ended), false));
        assert_eq!(m.on_button(Left, false, 5050, true), PASS);
    }
}
