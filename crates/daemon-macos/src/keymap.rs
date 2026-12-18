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
}
