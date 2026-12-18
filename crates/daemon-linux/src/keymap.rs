//! Linux `input-event-codes.h` (evdev) ↔ `daemon_common::action::vk` va Unicode ketma-ketliklari.
//!
//! Platformadan mustaqil modul — Windows va macOS'da ham test qilinadi.

#![allow(dead_code)]

use yangi_klaviyatura_daemon_common::action::vk;

// Standart Linux `input-event-codes.h` kodlari.
pub const KEY_1: u16 = 2;
pub const KEY_2: u16 = 3;
pub const KEY_3: u16 = 4;
pub const KEY_4: u16 = 5;
pub const KEY_5: u16 = 6;
pub const KEY_6: u16 = 7;
pub const KEY_7: u16 = 8;
pub const KEY_8: u16 = 9;
pub const KEY_9: u16 = 10;
pub const KEY_0: u16 = 11;
pub const KEY_MINUS: u16 = 12;
pub const KEY_EQUAL: u16 = 13;
pub const KEY_BACKSPACE: u16 = 14;
pub const KEY_TAB: u16 = 15;
pub const KEY_Q: u16 = 16;
pub const KEY_W: u16 = 17;
pub const KEY_E: u16 = 18;
pub const KEY_R: u16 = 19;
pub const KEY_T: u16 = 20;
pub const KEY_Y: u16 = 21;
pub const KEY_U: u16 = 22;
pub const KEY_I: u16 = 23;
pub const KEY_O: u16 = 24;
pub const KEY_P: u16 = 25;
pub const KEY_LEFTBRACE: u16 = 26;
pub const KEY_RIGHTBRACE: u16 = 27;
pub const KEY_ENTER: u16 = 28;
pub const KEY_LEFTCTRL: u16 = 29;
pub const KEY_A: u16 = 30;
pub const KEY_S: u16 = 31;
pub const KEY_D: u16 = 32;
pub const KEY_F: u16 = 33;
pub const KEY_G: u16 = 34;
pub const KEY_H: u16 = 35;
pub const KEY_J: u16 = 36;
pub const KEY_K: u16 = 37;
pub const KEY_L: u16 = 38;
pub const KEY_SEMICOLON: u16 = 39;
pub const KEY_APOSTROPHE: u16 = 40;
pub const KEY_GRAVE: u16 = 41;
pub const KEY_LEFTSHIFT: u16 = 42;
pub const KEY_BACKSLASH: u16 = 43;
pub const KEY_Z: u16 = 44;
pub const KEY_X: u16 = 45;
pub const KEY_C: u16 = 46;
pub const KEY_V: u16 = 47;
pub const KEY_B: u16 = 48;
pub const KEY_N: u16 = 49;
pub const KEY_M: u16 = 50;
pub const KEY_COMMA: u16 = 51;
pub const KEY_DOT: u16 = 52;
pub const KEY_SLASH: u16 = 53;
pub const KEY_RIGHTSHIFT: u16 = 54;
pub const KEY_LEFTALT: u16 = 56;
pub const KEY_SPACE: u16 = 57;
pub const KEY_CAPSLOCK: u16 = 58;
pub const KEY_RIGHTCTRL: u16 = 97;
pub const KEY_RIGHTALT: u16 = 100;
pub const KEY_HOME: u16 = 102;
pub const KEY_UP: u16 = 103;
pub const KEY_LEFT: u16 = 105;
pub const KEY_RIGHT: u16 = 106;
pub const KEY_END: u16 = 107;
pub const KEY_DOWN: u16 = 108;
pub const KEY_DELETE: u16 = 111;
pub const KEY_LEFTMETA: u16 = 125;
pub const KEY_RIGHTMETA: u16 = 126;

/// Linux evdev tugma kodini umumiy virtual key kodiga aylantiradi.
pub fn evdev_code_to_vk(code: u16) -> u32 {
    match code {
        KEY_A => vk::A,
        KEY_B => vk::A + (b'B' - b'A') as u32,
        KEY_C => vk::A + (b'C' - b'A') as u32,
        KEY_D => vk::A + (b'D' - b'A') as u32,
        KEY_E => vk::A + (b'E' - b'A') as u32,
        KEY_F => vk::A + (b'F' - b'A') as u32,
        KEY_G => vk::A + (b'G' - b'A') as u32,
        KEY_H => vk::A + (b'H' - b'A') as u32,
        KEY_I => vk::A + (b'I' - b'A') as u32,
        KEY_J => vk::A + (b'J' - b'A') as u32,
        KEY_K => vk::A + (b'K' - b'A') as u32,
        KEY_L => vk::A + (b'L' - b'A') as u32,
        KEY_M => vk::A + (b'M' - b'A') as u32,
        KEY_N => vk::A + (b'N' - b'A') as u32,
        KEY_O => vk::A + (b'O' - b'A') as u32,
        KEY_P => vk::A + (b'P' - b'A') as u32,
        KEY_Q => vk::A + (b'Q' - b'A') as u32,
        KEY_R => vk::A + (b'R' - b'A') as u32,
        KEY_S => vk::A + (b'S' - b'A') as u32,
        KEY_T => vk::A + (b'T' - b'A') as u32,
        KEY_U => vk::A + (b'U' - b'A') as u32,
        KEY_V => vk::A + (b'V' - b'A') as u32,
        KEY_W => vk::A + (b'W' - b'A') as u32,
        KEY_X => vk::A + (b'X' - b'A') as u32,
        KEY_Y => vk::Y,
        KEY_Z => vk::A + (b'Z' - b'A') as u32,
        KEY_BACKSPACE => vk::BACK,
        KEY_DELETE => vk::DELETE,
        KEY_HOME => vk::HOME,
        KEY_END => vk::END,
        KEY_LEFT => vk::LEFT,
        KEY_RIGHT => vk::RIGHT,
        KEY_UP => vk::UP,
        KEY_DOWN => vk::DOWN,
        _ => 0,
    }
}

/// US-QWERTY bo'yicha evdev tugma kodini belgiga aylantiradi.
pub fn evdev_code_to_char(code: u16, shift: bool, caps_lock: bool) -> Option<char> {
    let upper = shift ^ caps_lock;
    let letter = match code {
        KEY_A => Some('a'),
        KEY_B => Some('b'),
        KEY_C => Some('c'),
        KEY_D => Some('d'),
        KEY_E => Some('e'),
        KEY_F => Some('f'),
        KEY_G => Some('g'),
        KEY_H => Some('h'),
        KEY_I => Some('i'),
        KEY_J => Some('j'),
        KEY_K => Some('k'),
        KEY_L => Some('l'),
        KEY_M => Some('m'),
        KEY_N => Some('n'),
        KEY_O => Some('o'),
        KEY_P => Some('p'),
        KEY_Q => Some('q'),
        KEY_R => Some('r'),
        KEY_S => Some('s'),
        KEY_T => Some('t'),
        KEY_U => Some('u'),
        KEY_V => Some('v'),
        KEY_W => Some('w'),
        KEY_X => Some('x'),
        KEY_Y => Some('y'),
        KEY_Z => Some('z'),
        _ => None,
    };
    if let Some(ch) = letter {
        return Some(if upper { ch.to_ascii_uppercase() } else { ch });
    }

    let pair = match code {
        KEY_1 => ('1', '!'),
        KEY_2 => ('2', '@'),
        KEY_3 => ('3', '#'),
        KEY_4 => ('4', '$'),
        KEY_5 => ('5', '%'),
        KEY_6 => ('6', '^'),
        KEY_7 => ('7', '&'),
        KEY_8 => ('8', '*'),
        KEY_9 => ('9', '('),
        KEY_0 => ('0', ')'),
        KEY_MINUS => ('-', '_'),
        KEY_EQUAL => ('=', '+'),
        KEY_LEFTBRACE => ('[', '{'),
        KEY_RIGHTBRACE => (']', '}'),
        KEY_SEMICOLON => (';', ':'),
        KEY_APOSTROPHE => ('\'', '"'),
        KEY_GRAVE => ('`', '~'),
        KEY_BACKSLASH => ('\\', '|'),
        KEY_COMMA => (',', '<'),
        KEY_DOT => ('.', '>'),
        KEY_SLASH => ('/', '?'),
        KEY_SPACE => (' ', ' '),
        KEY_ENTER => ('\n', '\n'),
        KEY_TAB => ('\t', '\t'),
        _ => return None,
    };
    Some(if shift { pair.1 } else { pair.0 })
}

/// ASCII belgini `(evdev_code, shift_kerakmi)` juftligiga qaytaradi.
pub fn char_to_evdev_stroke(ch: char) -> Option<(u16, bool)> {
    let out = match ch {
        'a' => (KEY_A, false),
        'b' => (KEY_B, false),
        'c' => (KEY_C, false),
        'd' => (KEY_D, false),
        'e' => (KEY_E, false),
        'f' => (KEY_F, false),
        'g' => (KEY_G, false),
        'h' => (KEY_H, false),
        'i' => (KEY_I, false),
        'j' => (KEY_J, false),
        'k' => (KEY_K, false),
        'l' => (KEY_L, false),
        'm' => (KEY_M, false),
        'n' => (KEY_N, false),
        'o' => (KEY_O, false),
        'p' => (KEY_P, false),
        'q' => (KEY_Q, false),
        'r' => (KEY_R, false),
        's' => (KEY_S, false),
        't' => (KEY_T, false),
        'u' => (KEY_U, false),
        'v' => (KEY_V, false),
        'w' => (KEY_W, false),
        'x' => (KEY_X, false),
        'y' => (KEY_Y, false),
        'z' => (KEY_Z, false),
        'A'..='Z' => {
            let (code, _) = char_to_evdev_stroke(ch.to_ascii_lowercase())?;
            (code, true)
        }
        '0' => (KEY_0, false),
        '1' => (KEY_1, false),
        '2' => (KEY_2, false),
        '3' => (KEY_3, false),
        '4' => (KEY_4, false),
        '5' => (KEY_5, false),
        '6' => (KEY_6, false),
        '7' => (KEY_7, false),
        '8' => (KEY_8, false),
        '9' => (KEY_9, false),
        ' ' => (KEY_SPACE, false),
        '\n' => (KEY_ENTER, false),
        '\t' => (KEY_TAB, false),
        '\'' => (KEY_APOSTROPHE, false),
        '"' => (KEY_APOSTROPHE, true),
        '`' => (KEY_GRAVE, false),
        '~' => (KEY_GRAVE, true),
        '-' => (KEY_MINUS, false),
        '_' => (KEY_MINUS, true),
        '=' => (KEY_EQUAL, false),
        '+' => (KEY_EQUAL, true),
        ',' => (KEY_COMMA, false),
        '<' => (KEY_COMMA, true),
        '.' => (KEY_DOT, false),
        '>' => (KEY_DOT, true),
        '/' => (KEY_SLASH, false),
        '?' => (KEY_SLASH, true),
        ';' => (KEY_SEMICOLON, false),
        ':' => (KEY_SEMICOLON, true),
        '!' => (KEY_1, true),
        '@' => (KEY_2, true),
        '#' => (KEY_3, true),
        '$' => (KEY_4, true),
        '%' => (KEY_5, true),
        '^' => (KEY_6, true),
        '&' => (KEY_7, true),
        '*' => (KEY_8, true),
        '(' => (KEY_9, true),
        ')' => (KEY_0, true),
        '[' => (KEY_LEFTBRACE, false),
        '{' => (KEY_LEFTBRACE, true),
        ']' => (KEY_RIGHTBRACE, false),
        '}' => (KEY_RIGHTBRACE, true),
        '\\' => (KEY_BACKSLASH, false),
        '|' => (KEY_BACKSLASH, true),
        _ => return None,
    };
    Some(out)
}

/// Non-ASCII Unicode belgi uchun `Ctrl+Shift+U` ortidan yuboriladigan
/// hex tugma kodlari (`ö` → `00f6` → `[KEY_F, KEY_6]`).
pub fn unicode_hex_keys(ch: char) -> Vec<u16> {
    format!("{:x}", ch as u32)
        .chars()
        .filter_map(|hex| match hex {
            '0' => Some(KEY_0),
            '1' => Some(KEY_1),
            '2' => Some(KEY_2),
            '3' => Some(KEY_3),
            '4' => Some(KEY_4),
            '5' => Some(KEY_5),
            '6' => Some(KEY_6),
            '7' => Some(KEY_7),
            '8' => Some(KEY_8),
            '9' => Some(KEY_9),
            'a' => Some(KEY_A),
            'b' => Some(KEY_B),
            'c' => Some(KEY_C),
            'd' => Some(KEY_D),
            'e' => Some(KEY_E),
            'f' => Some(KEY_F),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_letters_with_shift_and_capslock() {
        assert_eq!(evdev_code_to_char(KEY_O, false, false), Some('o'));
        assert_eq!(evdev_code_to_char(KEY_O, true, false), Some('O'));
        assert_eq!(evdev_code_to_char(KEY_O, false, true), Some('O'));
        assert_eq!(evdev_code_to_char(KEY_O, true, true), Some('o'));
        assert_eq!(evdev_code_to_char(KEY_APOSTROPHE, false, false), Some('\''));
        assert_eq!(evdev_code_to_char(KEY_SPACE, false, false), Some(' '));
    }

    #[test]
    fn maps_vk_for_toggle_and_navigation() {
        assert_eq!(evdev_code_to_vk(KEY_Y), vk::Y);
        assert_eq!(evdev_code_to_vk(KEY_BACKSPACE), vk::BACK);
        assert_eq!(evdev_code_to_vk(KEY_LEFT), vk::LEFT);
        assert_eq!(evdev_code_to_vk(KEY_X), 0x58);
        assert_eq!(evdev_code_to_vk(KEY_V), 0x56);
    }

    #[test]
    fn unicode_hex_sequences_for_new_uzbek_letters() {
        // ö = U+00F6, ğ = U+011F, ş = U+015F, ç = U+00E7
        assert_eq!(unicode_hex_keys('ö'), vec![KEY_F, KEY_6]);
        assert_eq!(unicode_hex_keys('ğ'), vec![KEY_1, KEY_1, KEY_F]);
        assert_eq!(unicode_hex_keys('ş'), vec![KEY_1, KEY_5, KEY_F]);
        assert_eq!(unicode_hex_keys('ç'), vec![KEY_E, KEY_7]);
    }

    #[test]
    fn ascii_roundtrip_strokes() {
        assert_eq!(char_to_evdev_stroke('\''), Some((KEY_APOSTROPHE, false)));
        assert_eq!(char_to_evdev_stroke('O'), Some((KEY_O, true)));
        assert_eq!(char_to_evdev_stroke('ö'), None);
    }
}
