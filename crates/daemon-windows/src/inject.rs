//! Sun'iy input yuborish: `SendInput` orqali backspace + Unicode belgi.
//!
//! Kirish: `replace(1, "ö")` — oldingi belgini o'chirib, `ö` qo'yadi.
//! `SendInput` UIPI sababli saklasa (masalan, admin oyna), false qaytaramiz —
//! hook asl tugmani o'tkazib yuboradi.

use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE,
    VIRTUAL_KEY, VK_BACK,
};

pub fn replace(delete_before: usize, text: &str) -> bool {
    let mut inputs: Vec<INPUT> = Vec::with_capacity(delete_before * 2 + text.chars().count() * 2);
    for _ in 0..delete_before {
        inputs.push(key(VK_BACK, false));
        inputs.push(key(VK_BACK, true));
    }
    for ch in text.chars() {
        inputs.push(unicode(ch, false));
        inputs.push(unicode(ch, true));
    }
    // SAFETY: `inputs` yaroqli `INPUT` slice va `cbSize` aniq struct o'lchami.
    unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) == inputs.len() as u32 }
}

/// Matn yuborish (backsapce'siz) — chegara belgisi (bo'shliq, nuqta)
/// hook tomonidan yutilganda o'zi yozilishi kerak.
pub fn insert_text(text: &str) -> bool {
    let mut inputs: Vec<INPUT> = Vec::with_capacity(text.chars().count() * 2);
    for ch in text.chars() {
        inputs.push(unicode(ch, false));
        inputs.push(unicode(ch, true));
    }
    if inputs.is_empty() {
        return true;
    }
    // SAFETY: `inputs` yaroqli `INPUT` slice va `cbSize` aniq struct o'lchami.
    unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) == inputs.len() as u32 }
}

fn key(vk: VIRTUAL_KEY, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if up { KEYEVENTF_KEYUP } else { Default::default() },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

/// Unicode belgi yuborish (VK'siz) — layout'dan qat'i nazar to'g'ridan-to'g'ri matn.
fn unicode(ch: char, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(0),
                wScan: ch as u32 as u16, // faqat BMP belgilar (biznikilari hammasi BMP)
                dwFlags: if up {
                    KEYEVENTF_UNICODE | KEYEVENTF_KEYUP
                } else {
                    KEYEVENTF_UNICODE
                },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}
