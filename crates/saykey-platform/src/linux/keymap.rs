//! Key codes: Linux's (evdev) and X11's symbols to the Windows virtual-key codes Saykey stores.

/// X11 key codes are evdev codes plus this.
pub const X11_OFFSET: u8 = 8;

/// evdev codes and what the key means on a US keyboard.
const BY_POSITION: [(u8, u16); 76] = [
    (1, 0x1B),
    (2, 0x31),
    (3, 0x32),
    (4, 0x33),
    (5, 0x34),
    (6, 0x35),
    (7, 0x36),
    (8, 0x37),
    (9, 0x38),
    (10, 0x39),
    (11, 0x30),
    (12, 0xBD),
    (13, 0xBB),
    (14, 0x08),
    (15, 0x09),
    (26, 0xDB),
    (27, 0xDD),
    (28, 0x0D),
    (39, 0xBA),
    (40, 0xDE),
    (41, 0xC0),
    (43, 0xDC),
    (51, 0xBC),
    (52, 0xBE),
    (53, 0xBF),
    (57, 0x20),
    (58, 0x14),
    (59, 0x70),
    (60, 0x71),
    (61, 0x72),
    (62, 0x73),
    (63, 0x74),
    (64, 0x75),
    (65, 0x76),
    (66, 0x77),
    (67, 0x78),
    (68, 0x79),
    (87, 0x7A),
    (88, 0x7B),
    (71, 0x67),
    (72, 0x68),
    (73, 0x69),
    (75, 0x64),
    (76, 0x65),
    (77, 0x66),
    (79, 0x61),
    (80, 0x62),
    (81, 0x63),
    (82, 0x60),
    (102, 0x24),
    (103, 0x26),
    (104, 0x21),
    (105, 0x25),
    (106, 0x27),
    (107, 0x23),
    (108, 0x28),
    (109, 0x22),
    (110, 0x2D),
    (111, 0x2E),
    (119, 0x13),
    (183, 0x7C),
    (184, 0x7D),
    (185, 0x7E),
    (186, 0x7F),
    (187, 0x80),
    (188, 0x81),
    (189, 0x82),
    (190, 0x83),
    (191, 0x84),
    (192, 0x85),
    (193, 0x86),
    (194, 0x87),
    (29, 0xA2),
    (42, 0xA0),
    (54, 0xA1),
    (56, 0xA4),
];

/// The letter rows of a US keyboard: first evdev code and its letters.
const LETTER_ROWS: [(u8, &[u8]); 3] = [(16, b"QWERTYUIOP"), (30, b"ASDFGHJKL"), (44, b"ZXCVBNM")];

/// Modifier symbols, which layouts and options such as "Caps Lock is Ctrl" move around.
fn modifier(keysym: u32) -> Option<u16> {
    Some(match keysym {
        0xFFE1 => 0xA0,
        0xFFE2 => 0xA1,
        0xFFE3 => 0xA2,
        0xFFE4 => 0xA3,
        // Alt and Meta.
        0xFFE9 | 0xFFE7 => 0xA4,
        // Alt, Meta and AltGr.
        0xFFEA | 0xFFE8 | 0xFE03 => 0xA5,
        0xFFEB => 0x5B,
        0xFFEC => 0x5C,
        _ => return None,
    })
}

fn letter(keysym: u32) -> Option<u16> {
    let c = u8::try_from(keysym).ok()?;
    c.is_ascii_alphabetic().then(|| u16::from(c.to_ascii_uppercase()))
}

fn by_position(evdev: u8) -> Option<u16> {
    let in_rows = LETTER_ROWS.iter().find_map(|&(first, letters)| {
        let index = usize::from(evdev.checked_sub(first)?);
        letters.get(index).copied().map(u16::from)
    });
    in_rows.or_else(|| {
        BY_POSITION
            .iter()
            .find(|&&(code, _)| code == evdev)
            .map(|&(_, vk)| vk)
    })
}

/// The virtual-key code of an X11 key: letters and modifiers by what the layout prints on the key,
/// everything else by position.
pub fn to_vk(keycode: u8, keysym: u32) -> Option<u16> {
    modifier(keysym)
        .or_else(|| letter(keysym))
        .or_else(|| by_position(keycode.checked_sub(X11_OFFSET)?))
}

/// The X11 symbol that types `c`.
pub fn keysym_of(c: char) -> u32 {
    match u32::from(c) {
        code @ (0x20..=0x7E | 0xA0..=0xFF) => code,
        code => 0x0100_0000 | code,
    }
}

#[cfg(test)]
mod tests {
    use super::{keysym_of, to_vk};

    #[test]
    fn letters_follow_the_layout() {
        // The key right of Tab on a French keyboard.
        assert_eq!(to_vk(24, u32::from(b'a')), Some(0x41));
        // The same key on a Persian one, which has no Latin letter.
        assert_eq!(to_vk(24, 0x0100_0636), Some(0x51));
    }

    #[test]
    fn modifiers_follow_options_such_as_caps_as_ctrl() {
        assert_eq!(to_vk(66, 0xFFE3), Some(0xA2));
        assert_eq!(to_vk(66, 0xFFE5), Some(0x14));
        assert_eq!(to_vk(133, 0xFFEB), Some(0x5B));
    }

    #[test]
    fn other_keys_go_by_position() {
        assert_eq!(to_vk(9, 0xFF1B), Some(0x1B));
        assert_eq!(to_vk(65, 0x20), Some(0x20));
        assert_eq!(to_vk(10, u32::from(b'&')), Some(0x31));
        assert_eq!(to_vk(255, 0), None);
    }

    #[test]
    fn characters_outside_latin1_use_unicode_symbols() {
        assert_eq!(keysym_of('ß'), 0xDF);
        assert_eq!(keysym_of('س'), 0x0100_0633);
    }
}
