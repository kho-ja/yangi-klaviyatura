//! `WH_KEYBOARD_LL` hook: Win32 hodisasi → [`action::decide`] → buyruqlarni
//! bajarish.
//!
//! **Bu modul qaror qabul qilmaydi** — barcha qaror mantiqi
//! [`action`] modulada (u Windows'siz test qilinadi). Bu yerda faqat:
//! - Win32 hodisasini platformaga bog'liq bo'lmagan ko'rinishga aylantirish
//! - qaytgan harakatni bajarish (belgini yutish yoki o'tkazish)

use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_CONTROL, VK_MENU, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG,
    SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_KEYDOWN,
    WM_SYSKEYDOWN,
};
use yangi_klaviyatura_core::Output;

use crate::action::{self, DaemonState, KeyEvent};
use crate::{inject, layout};

static DEBUG: AtomicBool = AtomicBool::new(false);

pub fn set_debug(on: bool) {
    DEBUG.store(on, Ordering::SeqCst);
}

// Hook holati — o'rnatilgan thread'ga tegishli (hook xuddi shu
// thread'da ishlaydi).
thread_local! {
    static STATE: std::cell::RefCell<Option<DaemonState>> = const { std::cell::RefCell::new(None) };
}

/// Hook o'rnatadi va xabar siklini ishga tushiradi (bloklovchi).
///
/// Xato bo'lsa — jim qolmaydi, konsolga yozadi va **xotirjamlik bilan**
/// chiqadi: foydalanuvchining sessiyasi buzilmasligi kerak.
pub fn run(state: DaemonState) {
    STATE.with(|s| *s.borrow_mut() = Some(state));
    unsafe {
        let hook = match SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), None, 0) {
            Ok(h) => h,
            Err(e) => {
                eprintln!("[yangi-klaviyatura] hook o'rnatilmadi: {e:?}");
                eprintln!("[yangi-klaviyatura] dastur to'xtatildi.");
                return;
            }
        };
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

    let msg = wparam.0 as u32;
    let down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;

    // Belgi faqat bosilganda o'qiladi (qo'yishda belgi yo'q).
    let ch = if down {
        layout::char_for(kb.vkCode, kb.scanCode)
    } else {
        None
    };

    let ctrl = high(GetAsyncKeyState(VK_CONTROL.0 as i32));
    let alt = high(GetAsyncKeyState(VK_MENU.0 as i32));
    let shift = high(GetAsyncKeyState(VK_SHIFT.0 as i32));
    let injected = kb.flags.0 & LLKHF_INJECTED.0 != 0;

    let event = if down {
        match ch {
            Some(c) => KeyEvent::char_down(kb.vkCode, c),
            None => KeyEvent::special_down(kb.vkCode),
        }
    } else {
        KeyEvent::up(kb.vkCode)
    }
    .with_modifiers(ctrl, alt, shift)
    .with_injected(injected);
    // Qaror platforma qatlamida emas — `action::decide` da. Bu yerda faqat
    // natijani olamiz.
    let (action, enabled_before, enabled_after) = STATE.with(|slot| {
        let mut slot = slot.borrow_mut();
        let Some(state) = slot.as_mut() else {
            return (action::Action::Ignore, false, false);
        };
        let before = state.enabled;
        let action = action::decide(&event, state);
        (action, before, state.enabled)
    });

    if DEBUG.load(Ordering::SeqCst) {
        println!(
            "[dbg] vk={:#x} down={} ch={:?} -> {:?}",
            event.vk,
            event.down,
            event.ch,
            action
        );
    }

    if enabled_after != enabled_before {
        println!(
            "[yangi-klaviyatura] {}",
            if enabled_after { "yoqildi" } else { "o'chirildi" }
        );
    }

    match action {
        action::Action::PassThrough | action::Action::Ignore => {
            CallNextHookEx(None, code, wparam, lparam)
        }
        action::Action::Execute(outputs) => {
            // Buyruqlarni bajarish: muvaffaqiyatsiz bo'lsa — belgi
            // o'tkazib yuboriladi (yo'qolmasligi kerak).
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
                        if !inject::replace(delete_before, &text) {
                            injected_ok = false;
                        }
                    }
                }
            }
            if injected_ok {
                LRESULT(1)
            } else {
                CallNextHookEx(None, code, wparam, lparam)
            }
        }
    }
}

fn high(state: i16) -> bool {
    state < 0
}
