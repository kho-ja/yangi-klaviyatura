//! T7 (#8): Windows notification-area (tray) ikonka va o'zbekcha menyu.

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::Shell::{Shell_NotifyIconW, NOTIFYICONDATAW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, LoadIconW, SetForegroundWindow,
    TrackPopupMenu, HICON, HMENU, IDI_APPLICATION, IDI_WARNING, MF_CHECKED, MF_SEPARATOR,
    MF_STRING, TPM_BOTTOMALIGN, TPM_LEFTALIGN, WM_APP,
};

pub const CALLBACK: u32 = WM_APP + 41;
pub const CMD_TOGGLE_MODEL: usize = 1001;
pub const CMD_EXIT: usize = 1002;
const ICON_ID: u32 = 1;

pub fn add(hwnd: HWND, enabled: bool) {
    let data = data(hwnd, enabled);
    // SAFETY: `data` to'liq to'ldirilgan `NOTIFYICONDATAW` structi.
    unsafe { let _ = Shell_NotifyIconW(NIM_ADD, &data); }
}

pub fn update(hwnd: HWND, enabled: bool) {
    let data = data(hwnd, enabled);
    // SAFETY: `data` to'liq to'ldirilgan `NOTIFYICONDATAW` structi.
    unsafe { let _ = Shell_NotifyIconW(NIM_MODIFY, &data); }
}

pub fn remove(hwnd: HWND) {
    let data = NOTIFYICONDATAW { cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32, hWnd: hwnd, uID: ICON_ID, ..Default::default() };
    // SAFETY: `data` to'liq to'ldirilgan `NOTIFYICONDATAW` structi.
    unsafe { let _ = Shell_NotifyIconW(NIM_DELETE, &data); }
}

pub fn show_menu(hwnd: HWND, model_enabled: bool) {
    // SAFETY: Win32 popup menyu yaratiladi, ko'rsatiladi va `DestroyMenu` bilan ozod qilinadi.
    unsafe {
        let menu: HMENU = match CreatePopupMenu() { Ok(menu) => menu, Err(_) => return };
        let model_text = wide(if model_enabled { "Model qatlami: yoqilgan" } else { "Model qatlami: o'chirilgan" });
        let exit_text = wide("Chiqish");
        let flags = MF_STRING | if model_enabled { MF_CHECKED } else { Default::default() };
        let _ = AppendMenuW(menu, flags, CMD_TOGGLE_MODEL, PCWSTR(model_text.as_ptr()));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(menu, MF_STRING, CMD_EXIT, PCWSTR(exit_text.as_ptr()));
        let mut point = POINT::default();
        let _ = GetCursorPos(&mut point);
        let _ = SetForegroundWindow(hwnd);
        let _ = TrackPopupMenu(menu, TPM_LEFTALIGN | TPM_BOTTOMALIGN, point.x, point.y, None, hwnd, None);
        let _ = DestroyMenu(menu);
    }
}

fn data(hwnd: HWND, enabled: bool) -> NOTIFYICONDATAW {
    // SAFETY: standart tizim ikonkasi (`IDI_APPLICATION`/`IDI_WARNING`) yuklanadi.
    let icon: HICON = unsafe { LoadIconW(None, if enabled { IDI_APPLICATION } else { IDI_WARNING }).unwrap_or_default() };
    let tip = wide(if enabled { "Yangi o'zbek klaviaturasi: yoqilgan" } else { "Yangi o'zbek klaviaturasi: o'chirilgan" });
    let mut data = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: ICON_ID,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: CALLBACK,
        hIcon: icon,
        ..Default::default()
    };
    for (to, from) in data.szTip.iter_mut().zip(tip) { *to = from; }
    data
}

fn wide(value: &str) -> Vec<u16> { value.encode_utf16().chain(Some(0)).collect() }
