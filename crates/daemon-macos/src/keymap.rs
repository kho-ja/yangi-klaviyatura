//! macOS `CGKeyCode` (Carbon HIToolbox) → umumiy `daemon_common::action::vk` tarjimasi.
//!
//! Platformadan mustaqil modul — Windows va Linux'da ham test qilinadi.

use yangi_klaviyatura_daemon_common::action::vk;

/// macOS `kVK_Delete` (Backspace).
pub const KVK_DELETE: u16 = 0x33;

/// macOS `CGKeyCode` ni umumiy virtual key kodiga aylantiradi.
///
/// Harflar (`A`..`Z`), Backspace, Delete va kursor tugmalari aniq moslanadi;
/// boshqa belgilar uchun `0` qaytariladi (ularda `KeyEvent.ch` yetarli).
pub fn cg_keycode_to_vk(keycode: u16) -> u32 {
    match keycode {
        // Harflar (ANSI layout)
        0x00 => vk::A,
        0x0B => vk::A + (b'B' - b'A') as u32,
        0x08 => vk::A + (b'C' - b'A') as u32,
        0x02 => vk::A + (b'D' - b'A') as u32,
        0x0E => vk::A + (b'E' - b'A') as u32,
        0x03 => vk::A + (b'F' - b'A') as u32,
        0x05 => vk::A + (b'G' - b'A') as u32,
        0x04 => vk::A + (b'H' - b'A') as u32,
        0x22 => vk::A + (b'I' - b'A') as u32,
        0x26 => vk::A + (b'J' - b'A') as u32,
        0x28 => vk::A + (b'K' - b'A') as u32,
        0x25 => vk::A + (b'L' - b'A') as u32,
        0x2E => vk::A + (b'M' - b'A') as u32,
        0x2D => vk::A + (b'N' - b'A') as u32,
        0x1F => vk::A + (b'O' - b'A') as u32,
        0x23 => vk::A + (b'P' - b'A') as u32,
        0x0C => vk::A + (b'Q' - b'A') as u32,
        0x0F => vk::A + (b'R' - b'A') as u32,
        0x01 => vk::A + (b'S' - b'A') as u32,
        0x11 => vk::A + (b'T' - b'A') as u32,
        0x20 => vk::A + (b'U' - b'A') as u32,
        0x09 => vk::A + (b'V' - b'A') as u32,
        0x0D => vk::A + (b'W' - b'A') as u32,
        0x07 => vk::A + (b'X' - b'A') as u32,
        0x10 => vk::Y,
        0x06 => vk::A + (b'Z' - b'A') as u32,
        // Maxsus va kursor tugmalari
        KVK_DELETE => vk::BACK,
        0x75 => vk::DELETE, // Forward Delete
        0x73 => vk::HOME,
        0x77 => vk::END,
        0x7B => vk::LEFT,
        0x7C => vk::RIGHT,
        0x7D => vk::DOWN,
        0x7E => vk::UP,
        _ => 0,
    }
}

/// `KeyEvent.vk` qiymatini layoutga mos ravishda aniqlaydi.
///
/// Dvorak/Colemak kabi QWERTY bo‘lmagan tartiblarda Shift-qoidalar to‘g‘ri ishlashi va
/// kirill/boshqa nolotin tartiblarda fizik ANSI kodlari (`0x07` = X) xato ishga tushmasligi
/// uchun, agar `ch` mavjud bo‘lsa VK undan olinadi (faqat ASCII lotin harflari uchun).
pub fn key_event_vk(keycode: u16, ch: Option<char>) -> u32 {
    if let Some(c) = ch {
        if c.is_ascii_alphabetic() {
            return vk::A + (c.to_ascii_uppercase() as u32 - b'A' as u32);
        }
        return 0;
    }
    cg_keycode_to_vk(keycode)
}

/// `Ctrl+Option+Y` (quvvat) yoki `Ctrl+Option+L` (eski yozuv) yorlig‘ini aniqlaydi.
///
/// Fizik ANSI kodlari (`0x10`/`0x25`) bilan birga Dvorak/Colemak kabi boshqa tartiblar
/// uchun Unicode harfini (`y`/`Y`, `l`/`L`) ham qabul qiladi.
/// Qaytariladigan indeks: `Some(0)` — yoqish/o‘chirish, `Some(1)` — eski yozuv.
pub fn shortcut_toggle_index(keycode: u16, ch: Option<char>) -> Option<i32> {
    if let Some(c) = ch {
        if c.eq_ignore_ascii_case(&'y') {
            return Some(0);
        }
        if c.eq_ignore_ascii_case(&'l') {
            return Some(1);
        }
    }
    match keycode {
        0x10 => Some(0),
        0x25 => Some(1),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_toggle_navigation_and_fallback_keys() {
        assert_eq!(cg_keycode_to_vk(0x10), vk::Y);
        assert_eq!(cg_keycode_to_vk(KVK_DELETE), vk::BACK);
        assert_eq!(cg_keycode_to_vk(0x7B), vk::LEFT);
        assert_eq!(cg_keycode_to_vk(0x7C), vk::RIGHT);
        assert_eq!(cg_keycode_to_vk(0x75), vk::DELETE);
        // Shift+X / Shift+V zaxira tugmalari uchun
        assert_eq!(cg_keycode_to_vk(0x07), 0x58); // X
        assert_eq!(cg_keycode_to_vk(0x09), 0x56); // V
    }

    #[test]
    fn shortcut_toggle_accepts_ansi_and_non_ansi_layouts() {
        // Fizik ANSI kodlari (masalan, Ctrl+Option Unicode harf qaytarmaganda)
        assert_eq!(shortcut_toggle_index(0x10, None), Some(0));
        assert_eq!(shortcut_toggle_index(0x25, None), Some(1));
        // Dvorak/Colemak tartibida boshqa fizik kodda kelgan Unicode 'y'/'l'
        assert_eq!(shortcut_toggle_index(0x11, Some('y')), Some(0));
        assert_eq!(shortcut_toggle_index(0x11, Some('Y')), Some(0));
        assert_eq!(shortcut_toggle_index(0x20, Some('l')), Some(1));
        assert_eq!(shortcut_toggle_index(0x20, Some('L')), Some(1));
        // Boshqa tugmalar rad etiladi
        assert_eq!(shortcut_toggle_index(0x00, Some('a')), None);
        assert_eq!(shortcut_toggle_index(0x00, None), None);
    }

    #[test]
    fn key_event_vk_prefers_ascii_char_and_blocks_non_latin_misfires() {
        // QWERTY va Dvorak/Colemak: ASCII harf fizik tugma kodidan ustun turadi.
        assert_eq!(key_event_vk(0x07, Some('X')), 0x58); // QWERTY Shift+X
        assert_eq!(key_event_vk(0x0B, Some('X')), 0x58); // Dvorak fizik B -> X
        assert_eq!(key_event_vk(0x0B, Some('x')), 0x58);
        assert_eq!(key_event_vk(0x00, Some('v')), 0x56);

        // Kirill / nolotin tartiblar: fizik X (0x07) bosilganda 'Ч' kelsa VK 0 bo‘lishi shart.
        assert_eq!(key_event_vk(0x07, Some('Ч')), 0);
        assert_eq!(key_event_vk(0x09, Some('М')), 0);
        assert_eq!(key_event_vk(0x07, Some('ö')), 0);
        assert_eq!(key_event_vk(0x07, Some(',')), 0);

        // Maxsus tugmalarda (`ch == None`) fizik kod ishlatiladi.
        assert_eq!(key_event_vk(KVK_DELETE, None), vk::BACK);
        assert_eq!(key_event_vk(0x75, None), vk::DELETE);
        assert_eq!(key_event_vk(0x7B, None), vk::LEFT);
        assert_eq!(key_event_vk(0x7E, None), vk::UP);
    }
}
