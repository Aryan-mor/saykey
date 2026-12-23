//! macOS key codes (positions on a US keyboard) to Windows virtual-key codes.

const KEYS: [(u16, u16); 86] = [
    (0, 0x41),
    (1, 0x53),
    (2, 0x44),
    (3, 0x46),
    (4, 0x48),
    (5, 0x47),
    (6, 0x5A),
    (7, 0x58),
    (8, 0x43),
    (9, 0x56),
    (11, 0x42),
    (12, 0x51),
    (13, 0x57),
    (14, 0x45),
    (15, 0x52),
    (16, 0x59),
    (17, 0x54),
    (18, 0x31),
    (19, 0x32),
    (20, 0x33),
    (21, 0x34),
    (22, 0x36),
    (23, 0x35),
    (24, 0xBB),
    (25, 0x39),
    (26, 0x37),
    (27, 0xBD),
    (28, 0x38),
    (29, 0x30),
    (30, 0xDD),
    (31, 0x4F),
    (32, 0x55),
    (33, 0xDB),
    (34, 0x49),
    (35, 0x50),
    (36, 0x0D),
    (37, 0x4C),
    (38, 0x4A),
    (39, 0xDE),
    (40, 0x4B),
    (41, 0xBA),
    (42, 0xDC),
    (43, 0xBC),
    (44, 0xBF),
    (45, 0x4E),
    (46, 0x4D),
    (47, 0xBE),
    (48, 0x09),
    (49, 0x20),
    (50, 0xC0),
    (51, 0x08),
    (53, 0x1B),
    (57, 0x14),
    (64, 0x80),
    (79, 0x81),
    (80, 0x82),
    (90, 0x83),
    (82, 0x60),
    (83, 0x61),
    (84, 0x62),
    (85, 0x63),
    (86, 0x64),
    (87, 0x65),
    (88, 0x66),
    (89, 0x67),
    (91, 0x68),
    (92, 0x69),
    (96, 0x74),
    (97, 0x75),
    (98, 0x76),
    (99, 0x72),
    (100, 0x77),
    (101, 0x78),
    (103, 0x7A),
    (105, 0x7C),
    (106, 0x7F),
    (107, 0x7D),
    (109, 0x79),
    (111, 0x7B),
    (113, 0x7E),
    (115, 0x24),
    (116, 0x21),
    (117, 0x2E),
    (118, 0x73),
    (120, 0x71),
    (122, 0x70),
];
const ARROWS: [(u16, u16); 5] = [(119, 0x23), (121, 0x22), (123, 0x25), (124, 0x27), (125, 0x28)];
const ARROW_UP: (u16, u16) = (126, 0x26);

/// A modifier key: its virtual-key code and the event flags that say it is down.
#[derive(Clone, Copy)]
pub struct Modifier {
    pub keycode: u16,
    pub vk: u16,
    /// Set while this very key is down.
    pub own_flag: u64,
    /// The own flags of this key and its twin on the other side.
    pub both_flags: u64,
    /// Set while either is down.
    pub kind_flag: u64,
}

const fn modifier(keycode: u16, vk: u16, own_flag: u64, both_flags: u64, kind_flag: u64) -> Modifier {
    Modifier {
        keycode,
        vk,
        own_flag,
        both_flags,
        kind_flag,
    }
}

const SHIFT: u64 = 0x2_0000;
const CONTROL: u64 = 0x4_0000;
const OPTION: u64 = 0x8_0000;
const COMMAND: u64 = 0x10_0000;

/// Command stands where Windows has the Windows key.
pub const MODIFIERS: [Modifier; 8] = [
    modifier(56, 0xA0, 0x02, 0x06, SHIFT),
    modifier(60, 0xA1, 0x04, 0x06, SHIFT),
    modifier(59, 0xA2, 0x01, 0x2001, CONTROL),
    modifier(62, 0xA3, 0x2000, 0x2001, CONTROL),
    modifier(58, 0xA4, 0x20, 0x60, OPTION),
    modifier(61, 0xA5, 0x40, 0x60, OPTION),
    modifier(55, 0x5B, 0x08, 0x18, COMMAND),
    modifier(54, 0x5C, 0x10, 0x18, COMMAND),
];

impl Modifier {
    pub fn of(keycode: u16) -> Option<Self> {
        MODIFIERS.iter().find(|m| m.keycode == keycode).copied()
    }

    /// Whether `flags` say the key is down. Synthetic events may only tell the kind of key.
    pub fn is_down(self, flags: u64) -> bool {
        if flags & self.both_flags == 0 {
            flags & self.kind_flag != 0
        } else {
            flags & self.own_flag != 0
        }
    }
}

pub fn to_vk(keycode: u16) -> Option<u16> {
    KEYS.iter()
        .chain(&ARROWS)
        .chain([&ARROW_UP])
        .find(|(code, _)| *code == keycode)
        .map(|&(_, vk)| vk)
}

#[cfg(test)]
mod tests {
    use super::{MODIFIERS, Modifier, to_vk};

    #[test]
    fn keys_have_windows_codes() {
        assert_eq!(to_vk(53), Some(0x1B));
        assert_eq!(to_vk(49), Some(0x20));
        assert_eq!(to_vk(126), Some(0x26));
        assert_eq!(to_vk(63), None);
    }

    #[test]
    fn left_and_right_modifiers_are_told_apart() {
        let left = Modifier::of(55).expect("left command");
        let right = Modifier::of(54).expect("right command");
        let left_only = left.kind_flag | left.own_flag;
        assert!(left.is_down(left_only) && !right.is_down(left_only));
        assert!(left.is_down(left.kind_flag));
        assert!(MODIFIERS.iter().all(|m| !m.is_down(0)));
    }
}
