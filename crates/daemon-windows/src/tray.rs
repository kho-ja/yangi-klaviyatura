//! T7 (#8): Windows notification-area (tray) ikonka va o'zbekcha menyu.

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, LoadIconW, SetForegroundWindow,
    TrackPopupMenu, HICON, HMENU, IDI_APPLICATION, IDI_WARNING, MF_CHECKED, MF_SEPARATOR,
    MF_STRING, TPM_BOTTOMALIGN, TPM_LEFTALIGN, WM_APP,
};

pub const CALLBACK: u32 = WM_APP + 41;
pub const CMD_SUGGEST: usize = 1004;
pub const CMD_OLD: usize = 1005;
pub const CMD_TOGGLE_MODEL: usize = 1001;
pub const CMD_TOGGLE: usize = 1003;
pub const CMD_EXIT: usize = 1002;
const ICON_ID: u32 = 1;

pub fn add(hwnd: HWND, enabled: bool) -> bool {
    let data = data(hwnd, enabled);
    // SAFETY: `data` to'liq to'ldirilgan `NOTIFYICONDATAW` structi.
    unsafe { Shell_NotifyIconW(NIM_ADD, &data).as_bool() }
}

pub fn update(hwnd: HWND, enabled: bool) {
    #[cfg(feature = "desktop")]
    crate::preferences::refresh();
    let data = data(hwnd, enabled);
    // SAFETY: `data` to'liq to'ldirilgan `NOTIFYICONDATAW` structi.
    unsafe {
        if !Shell_NotifyIconW(NIM_MODIFY, &data).as_bool() {
            add(hwnd, enabled);
        }
    }
}

pub fn remove(hwnd: HWND) {
    let data = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: ICON_ID,
        ..Default::default()
    };
    // SAFETY: `data` to'liq to'ldirilgan `NOTIFYICONDATAW` structi.
    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &data);
    }
}

pub fn show_menu(hwnd: HWND, enabled: bool, model_enabled: bool) {
    // SAFETY: Win32 popup menyu yaratiladi, ko'rsatiladi va `DestroyMenu` bilan ozod qilinadi.
    unsafe {
        let menu: HMENU = match CreatePopupMenu() {
            Ok(menu) => menu,
            Err(_) => return,
        };
        let toggle = wide(if enabled {
            "Klaviaturani öçiriş\tCtrl+Alt+Y"
        } else {
            "Klaviaturani yoqiş\tCtrl+Alt+Y"
        });
        let _ = AppendMenuW(menu, MF_STRING, CMD_TOGGLE, PCWSTR(toggle.as_ptr()));
        if crate::popup::available() {
            for (id, label, checked) in [
                (CMD_SUGGEST, "Söz takliflari", crate::popup::enabled()),
                (CMD_OLD, "Eski yozuv", crate::popup::old()),
            ] {
                let text = wide(label);
                let flags = if checked {
                    MF_STRING | MF_CHECKED
                } else {
                    MF_STRING
                };
                let _ = AppendMenuW(menu, flags, id, PCWSTR(text.as_ptr()));
            }
        }
        let model_text = wide(if model_enabled {
            "Sözlarni tekşiriş yoqilgan"
        } else {
            "Sözlarni tekşiriş öçirilgan"
        });
        let exit_text = wide("Çiqiş");
        let flags = MF_STRING
            | if model_enabled {
                MF_CHECKED
            } else {
                Default::default()
            };
        let _ = AppendMenuW(menu, flags, CMD_TOGGLE_MODEL, PCWSTR(model_text.as_ptr()));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(menu, MF_STRING, CMD_EXIT, PCWSTR(exit_text.as_ptr()));
        let mut point = POINT::default();
        let _ = GetCursorPos(&mut point);
        let _ = SetForegroundWindow(hwnd);
        let _ = TrackPopupMenu(
            menu,
            TPM_LEFTALIGN | TPM_BOTTOMALIGN,
            point.x,
            point.y,
            None,
            hwnd,
            None,
        );
        let _ = DestroyMenu(menu);
    }
}

pub fn status(enabled: bool) -> (usize, &'static str) {
    #[cfg(feature = "desktop")]
    if enabled && crate::exceptions::unknown() {
        return (105, "Ilova aniqlanmadi");
    }
    #[cfg(feature = "desktop")]
    if enabled && !crate::model_available() && !crate::exceptions::blocked() {
        return (105, "Model yuklanmadi");
    }
    #[cfg(feature = "desktop")]
    if enabled && crate::exceptions::blocked() {
        return (104, "Bu ilovada öçirilgan");
    }
    if !enabled {
        (102, "Öçirilgan")
    } else if crate::indicator::failed() {
        (106, "Matnni kiritişda xato")
    } else if cfg!(feature = "desktop") && !crate::popup::available() {
        (105, "Söz takliflari işlamayapti")
    } else if crate::popup::old() {
        (103, "Faol · eski yozuv")
    } else {
        (101, "Faol · yangi alifbo")
    }
}
pub fn icon(id: usize) -> HICON {
    // SAFETY: raqamlar Windows resurs jadvalidagi umumiy ikonkalardir.
    unsafe {
        LoadIconW(
            windows::Win32::System::LibraryLoader::GetModuleHandleW(None)
                .ok()
                .map(Into::into),
            PCWSTR(id as *const u16),
        )
        .unwrap_or_default()
    }
}
fn data(hwnd: HWND, enabled: bool) -> NOTIFYICONDATAW {
    // SAFETY: resurs identifikatori MAKEINTRESOURCE shaklida, ikonka tizim bilan umumiy.
    let icon: HICON = unsafe {
        windows::Win32::System::LibraryLoader::GetModuleHandleW(None)
            .and_then(|module| {
                LoadIconW(Some(module.into()), PCWSTR(status(enabled).0 as *const u16))
            })
            .or_else(|_| {
                LoadIconW(
                    None,
                    if enabled {
                        IDI_APPLICATION
                    } else {
                        IDI_WARNING
                    },
                )
            })
            .unwrap_or_default()
    };
    let tip = wide(&format!(
        "Yangi Klaviyatura · {} · Ctrl+Alt+Y",
        status(enabled).1
    ));
    let mut data = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: ICON_ID,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: CALLBACK,
        hIcon: icon,
        ..Default::default()
    };
    for (to, from) in data.szTip.iter_mut().zip(tip) {
        *to = from;
    }
    data
}

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(Some(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_labels_follow_glossary() {
        // GLOSSARY.md bo'yicha "eski alifbo" atamasi taqiqlangan ("eski yozuv" ishlatiladi).
        for enabled in [false, true] {
            let (_, label) = status(enabled);
            assert!(
                !label.to_lowercase().contains("eski alifbo"),
                "taqiqlangan atama: {label}"
            );
        }
    }
}
