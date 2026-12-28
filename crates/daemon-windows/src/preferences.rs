//! Tray menyusi va sozlamalar oynasi. Buyruqlarni asosiy oyna bajaradi.
use crate::{exceptions, hook, panel, popup, tray::*};
use std::cell::Cell;
use windows::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{HiDpi::*, WindowsAndMessaging::*},
    },
};
thread_local! {
 static OWNER:Cell<HWND>=Cell::default();
 static MENU:Cell<HWND>=Cell::default();
 static SETTINGS:Cell<HWND>=Cell::default();
 static PAGE:Cell<i32>=const{Cell::new(2)};
 static HOVER:Cell<(HWND,i32)>=Cell::new((HWND::default(),-1));
}
const OPEN: usize = 1;
const CMD_AUTO_CAP: usize = 4;
type Row = (&'static str, &'static str, bool, usize);
fn rows(page: i32, on: bool, model: bool) -> Vec<Row> {
    let power = ("Klaviatura", "Barça ilovalarda yoqiş", on, CMD_TOGGLE);
    let suggest = (
        "Söz takliflari",
        if popup::available() {
            "Mahalliy luğatdan takliflar"
        } else {
            "Luğat yuklanmadi"
        },
        popup::enabled(),
        if popup::available() { CMD_SUGGEST } else { 0 },
    );
    let alphabet = (
        "Eski yozuv",
        if crate::welcome::CONFLICT.get() {
            "Ctrl + Alt + L band"
        } else {
            "Ctrl + Alt + L  ·  Alifboni almaştiriş"
        },
        popup::old(),
        CMD_OLD,
    );
    let smart = (
        "Aqlli model",
        if crate::model_available() {
            "Tutuq belgilarini tiklaş"
        } else {
            "Model yuklanmadi"
        },
        model && crate::model_available(),
        if crate::model_available() {
            CMD_TOGGLE_MODEL
        } else {
            0
        },
    );
    let auto_cap = (
        "Gap boşida katta harf",
        "Nuqtadan keyin birinçi harfni katta qiliş",
        hook::auto_capitalize(),
        CMD_AUTO_CAP,
    );
    let fallback = ("Zaxira tugmalar", "settings.txt", false, 0);
    match page {
        1 => vec![
            power,
            suggest,
            ("Sozlamalar", "", false, OPEN),
            ("Çiqiş", "", false, CMD_EXIT),
        ],
        2 => vec![
            power,
            alphabet,
            (
                "Windows bilan işga tuşiriş",
                "Hisobga kirganingizda avtomatik yoqiladi",
                crate::desktop_settings::startup(),
                3,
            ),
            (
                "Ekran indikatori",
                "Holatni 800 ms körsatiş",
                crate::indicator::enabled(),
                2,
            ),
        ],
        3 => vec![suggest, smart, auto_cap, fallback],
        4 => {
            let mut rows = Vec::new();
            for (i, name) in exceptions::page().iter().enumerate() {
                let active = exceptions::allowed(name);
                rows.push((
                    "",
                    if active { "Yoqilgan" } else { "Öçirilgan" },
                    active,
                    5 + i,
                ));
            }
            if rows.is_empty() {
                rows.push((
                    "Oçiq ilova topilmadi",
                    "Ilovani oçib, röyxatni yangilang.",
                    false,
                    0,
                ));
            }
            rows
        }
        5 => vec![
            (
                "Mahalliy luğat",
                "Söz takliflari şu kompyuterda tayyorlanadi.",
                false,
                0,
            ),
            (
                "Saqlanadigan sozlamalar",
                "Tanlovlaringiz şu kompyuterda saqlanadi.",
                false,
                0,
            ),
        ],
        _ => vec![
            (
                "Yangi Klaviyatura",
                concat!("Windows uçun · ", env!("CARGO_PKG_VERSION"), " Preview"),
                false,
                0,
            ),
            (
                "Taklifni tanlaş",
                "↑ va ↓ bilan tanlang, Tab bilan kiriting.",
                false,
                0,
            ),
            (
                "Taniştiruvni qayta oçiş  ›",
                "Yozib köring va tugmalar bilan tanişing",
                false,
                8,
            ),
        ],
    }
}
pub fn refresh() {
    for h in [MENU.get(), SETTINGS.get()] {
        if !h.0.is_null() {
            // SAFETY: faqat şu oqim yaratgan oynalarni yangilaymiz.
            unsafe {
                let _ = InvalidateRect(Some(h), None, false);
            }
        }
    }
}
pub fn show(owner: HWND) -> bool {
    exceptions::sync();
    OWNER.set(owner);
    open(true)
}
fn open(menu: bool) -> bool {
    // SAFETY: oyna va uning xabarlar sikli bitta oqimga tegişli.
    unsafe {
        if !menu {
            hook::reload_common_settings();
            if PAGE.get() == 4 {
                exceptions::scan();
            }
        }
        let slot = if menu { &MENU } else { &SETTINGS };
        let mut p = POINT::default();
        if GetCursorPos(&mut p).is_err() {
            return false;
        }
        let mut m = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST), &mut m).as_bool() {
            return false;
        }
        let r = m.rcWork;
        let style = if menu {
            WS_POPUP
        } else {
            WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX
        };
        let ex = if menu {
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST
        } else {
            WS_EX_APPWINDOW
        };
        let mut h = slot.get();
        if h.0.is_null() {
            let class = w!("YangiKlaviyaturaPreferences");
            let instance = GetModuleHandleW(None).unwrap_or_default().into();
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(proc),
                hInstance: instance,
                lpszClassName: class,
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                ..Default::default()
            });
            let Ok(new) = CreateWindowExW(
                ex,
                class,
                w!("Yangi Klaviyatura  ·  Sozlamalar"),
                style,
                r.left + 10,
                r.top + 10,
                100,
                100,
                None,
                None,
                Some(instance),
                None,
            ) else {
                return false;
            };
            h = new;
            slot.set(h);
        } else if !menu {
            let _ = ShowWindow(h, SW_RESTORE);
            let _ = SetForegroundWindow(h);
            return true;
        }
        if menu {
            // Avval oynani kursor monitoriga köçiramiz, keyin masshtabni olamiz.
            let _ = SetWindowPos(
                h,
                None,
                r.left + 10,
                r.top + 10,
                100,
                100,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
        let dpi = GetDpiForWindow(h).max(96);
        let (w, hgt) = if menu { (306, 266) } else { (652, 398) };
        let mut b = RECT {
            right: w * dpi as i32 / 96,
            bottom: hgt * dpi as i32 / 96,
            ..Default::default()
        };
        let _ = AdjustWindowRectExForDpi(&mut b, style, false, ex, dpi);
        let (w, ht) = (b.right - b.left, b.bottom - b.top);
        let (x, y) = if menu {
            (p.x - w / 2, p.y - ht - 6)
        } else {
            ((r.left + r.right - w) / 2, (r.top + r.bottom - ht) / 2)
        };
        if menu {
            let radius = 24 * dpi as i32 / 96;
            let region = CreateRoundRectRgn(0, 0, w + 1, ht + 1, radius, radius);
            if !region.0.is_null() && SetWindowRgn(h, Some(region), false) == 0 {
                let _ = DeleteObject(region.into());
            }
        }
        HOVER.set((h, -1));
        let _ = SetWindowPos(
            h,
            None,
            x.min(r.right - w).max(r.left),
            y.min(r.bottom - ht).max(r.top),
            w,
            ht,
            SWP_NOZORDER | SWP_SHOWWINDOW,
        );
        let _ = SetForegroundWindow(h);
        refresh();
        true
    }
}
fn hit(page: i32, x: i32, y: i32) -> i32 {
    if page == 4 && (326..374).contains(&y) && (208..630).contains(&x) {
        return if x < 418 {
            7
        } else if x < 521 {
            8
        } else {
            9
        };
    }
    if page != 1 && (12..174).contains(&x) && (83..313).contains(&y) && (y - 83) % 46 < 40 {
        return 10 + (y - 83) / 46;
    }
    let (left, right, step, n) = match page {
        1 => (8, 298, 45, 4),
        // `Umumiy` (4 ta interaktiv qator) va `Yoziş` (4 ta qator, lekin 4-qator
        // "Zaxira tugmalar" faqat ma'lumot — bosilmaydi) Slint da 60px kompakt qadamda chiziladi.
        2 => (194, 644, 60, 4),
        3 => (194, 644, 60, 3),
        4 | 6 => (194, 644, 72, 3),
        _ => return -1,
    };
    if (left..right).contains(&x) && (76..76 + n * step).contains(&y) {
        (y - 76) / step
    } else {
        -1
    }
}
unsafe extern "system" fn proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // SAFETY: Win32 xabar parametrlarini faqat tegishli xabar davomida öqiymiz.
    unsafe {
        let menu = h == MENU.get();
        let page = if menu { 1 } else { PAGE.get() };
        let dpi = GetDpiForWindow(h).max(96) as i32;
        match msg {
            WM_ACTIVATE if menu && w.0 & 65535 == 0 => {
                let _ = ShowWindow(h, SW_HIDE);
            }
            WM_CLOSE | WM_KEYDOWN if msg == WM_CLOSE || w.0 == 27 => {
                let _ = ShowWindow(h, SW_HIDE);
            }
            WM_DPICHANGED => {
                let r = *(l.0 as *const RECT);
                let _ = SetWindowPos(
                    h,
                    None,
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                refresh();
            }
            WM_MOUSEWHEEL if page == 4 => {
                exceptions::next(if (w.0 >> 16) as i16 > 0 { -1 } else { 1 });
            }
            WM_KEYDOWN if matches!(w.0, 9 | 38 | 40) => {
                let mut targets = if menu {
                    vec![]
                } else {
                    vec![10, 11, 12, 13, 14]
                };
                if page == 6 {
                    targets.push(2);
                }
                if page == 3 {
                    // 4-qator ("Zaxira tugmalar") faqat ma'lumot bo'lgani uchun fokus olmaydi.
                    targets.extend(0..3);
                } else if page <= 4 {
                    targets.extend(0..rows(page, false, false).len() as i32);
                }
                if page == 4 {
                    targets.extend([7, 8, 9]);
                }
                let current = HOVER.get();
                let previous = w.0 == 38;
                let next = match targets.iter().position(|&i| current == (h, i)) {
                    Some(pos) if previous => (pos + targets.len() - 1) % targets.len(),
                    Some(pos) => (pos + 1) % targets.len(),
                    None if previous => targets.len() - 1,
                    None => 0,
                };
                HOVER.set((h, targets[next]));
                refresh();
            }
            WM_MOUSEMOVE | WM_LBUTTONUP | WM_KEYDOWN
                if msg != WM_KEYDOWN || matches!(w.0, 13 | 32) =>
            {
                let i = if msg == WM_KEYDOWN {
                    let (active, i) = HOVER.get();
                    if active != h || l.0 & (1 << 30) != 0 {
                        return LRESULT(0);
                    }
                    i
                } else {
                    hit(
                        page,
                        l.0 as i16 as i32 * 96 / dpi,
                        (l.0 >> 16) as i16 as i32 * 96 / dpi,
                    )
                };
                if HOVER.replace((h, i)) != (h, i) {
                    refresh()
                }
                if msg != WM_MOUSEMOVE && i >= 0 {
                    if page == 4 && (7..=9).contains(&i) {
                        if i == 7 {
                            exceptions::scan();
                            refresh()
                        } else {
                            exceptions::next(if i == 8 { -1 } else { 1 });
                        }
                    } else if i >= 10 {
                        PAGE.set(i - 8);
                        if PAGE.get() == 4 {
                            exceptions::scan();
                        }
                        refresh();
                    } else {
                        let (on, model) = hook::controls();
                        if let Some(&(_, _, _, cmd)) = rows(page, on, model).get(i as usize) {
                            if cmd == 8 {
                                crate::welcome::open();
                            } else if (5..=7).contains(&cmd) {
                                if let Some(name) = exceptions::page().get(cmd - 5) {
                                    exceptions::toggle(name.clone(), OWNER.get());
                                }
                            } else if cmd == CMD_AUTO_CAP {
                                hook::set_auto_capitalize(!hook::auto_capitalize());
                                refresh();
                            } else if cmd == 3 {
                                crate::desktop_settings::toggle_startup();
                                refresh();
                            } else if cmd == 2 {
                                crate::indicator::toggle();
                                refresh();
                            } else if cmd == OPEN {
                                let _ = ShowWindow(h, SW_HIDE);
                                open(false);
                            } else if cmd != 0 {
                                SendMessageW(OWNER.get(), WM_COMMAND, Some(WPARAM(cmd)), None);
                                refresh();
                            }
                        }
                    }
                }
            }
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(h, &mut ps);
                let mut r = RECT::default();
                let _ = GetClientRect(h, &mut r);
                let (a, b) = (r.right, r.bottom);
                if a > 0 && b > 0 {
                    let (on, model) = hook::controls();
                    let items = rows(page, on, model);
                    let list = exceptions::page();
                    let fallback = hook::fallback_keys_summary();
                    let data: Vec<_> = items
                        .iter()
                        .map(|&(title, note, flag, cmd)| {
                            let title = match cmd {
                                5..=7 => {
                                    exceptions::basename(&list[cmd - 5]).trim_end_matches(".exe")
                                }
                                _ => title,
                            };
                            let note = if (5..=7).contains(&cmd) && list[cmd - 5].contains('\\') {
                                list[cmd - 5].as_str()
                            } else if title == "Zaxira tugmalar" {
                                fallback.as_str()
                            } else {
                                note
                            };
                            (title, note, flag)
                        })
                        .collect();
                    let (active, index) = HOVER.get();
                    panel::controls(
                        (a, b, dpi),
                        page,
                        if active == h { index } else { -1 },
                        on,
                        exceptions::blocked(),
                        &data,
                        |pixels| {
                            let info = BITMAPINFO {
                                bmiHeader: BITMAPINFOHEADER {
                                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                                    biWidth: a,
                                    biHeight: -b,
                                    biPlanes: 1,
                                    biBitCount: 32,
                                    ..Default::default()
                                },
                                ..Default::default()
                            };
                            SetDIBitsToDevice(
                                dc,
                                0,
                                0,
                                a as u32,
                                b as u32,
                                0,
                                0,
                                0,
                                b as u32,
                                pixels.as_ptr().cast(),
                                &info,
                                DIB_RGB_COLORS,
                            );
                        },
                    );
                }
                let size = 30 * dpi / 96;
                let _ = DrawIconEx(
                    dc,
                    19 * dpi / 96,
                    21 * dpi / 96,
                    icon(status(hook::controls().0).0),
                    size,
                    size,
                    0,
                    None,
                    DI_NORMAL,
                );
                let _ = EndPaint(h, &ps);
            }
            _ => return DefWindowProcW(h, msg, w, l),
        }
        LRESULT(0)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn actions_match_visible_rows() {
        assert_eq!(super::hit(1, 250, 98), 0);
        assert_eq!(super::hit(1, 28, 187), 2);
        assert_eq!(super::hit(1, 28, 277), -1);
        assert_eq!(super::hit(4, 580, 350), 9);
        assert_eq!(super::hit(2, 600, 254), 2);
        assert_eq!(super::hit(2, 600, 280), 3);
        assert_eq!(super::hit(3, 600, 254), 2);
        assert_eq!(super::hit(3, 600, 280), -1);
        assert_eq!(super::hit(4, 600, 108), 0);
        assert_eq!(super::hit(5, 70, 146), 11);
    }
}
