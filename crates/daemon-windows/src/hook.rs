//! `WH_KEYBOARD_LL` hook: Win32 hodisasi → [`action::decide`] → buyruqlarni
//! bajarish.
//!
//! **Bu modul qaror qabul qilmaydi** — barcha qaror mantiqi
//! [`action`] modulada (u Windows'siz test qilinadi). Bu yerda faqat:
//! - Win32 hodisasini platformaga bog'liq bo'lmagan ko'rinishga aylantirish
//! - qaytgan harakatni bajarish (belgini yutish yoki o'tkazish)

use std::sync::atomic::{AtomicBool, Ordering};

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_CONTROL, VK_MENU, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW,
    KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG, PostQuitMessage, RegisterClassW, SetWindowsHookExW,
    TranslateMessage, UnhookWindowsHookEx, WNDCLASSW, WH_KEYBOARD_LL, WM_COMMAND, WM_KEYDOWN,
    WM_RBUTTONUP, WM_SYSKEYDOWN, WS_OVERLAPPED,
};
use yangi_klaviyatura_core::Output;

use crate::action::{self, DaemonState, KeyEvent};
use crate::{inject, layout, tray};

static DEBUG: AtomicBool = AtomicBool::new(false);

pub fn set_debug(on: bool) {
    DEBUG.store(on, Ordering::SeqCst);
}

// Hook holati — o'rnatilgan thread'ga tegishli (hook xuddi shu
// thread'da ishlaydi).
thread_local! {
    static STATE: std::cell::RefCell<Option<DaemonState>> = const { std::cell::RefCell::new(None) };
    static TRAY_WINDOW: std::cell::Cell<Option<HWND>> = const { std::cell::Cell::new(None) };
}

/// Hook o'rnatadi va xabar siklini ishga tushiradi (bloklovchi).
///
/// Xato bo'lsa — jim qolmaydi, konsolga yozadi va **xotirjamlik bilan**
/// chiqadi: foydalanuvchining sessiyasi buzilmasligi kerak.
pub fn run(state: DaemonState) {
    STATE.with(|s| *s.borrow_mut() = Some(state));
    // SAFETY: Win32 tray oynasi, `WH_KEYBOARD_LL` hook va standart `GetMessageW` sikli.
    unsafe {
        let tray_window = create_tray_window();
        TRAY_WINDOW.with(|slot| slot.set(tray_window));
        if let Some(hwnd) = tray_window {
            let enabled = STATE.with(|s| s.borrow().as_ref().is_some_and(|state| state.enabled));
            tray::add(hwnd, enabled);
        }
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
        if let Some(hwnd) = tray_window { tray::remove(hwnd); }
        TRAY_WINDOW.with(|slot| slot.set(None));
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
        TRAY_WINDOW.with(|slot| {
            if let Some(hwnd) = slot.get() { tray::update(hwnd, enabled_after); }
        });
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

unsafe fn create_tray_window() -> Option<HWND> {
    let instance = GetModuleHandleW(None).ok()?;
    let class = w!("YangiKlaviyaturaTray");
    let wc = WNDCLASSW { lpfnWndProc: Some(tray_proc), hInstance: instance.into(), lpszClassName: class, ..Default::default() };
    let _ = RegisterClassW(&wc);
    CreateWindowExW(Default::default(), class, PCWSTR::null(), WS_OVERLAPPED, 0, 0, 0, 0, None, None, Some(instance.into()), None).ok()
}

unsafe extern "system" fn tray_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == tray::CALLBACK && lparam.0 as u32 == WM_RBUTTONUP {
        let model = STATE.with(|slot| slot.borrow().as_ref().is_some_and(|state| state.engine.model_enabled()));
        tray::show_menu(hwnd, model);
        return LRESULT(0);
    }
    if msg == WM_COMMAND {
        match wparam.0 & 0xffff {
            tray::CMD_TOGGLE_MODEL => {
                let (enabled, model) = STATE.with(|slot| {
                    let mut slot = slot.borrow_mut();
                    let Some(state) = slot.as_mut() else { return (false, false) };
                    let next = !state.engine.model_enabled();
                    state.engine.set_model_enabled(next);
                    (state.enabled, next)
                });
                println!("[yangi-klaviyatura] model qatlami: {}", if model { "yoqildi" } else { "o'chirildi" });
                tray::update(hwnd, enabled);
                return LRESULT(0);
            }
            tray::CMD_EXIT => { PostQuitMessage(0); return LRESULT(0); }
            _ => {}
        }
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

fn high(state: i16) -> bool {
    state < 0
}
