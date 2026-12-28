//! VK-koddan Unicode belgiga — joriy klaviatura layoutida (`ToUnicodeEx`).
//!
//! Layout'dan qat'i nazar ishlaydi (o'zbek, lotin, kirill — hammasi):
//! apostrof qaysi tugmada bo'lishidan qat'i nazar, bosilgan belgini olamiz.
//! Dead key yoki boshqa murakkab holatda (n != 1) — None qaytaramiz,
//! hook esa asl tugmani o'tkazib yuboradi.

use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyState, GetKeyboardLayout, ToUnicodeEx, VK_CAPITAL, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

pub fn char_for(vk: u32, scan: u32) -> Option<char> {
    // SAFETY: Win32 klaviatura holati va `ToUnicodeEx` lokal stack buferlari bilan chaqiriladi.
    unsafe {
        // Joriy layout — oldindagi o'ning tili bo'yicha.
        let foreground = GetForegroundWindow();
        let thread_id = GetWindowThreadProcessId(foreground, None);
        let hkl = GetKeyboardLayout(thread_id);

        let shift = high(GetAsyncKeyState(VK_SHIFT.0 as i32));
        let caps = GetKeyState(VK_CAPITAL.0 as i32) & 1 != 0;

        // ToUnicodeEx uchun holat xaritasi — faqat shift/caps yetarli:
        // konvertatsiya bizga faqat oddiy harflar va apostrof kerak.
        let mut state = [0u8; 256];
        if shift {
            state[VK_SHIFT.0 as usize] = 0x80;
        }
        if caps {
            state[VK_CAPITAL.0 as usize] = 0x01;
        }

        let mut buf = [0u16; 8];
        // Ilovadagi dead key holatini o‘zgartirmaymiz.
        let n = ToUnicodeEx(vk, scan, &state, &mut buf, 4, Some(hkl));
        if n != 1 {
            return None;
        }
        char::from_u32(buf[0] as u32)
    }
}

fn high(state: i16) -> bool {
    state < 0
}
