//! `WH_KEYBOARD_LL` hook: Win32 hodisasi → [`action::decide`] → buyruqlarni
//! bajarish.
//!
//! **Bu modul qaror qabul qilmaydi** — barcha qaror mantiqi
//! [`action`] modulada (u Windows'siz test qilinadi). Bu yerda faqat:
//! - Win32 hodisasini platformaga bog'liq bo'lmagan ko'rinishga aylantirish
//! - qaytgan harakatni bajarish (belgini yutish yoki o'tkazish)

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_CONTROL, VK_MENU, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW,
    PostQuitMessage, RegisterClassW, RegisterWindowMessageW, SetWindowsHookExW, TranslateMessage,
    UnhookWindowsHookEx, KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG, WH_KEYBOARD_LL, WM_COMMAND,
    WM_KEYDOWN, WM_LBUTTONUP, WM_RBUTTONUP, WM_SYSKEYDOWN, WNDCLASSW, WS_OVERLAPPED,
};

use crate::action::{self, DaemonState, KeyEvent};
use crate::{inject, layout, popup, tray};
pub fn reset_input() {
    STATE.with(|s| {
        if let Some(state) = s.borrow_mut().as_mut() {
            state.engine.reset_word();
        }
    });
}

/// Taklif oynasidan tashqarida sichqoncha bosilganda taklif va so'z holatini
/// 100 ms taymerni kutmasdan darhol tozalash uchun ichki xabar.
const POINTER_CLICK: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 45;

// Hook holati — o'rnatilgan thread'ga tegishli (hook xuddi shu
// thread'da ishlaydi).
thread_local! {
    static STATE: std::cell::RefCell<Option<DaemonState>> = const { std::cell::RefCell::new(None) };
    static TASKBAR: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    static TRAY_WINDOW: std::cell::Cell<Option<HWND>> = const { std::cell::Cell::new(None) };
    #[cfg(feature = "desktop")]
    static AUTO_CAPITALIZE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    #[cfg(feature = "desktop")]
    static FALLBACK_SUMMARY: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// Hook o'rnatadi va xabar siklini ishga tushiradi (bloklovchi).
///
/// Xato bo'lsa — jim qolmaydi, konsolga yozadi va **xotirjamlik bilan**
/// chiqadi: foydalanuvchining sessiyasi buzilmasligi kerak.
pub fn run(state: DaemonState) {
    STATE.with(|s| *s.borrow_mut() = Some(state));
    #[cfg(feature = "desktop")]
    reload_common_settings();
    // SAFETY: Win32 tray oynasi, `WH_KEYBOARD_LL` hook va standart `GetMessageW` sikli.
    unsafe {
        TASKBAR.with(|id| id.set(RegisterWindowMessageW(w!("TaskbarCreated"))));
        let Some(hwnd) = create_tray_window() else {
            eprintln!("Tray oynasi yaratilmadi");
            return;
        };
        TRAY_WINDOW.with(|slot| slot.set(Some(hwnd)));
        let hook = match SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), None, 0) {
            Ok(h) => h,
            Err(e) => {
                eprintln!("[yangi-klaviyatura] hook o'rnatilmadi: {e:?}");
                eprintln!("[yangi-klaviyatura] dastur to'xtatildi.");
                return;
            }
        };
        let enabled = STATE.with(|s| s.borrow().as_ref().is_some_and(|s| s.enabled));
        if !tray::add(hwnd, enabled) {
            let _ = UnhookWindowsHookEx(hook);
            eprintln!("Tray belgisi yaratilmadi");
            return;
        }
        let mouse = SetWindowsHookExW(
            windows::Win32::UI::WindowsAndMessaging::WH_MOUSE_LL,
            Some(pointer_proc),
            None,
            0,
        );
        if let Err(e) = &mouse {
            eprintln!("Sichqonça kuzatuvi: {e}");
        }
        crate::caret::start();
        crate::caret::check_focus();
        let _events = (cfg!(feature = "desktop") || popup::available()).then(crate::caret::listen);
        #[cfg(feature = "desktop")]
        crate::exceptions::sync();
        #[cfg(feature = "desktop")]
        {
            use windows::Win32::UI::Input::KeyboardAndMouse::*;
            if RegisterHotKey(
                Some(hwnd),
                tray::CMD_OLD as i32,
                MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
                0x4c,
            )
            .is_err()
            {
                eprintln!("Ctrl+Alt+L band");
                crate::welcome::CONFLICT.set(true);
            }
            crate::welcome::first_run();
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if let Ok(m) = mouse {
            let _ = UnhookWindowsHookEx(m);
        }
        #[cfg(feature = "desktop")]
        let _ = windows::Win32::UI::Input::KeyboardAndMouse::UnregisterHotKey(
            Some(hwnd),
            tray::CMD_OLD as i32,
        );
        tray::remove(hwnd);
        TRAY_WINDOW.with(|slot| slot.set(None));
        let _ = UnhookWindowsHookEx(hook);
    }
}

unsafe extern "system" fn pointer_proc(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    use windows::Win32::UI::WindowsAndMessaging::*;
    if code >= 0 && matches!(w.0 as u32, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN) {
        let pos = (*(l.0 as *const MSLLHOOKSTRUCT)).pt;
        if !popup::contains_point(pos) {
            crate::caret::pointer_changed();
            if let Some(hwnd) = TRAY_WINDOW.get() {
                let _ = PostMessageW(Some(hwnd), POINTER_CLICK, WPARAM(0), LPARAM(0));
            }
        }
    }
    CallNextHookEx(None, code, w, l)
}
/// `Ctrl+Alt+Y` kombinatsiyasi Shift bosilmagandagina yoqish/o'chirishni ishga tushiradi.
fn is_toggle_hotkey(vk: u32, ctrl: bool, alt: bool, shift: bool) -> bool {
    vk == 0x59 && ctrl && alt && !shift
}
unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code < 0 {
        return CallNextHookEx(None, code, wparam, lparam);
    }
    let kb = &*(lparam.0 as *const KBDLLHOOKSTRUCT);

    let msg = wparam.0 as u32;
    let down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;

    let ctrl = high(GetAsyncKeyState(VK_CONTROL.0 as i32));
    let alt = high(GetAsyncKeyState(VK_MENU.0 as i32));
    let shift = high(GetAsyncKeyState(VK_SHIFT.0 as i32));
    let injected = kb.flags.0 & LLKHF_INJECTED.0 != 0;

    #[cfg(feature = "desktop")]
    if !injected {
        if !crate::exceptions::matches_window() && crate::exceptions::sync_from_hook() {
            changed_window();
        }
        let pending = !crate::exceptions::matches_window();
        if (pending || crate::exceptions::blocked())
            && !(kb.vkCode == 0x59 && (!down || (ctrl && alt && !shift)))
        {
            return CallNextHookEx(None, code, wparam, lparam);
        }
    }
    if injected {
        return CallNextHookEx(None, code, wparam, lparam);
    }
    if down && !is_toggle_hotkey(kb.vkCode, ctrl, alt, shift) && !crate::caret::permitted() {
        reset_input();
        popup::cancel();
        return CallNextHookEx(None, code, wparam, lparam);
    }
    // Belgi faqat bosilganda o'qiladi (qo'yishda belgi yo'q).
    let ch = if down
        && !ctrl
        && !alt
        && STATE.with(|s| s.borrow().as_ref().is_some_and(|s| s.enabled))
    {
        layout::char_for(kb.vkCode, kb.scanCode)
    } else {
        None
    };

    let active = STATE.with(|s| s.borrow().as_ref().is_some_and(|s| s.enabled));
    let modified = ctrl
        || alt
        || high(GetAsyncKeyState(0x5b))
        || high(GetAsyncKeyState(0x5c))
        || (shift && matches!(kb.vkCode, 9 | 13 | 38 | 40));
    if down && active {
        if popup::before(kb.vkCode, modified) {
            return LRESULT(1);
        }
        if !is_toggle_hotkey(kb.vkCode, ctrl, alt, shift) && (popup::old() || modified) {
            if !modified {
                popup::typed(kb.vkCode, ch, "");
            }
            return CallNextHookEx(None, code, wparam, lparam);
        }
    }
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

    if down && !injected && !modified && enabled_after && popup::enabled() {
        let prefix = STATE.with(|s| {
            s.borrow().as_ref().map_or_else(String::new, |state| {
                state.engine.completion_prefix().to_owned()
            })
        });
        popup::typed(kb.vkCode, ch, &prefix);
    }
    if enabled_after != enabled_before {
        popup::cancel();
        println!(
            "[yangi-klaviyatura] {}",
            if enabled_after {
                "yoqildi"
            } else {
                "o'chirildi"
            }
        );
        TRAY_WINDOW.with(|slot| {
            if let Some(hwnd) = slot.get() {
                #[cfg(feature = "desktop")]
                let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                    Some(hwnd),
                    crate::desktop_settings::SAVE,
                    WPARAM(0),
                    LPARAM(0),
                );
                #[cfg(feature = "desktop")]
                {
                    crate::preferences::refresh();
                    crate::welcome::refresh();
                }
                tray::update(hwnd, enabled_after);
                crate::indicator::notify(hwnd, enabled_after);
            }
        });
    }

    match action {
        action::Action::PassThrough | action::Action::Ignore => {
            CallNextHookEx(None, code, wparam, lparam)
        }
        action::Action::Execute(outputs) => {
            let result = inject::send(&outputs);
            let injected_ok = result == inject::Delivery::Complete;
            if crate::indicator::set_failed(!injected_ok) {
                if let Some(hwnd) = TRAY_WINDOW.get() {
                    #[cfg(feature = "desktop")]
                    crate::welcome::refresh();
                    tray::update(hwnd, enabled_after);
                    if !injected_ok {
                        crate::indicator::notify(hwnd, enabled_after);
                    }
                }
            }
            if !injected_ok {
                popup::cancel();
                reset_input();
            }
            if result != inject::Delivery::Rejected {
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
    let wc = WNDCLASSW {
        lpfnWndProc: Some(tray_proc),
        hInstance: instance.into(),
        lpszClassName: class,
        ..Default::default()
    };
    let _ = RegisterClassW(&wc);
    CreateWindowExW(
        Default::default(),
        class,
        PCWSTR::null(),
        WS_OVERLAPPED,
        0,
        0,
        0,
        0,
        None,
        None,
        Some(instance.into()),
        None,
    )
    .ok()
}

unsafe extern "system" fn tray_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    #[cfg(feature = "desktop")]
    if msg == crate::desktop_settings::SAVE {
        crate::desktop_settings::save();
        return LRESULT(0);
    }
    #[cfg(feature = "desktop")]
    if msg == crate::exceptions::FOCUS {
        crate::exceptions::sync();
        return LRESULT(0);
    }
    if msg == POINTER_CLICK {
        popup::cancel();
        reset_input();
        return LRESULT(0);
    }
    if msg == crate::indicator::SHOW {
        crate::indicator::schedule(hwnd, wparam.0 != 0);
        return LRESULT(0);
    }
    if msg == windows::Win32::UI::WindowsAndMessaging::WM_TIMER
        && wparam.0 == crate::indicator::SHOW as usize
    {
        crate::indicator::ready(hwnd);
        return LRESULT(0);
    }
    if msg != 0 && TASKBAR.with(|id| id.get() == msg) {
        let enabled = STATE.with(|s| s.borrow().as_ref().is_some_and(|s| s.enabled));
        tray::add(hwnd, enabled);
        return LRESULT(0);
    }
    if (msg == tray::CALLBACK && lparam.0 as u32 == WM_LBUTTONUP)
        || (msg == WM_COMMAND && wparam.0 & 0xffff == tray::CMD_TOGGLE)
    {
        popup::cancel();
        let enabled = STATE.with(|s| s.borrow_mut().as_mut().is_some_and(DaemonState::toggle));
        #[cfg(feature = "desktop")]
        {
            crate::desktop_settings::save();
            crate::preferences::refresh();
            crate::welcome::refresh();
        }
        tray::update(hwnd, enabled);
        crate::indicator::notify(hwnd, enabled);
        return LRESULT(0);
    }
    if msg == tray::CALLBACK && lparam.0 as u32 == WM_RBUTTONUP {
        let model = STATE.with(|slot| {
            slot.borrow()
                .as_ref()
                .is_some_and(|state| state.engine.model_enabled())
        });
        let enabled = STATE.with(|s| s.borrow().as_ref().is_some_and(|s| s.enabled));
        popup::cancel();
        #[cfg(feature = "desktop")]
        if crate::preferences::show(hwnd) {
            return LRESULT(0);
        }
        tray::show_menu(hwnd, enabled, model);
        return LRESULT(0);
    }
    #[cfg(feature = "desktop")]
    let msg =
        if msg == windows::Win32::UI::WindowsAndMessaging::WM_HOTKEY && wparam.0 == tray::CMD_OLD {
            WM_COMMAND
        } else {
            msg
        };
    if msg == WM_COMMAND {
        match wparam.0 & 0xffff {
            tray::CMD_SUGGEST | tray::CMD_OLD => {
                reset_input();
                popup::toggle(wparam.0 & 0xffff == tray::CMD_OLD);
                #[cfg(feature = "desktop")]
                crate::desktop_settings::save();
                if wparam.0 & 0xffff == tray::CMD_OLD {
                    let enabled = STATE.with(|s| s.borrow().as_ref().is_some_and(|s| s.enabled));
                    tray::update(hwnd, enabled);
                    #[cfg(feature = "desktop")]
                    {
                        crate::preferences::refresh();
                        crate::welcome::refresh();
                    }
                    if enabled {
                        crate::indicator::notify(hwnd, true);
                    }
                }
                return LRESULT(0);
            }
            tray::CMD_TOGGLE_MODEL => {
                let (enabled, model) = STATE.with(|slot| {
                    let mut slot = slot.borrow_mut();
                    let Some(state) = slot.as_mut() else {
                        return (false, false);
                    };
                    let next = !state.engine.model_enabled();
                    state.engine.set_model_enabled(next);
                    (state.enabled, next)
                });
                println!(
                    "[yangi-klaviyatura] model qatlami: {}",
                    if model { "yoqildi" } else { "o'chirildi" }
                );
                #[cfg(feature = "desktop")]
                crate::desktop_settings::save();
                tray::update(hwnd, enabled);
                return LRESULT(0);
            }
            tray::CMD_EXIT => {
                PostQuitMessage(0);
                return LRESULT(0);
            }
            _ => {}
        }
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

#[cfg(feature = "desktop")]
pub fn controls() -> (bool, bool) {
    STATE.with(|s| {
        s.try_borrow()
            .ok()
            .and_then(|s| s.as_ref().map(|s| (s.enabled, s.engine.model_enabled())))
            .unwrap_or_default()
    })
}

/// `settings.txt` dan `auto_capitalize` va Shift-zaxira tugmalar xulosasini keshga yuklaydi
/// (`WM_PAINT` ichida disk o'qilmasligi uchun).
#[cfg(feature = "desktop")]
pub fn reload_common_settings() {
    let loaded = yangi_klaviyatura_daemon_common::settings::Settings::load();
    AUTO_CAPITALIZE.set(loaded.auto_capitalize);
    let summary =
        yangi_klaviyatura_daemon_common::settings::format_fallback_keys(&loaded.fallback_keys);
    FALLBACK_SUMMARY.with(|slot| *slot.borrow_mut() = summary);
}

/// Joriy `auto_capitalize` holatini sozlamalar oynasiga qaytaradi.
#[cfg(feature = "desktop")]
pub fn auto_capitalize() -> bool {
    AUTO_CAPITALIZE.get()
}

/// `auto_capitalize` holatini jonli yadroda va `settings.txt` faylida yangilaydi.
#[cfg(feature = "desktop")]
pub fn set_auto_capitalize(enabled: bool) {
    AUTO_CAPITALIZE.set(enabled);
    STATE.with(|slot| {
        if let Some(state) = slot.borrow_mut().as_mut() {
            state.engine.set_auto_capitalize(enabled);
        }
    });
    if let Err(err) = yangi_klaviyatura_daemon_common::settings::persist_auto_capitalize(
        &yangi_klaviyatura_daemon_common::settings::settings_path(),
        enabled,
    ) {
        eprintln!("[yangi-klaviyatura] auto_capitalize saqlanmadi: {err}");
    }
}

/// Keshlangan Shift-zaxira tugmalar xulosasini qaytaradi.
#[cfg(feature = "desktop")]
pub fn fallback_keys_summary() -> String {
    FALLBACK_SUMMARY.with(|slot| {
        let s = slot.borrow();
        if s.is_empty() {
            "Sozlanmagan (settings.txt)".to_owned()
        } else {
            s.clone()
        }
    })
}

#[cfg(feature = "desktop")]
pub fn welcome_command(command: usize) {
    if let Some(h) = TRAY_WINDOW.get() {
        // SAFETY: tray oynasiga faqat mahalliy buyruq raqami uzatiladi.
        unsafe {
            windows::Win32::UI::WindowsAndMessaging::SendMessageW(
                h,
                WM_COMMAND,
                Some(WPARAM(command)),
                None,
            );
        }
    }
    crate::preferences::refresh();
}
#[cfg(feature = "desktop")]
pub fn refresh_icon() {
    if let Some(h) = TRAY_WINDOW.get() {
        tray::update(h, controls().0);
    }
}
#[cfg(feature = "desktop")]
pub fn changed_window() {
    if let Some(h) = TRAY_WINDOW.get() {
        // SAFETY: fokus hodisasidan faqat raqamli xabar yuboramiz.
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                Some(h),
                crate::exceptions::FOCUS,
                WPARAM(0),
                LPARAM(0),
            );
        }
    }
}
fn high(state: i16) -> bool {
    state < 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_hotkey_rejects_shift() {
        assert!(is_toggle_hotkey(0x59, true, true, false));
        assert!(!is_toggle_hotkey(0x59, true, true, true));
        assert!(!is_toggle_hotkey(0x59, true, false, false));
        assert!(!is_toggle_hotkey(0x59, false, true, false));
        assert!(!is_toggle_hotkey(0x41, true, true, false));
    }

    #[test]
    fn tray_click_and_menu_share_keyboard_state() {
        STATE.with(|s| *s.borrow_mut() = Some(DaemonState::new()));
        // SAFETY: sinov oynasi shu oqimda yaratiladi, haqiqiy hook o'rnatilmaydi.
        unsafe {
            let hwnd = create_tray_window().unwrap();
            let enabled = || STATE.with(|s| s.borrow().as_ref().unwrap().enabled);
            assert!(enabled());
            tray_proc(
                hwnd,
                tray::CALLBACK,
                WPARAM(1),
                LPARAM(WM_LBUTTONUP as isize),
            );
            assert!(!enabled());
            #[cfg(feature = "desktop")]
            {
                let old = popup::old();
                for expected in [!old, old] {
                    tray_proc(
                        hwnd,
                        windows::Win32::UI::WindowsAndMessaging::WM_HOTKEY,
                        WPARAM(tray::CMD_OLD),
                        LPARAM(0),
                    );
                    assert_eq!(popup::old(), expected);
                    assert!(!enabled());
                }
            }
            tray_proc(hwnd, WM_COMMAND, WPARAM(tray::CMD_TOGGLE), LPARAM(0));
            assert!(enabled());
            #[cfg(feature = "desktop")]
            {
                let old = popup::old();
                for expected in [!old, old] {
                    tray_proc(
                        hwnd,
                        windows::Win32::UI::WindowsAndMessaging::WM_HOTKEY,
                        WPARAM(tray::CMD_OLD),
                        LPARAM(0),
                    );
                    assert_eq!(popup::old(), expected);
                    assert!(enabled());
                }
            }
            tray::remove(hwnd);
            windows::Win32::UI::WindowsAndMessaging::DestroyWindow(hwnd).unwrap();
        }
    }
}

#[cfg(all(test, feature = "desktop"))]
#[test]
#[ignore = "Windows ish stoli va release luğati kerak"]
fn welcome_uses_standard_hook() {
    use windows::Win32::UI::WindowsAndMessaging::*;
    STATE.with(|s| *s.borrow_mut() = Some(DaemonState::new()));
    popup::init(
        &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/release/data/lexicon.bin"),
    );
    assert!(popup::available());
    // SAFETY: faqat sinov uchun yaratilgan oynaga tugma xabarlari uzatiladi.
    unsafe {
        crate::welcome::open();
        crate::welcome::page(2);
        let edit = GetFocus();
        assert!(!edit.0.is_null());
        let _events = crate::caret::listen();
        let pump = || {
            let start = std::time::Instant::now();
            while start.elapsed().as_millis() < 350 {
                let mut msg = MSG::default();
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
        };
        use windows::Win32::UI::Input::KeyboardAndMouse::*;
        const MARK: usize = 0x594b5445;
        unsafe extern "system" fn probe(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
            // SAFETY: faqat sinov oynasiga yuborilgan belgili hodisani nusxalaymiz.
            unsafe {
                if code >= 0 && (*(l.0 as *const KBDLLHOOKSTRUCT)).dwExtraInfo == MARK {
                    if !crate::welcome::focused() {
                        return LRESULT(1);
                    }
                    let mut kb = *(l.0 as *const KBDLLHOOKSTRUCT);
                    kb.flags &= !LLKHF_INJECTED;
                    return hook_proc(code, w, LPARAM(&kb as *const _ as isize));
                }
                CallNextHookEx(None, code, w, l)
            }
        }
        let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(probe), None, 0).unwrap();
        let press = |vk: u16| {
            assert!(crate::welcome::focused() && GetFocus() == edit);
            let keys = [KEYBD_EVENT_FLAGS(0), KEYEVENTF_KEYUP].map(|flags| INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VIRTUAL_KEY(vk),
                        dwFlags: flags,
                        dwExtraInfo: MARK,
                        ..Default::default()
                    },
                },
            });
            assert_eq!(SendInput(&keys, size_of::<INPUT>() as i32), 2);
        };
        pump();
        assert!(crate::exceptions::matches_window());
        for ch in "ozbek".chars() {
            press(ch.to_ascii_uppercase() as u16);
            pump();
            assert_eq!(popup::selection_for_test().map(|v| v.0), Some(0), "{ch}");
        }
        // Takliflar taymeri tinch holatga o'tgandan keyin ham tanlov saqlansin.
        pump();
        pump();
        press(40);
        pump();
        assert_eq!(popup::selection_for_test().unwrap().0, 1);
        press(38);
        pump();
        assert_eq!(popup::selection_for_test(), Some((0, "özbek".to_owned())));
        press(9);
        // SendInput xabarlari navbat orqali keladi. Kutish chegaralangan.
        for _ in 0..5 {
            pump();
            if GetWindowTextLengthW(edit) == 6 {
                break;
            }
        }
        let _ = UnhookWindowsHookEx(hook);
        let mut buf = [0u16; 128];
        let n = GetWindowTextW(edit, &mut buf) as usize;
        assert_eq!(String::from_utf16_lossy(&buf[..n]), "özbek ");
    }
}
