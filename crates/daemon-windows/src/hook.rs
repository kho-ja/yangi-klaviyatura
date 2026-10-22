//! `WH_KEYBOARD_LL` hook: xom tugmalarni tutadi, engine'ga beradi,
//! konvertatsiya buyruqlarini bajaradi.
//!
//! Microsoft talabi: hook o'rnatilgan thread'da message loop bo'lishi shart,
//! shuning uchun `run()` hook thread'ida chaqiriladi.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_BACK, VK_CONTROL, VK_DELETE, VK_DOWN, VK_END, VK_HOME, VK_LEFT, VK_LMENU,
    VK_LSHIFT, VK_MENU, VK_RMENU, VK_RSHIFT, VK_RIGHT, VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG,
    SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP,
    WM_SYSKEYDOWN, WM_SYSKEYUP,
};
use yangi_klaviyatura_core::Output;
use yangi_klaviyatura_engine::Engine;

use crate::{inject, layout};

static ENABLED: AtomicBool = AtomicBool::new(true);
static ALT_HELD: AtomicBool = AtomicBool::new(false);
static SHIFT_HELD: AtomicBool = AtomicBool::new(false);
static DEBUG: AtomicBool = AtomicBool::new(false);

pub fn set_debug(on: bool) {
    DEBUG.store(on, Ordering::SeqCst);
}

/// Barcha belgilar va buyruqlarni konsolga yozadi (muammolarni izlash uchun).
fn trace(what: &str, ch: char, outputs: &[Output]) {
    let parts: Vec<String> = outputs
        .iter()
        .map(|o| match o {
            Output::Insert(s) => format!("Insert({s:?})"),
            Output::Replace {
                delete_before,
                text,
            } => format!("Replace(-{delete_before}, {text:?})"),
        })
        .collect();
    println!("[dbg] {what} '{ch}' U+{:04X} -> {}", ch as u32, parts.join(", "));
}

thread_local! {
    static ENGINE: RefCell<Engine> = RefCell::new(Engine::new());
}

/// Hook o'rnatadi va xabar siklini ishga tushiradi (bloklovchi).
pub fn run(engine: Engine) {
    ENGINE.with(|e| *e.borrow_mut() = engine);
    unsafe {
        let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), None, 0)
            .expect("WH_KEYBOARD_LL o'rnatilmadi");
        println!("[yangi-klaviyatura] hook o'rnatildi, holat: yoqilgan");
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let _ = UnhookWindowsHookEx(hook);
    }
}

unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code < 0 {
        return CallNextHookEx(None, code, wparam, lparam);
    }
    let kb = &*(lparam.0 as *const KBDLLHOOKSTRUCT);

    // Bizning o'z injected eventlarimiz — chetlab o'tamiz (recursiya chegarasi).
    if kb.flags.0 & LLKHF_INJECTED.0 != 0 {
        return CallNextHookEx(None, code, wparam, lparam);
    }

    let msg = wparam.0 as u32;
    let is_down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
    let is_up = msg == WM_KEYUP || msg == WM_SYSKEYUP;
    let vk = kb.vkCode;

    // --- Maxsus tugmalar: belgi matn emas, holatni boshqaradi ---
    if is_down {
        let vk_back = u32::from(VK_BACK.0);
        let vk_delete = u32::from(VK_DELETE.0);
        let vk_nav = [
            u32::from(VK_LEFT.0),
            u32::from(VK_RIGHT.0),
            u32::from(VK_HOME.0),
            u32::from(VK_END.0),
            u32::from(VK_UP.0),
            u32::from(VK_DOWN.0),
        ];

        if vk == vk_back {
            // Avtomatik to'g'rilgan so'zni qaytarish (undo):
            // foydalanuvchi "backspace" bosib, xatosini sezdi.
            let undo = ENGINE.with(|cell| cell.borrow_mut().try_undo());
            if let Some(Output::Replace {
                delete_before,
                text,
            }) = undo
            {
                if inject::replace(delete_before, &text) {
                    if DEBUG.load(Ordering::SeqCst) {
                        println!("[dbg] undo: -{delete_before} {text:?}");
                    }
                    return LRESULT(1);
                }
            }
            // Aks holda — oddiy backspace: so'z holatidan oxirgi belgi
            // olib tashlanadi (aks holda kelgusi konvertatsiya noto'g'ri
            // miqdorda o'chiradi).
            ENGINE.with(|cell| cell.borrow_mut().backspace());
            return CallNextHookEx(None, code, wparam, lparam);
        }

        if vk == vk_delete || vk_nav.contains(&vk) {
            // Kursor ko'chirildi — joriy so'zni to'xtatamiz (biz kursor
            // holatini boshqaramiz, shuning uchun to'g'ri belgini
            // aniqlay olmaymiz).
            ENGINE.with(|cell| cell.borrow_mut().reset_word());
            return CallNextHookEx(None, code, wparam, lparam);
        }
    }

    // --- Alt+Shift toggle: faqat ikkalasi bosilganda bir marta almashadi ---
    let is_alt = vk == u32::from(VK_LMENU.0) || vk == u32::from(VK_RMENU.0);
    let is_shift = vk == u32::from(VK_LSHIFT.0) || vk == u32::from(VK_RSHIFT.0);
    if is_alt || is_shift {
        if is_down {
            let (mine, other) = if is_alt {
                (&ALT_HELD, &SHIFT_HELD)
            } else {
                (&SHIFT_HELD, &ALT_HELD)
            };
            if !mine.swap(true, Ordering::SeqCst) && other.load(Ordering::SeqCst) {
                let on = !ENABLED.fetch_xor(true, Ordering::SeqCst);
                println!(
                    "[yangi-klaviyatura] {}",
                    if on { "o'chirildi" } else { "yoqildi" }
                );
            }
        } else if is_up {
            if is_alt {
                ALT_HELD.store(false, Ordering::SeqCst);
            } else {
                SHIFT_HELD.store(false, Ordering::SeqCst);
            }
        }
    }

    if !ENABLED.load(Ordering::SeqCst) || !is_down {
        return CallNextHookEx(None, code, wparam, lparam);
    }

    // Ctrl/Alt bilan kombinatsiya (shortcut) — konvertatsiya qilmaymiz.
    if high(GetAsyncKeyState(VK_CONTROL.0 as i32)) || high(GetAsyncKeyState(VK_MENU.0 as i32)) {
        return CallNextHookEx(None, code, wparam, lparam);
    }

    let Some(ch) = layout::char_for(vk, kb.scanCode) else {
        return CallNextHookEx(None, code, wparam, lparam);
    };

    // Engine buyruqlarini bajarish.
    //
    // - `Insert` — bu belgi o'z-o'zidan chiqishi kerak (odatda shunchaki
    //   asl tugmani o'tkazib yuboramiz).
    // - `Replace` — oldingi belgilarni o'chirib, yangisini yozish.
    //
    // MUHIM: agar `Replace` bo'lsa, asl tugmani YUTAMIZ (aks holda
    // backspace'lar ham chegara belgisini o'chirib tashlaydi) va hamma
    // belgilarni o'zimiz yuboramiz — jumladan joriy belgini ham
    // (u `Insert` orqali keladi).
    let outputs = ENGINE.with(|cell| cell.borrow_mut().push(ch));
    if DEBUG.load(Ordering::SeqCst) {
        trace("belgi", ch, &outputs);
    }
    let has_replace = outputs
        .iter()
        .any(|o| matches!(o, Output::Replace { .. }));
    if !has_replace {
        // Oddiy belgi — OS o'zi yozadi.
        return CallNextHookEx(None, code, wparam, lparam);
    }

    let mut injected_ok = true;
    for output in outputs {
        match output {
            Output::Insert(s) => {
                if !inject::insert_text(&s) {
                    injected_ok = false;
                }
            }
            Output::Replace {
                delete_before,
                text,
            } => {
                // Muvaffaqiyatli bo'lsa — asl tugma yutiladi
                // (ya'ni `o'` → backspace + `ö` ko'rinishida chiqadi).
                // Saklasa (masalan, elevated oyna) — asl tugma o'tib ketadi.
                if !inject::replace(delete_before, &text) {
                    injected_ok = false;
                }
            }
        }
    }

    if injected_ok {
        LRESULT(1)
    } else {
        // Yuborib bo'lmadi (UIPI/admin oyna) — asl tugmani o'tkazib yuboramiz,
        // aks holda belgi butunlay yo'qoladi.
        CallNextHookEx(None, code, wparam, lparam)
    }
}

fn high(state: i16) -> bool {
    state < 0
}
