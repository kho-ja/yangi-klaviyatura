//! Fokusni olmaydigan qisqa holat indikatori.
use crate::{popup, tray};
use std::{cell::Cell, time::Instant};
use windows::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{HiDpi::*, WindowsAndMessaging::*},
    },
};
pub const SHOW: u32 = WM_APP + 42;
#[cfg(feature = "desktop")]
pub fn restore(on: bool) {
    VISIBLE.set(on);
}
thread_local! {
 static VISIBLE:Cell<bool>=const{Cell::new(true)};
 static FAILED:Cell<bool>=const{Cell::new(false)};
 static START:Cell<Option<Instant>>=const{Cell::new(None)};
 static WIN:Cell<HWND>=Cell::default();
 static ON:Cell<bool>=const{Cell::new(true)};
}
pub fn enabled() -> bool {
    VISIBLE.get()
}
pub fn failed() -> bool {
    FAILED.get()
}
pub fn set_failed(value: bool) -> bool {
    FAILED.replace(value) != value
}
#[cfg(feature = "desktop")]
pub fn toggle() {
    VISIBLE.set(!enabled());
    crate::desktop_settings::save();
    if enabled() {
        show(crate::hook::controls().0)
    } else {
        hide()
    }
}
pub fn notify(h: HWND, on: bool) {
    if !on {
        set_failed(false);
    }
    // SAFETY: hook ichida oyna yaratmaymiz, faqat sonli xabar yuboramiz.
    if cfg!(feature = "desktop") {
        // SAFETY: xabarda faqat sonli holat yuboriladi.
        unsafe {
            let _ = PostMessageW(Some(h), SHOW, WPARAM(on as usize), LPARAM(0));
        }
    }
}
fn hide() {
    let h = WIN.get();
    // SAFETY: taymer va oyna shu oqimga tegishli.
    if !h.0.is_null() {
        // SAFETY: taymer shu oynaga tegishli.
        unsafe {
            let _ = KillTimer(Some(h), 1);
            let _ = ShowWindow(h, SW_HIDE);
        }
    }
}
fn position(p: POINT, r: RECT, w: i32, h: i32, gap: i32) -> (i32, i32) {
    let y = if p.y + gap + h <= r.bottom {
        p.y + gap
    } else {
        p.y - h - 4 * gap
    };
    (
        p.x.min(r.right - w).max(r.left),
        y.min(r.bottom - h).max(r.top),
    )
}
pub fn schedule(owner: HWND, on: bool) {
    if !enabled() {
        return;
    }
    hide();
    ON.set(on);
    crate::caret::sample_once();
    // SAFETY: bu taymer faqat tray oynasiga tegishli.
    unsafe {
        if SetTimer(Some(owner), SHOW as usize, 55, None) == 0 {
            show(on)
        }
    }
}
pub fn ready(owner: HWND) {
    // SAFETY: bir martalik taymerni shu oqimdan bekor qilamiz.
    unsafe {
        let _ = KillTimer(Some(owner), SHOW as usize);
    }
    show(ON.get());
}
pub fn show(on: bool) {
    if !enabled() {
        return;
    }
    // SAFETY: oyna va resurslar shu oqimda yaratiladi, fokus olinmaydi.
    unsafe {
        let mut p = POINT::default();
        if let Some((_, x, y)) = popup::caret() {
            p = POINT { x, y }
        } else if GetCursorPos(&mut p).is_err() {
            return;
        }
        let mut m = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST), &mut m).as_bool() {
            return;
        }
        hide();
        let mut h = WIN.get();
        if h.0.is_null() {
            let name = w!("YangiKlaviyaturaIndicator");
            let instance = GetModuleHandleW(None).unwrap_or_default().into();
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(proc),
                hInstance: instance,
                lpszClassName: name,
                ..Default::default()
            });
            let Ok(new) = CreateWindowExW(
                WS_EX_NOACTIVATE
                    | WS_EX_TOPMOST
                    | WS_EX_TOOLWINDOW
                    | WS_EX_LAYERED
                    | WS_EX_TRANSPARENT,
                name,
                w!("Holat"),
                WS_POPUP,
                p.x,
                p.y,
                1,
                1,
                None,
                None,
                Some(instance),
                None,
            ) else {
                return;
            };
            h = new;
            WIN.set(h);
        }
        ON.set(on);
        let _ = SetWindowPos(
            h,
            None,
            m.rcWork.left,
            m.rcWork.top,
            10,
            10,
            SWP_NOACTIVATE | SWP_NOZORDER,
        );
        let px = |v: i32| v * GetDpiForWindow(h).max(96) as i32 / 96;
        let (width, height) = (
            px(match tray::status(on).0 {
                102 => 135,
                105 | 106 => 278,
                _ => 200,
            }),
            px(42),
        );
        let (x, y) = position(p, m.rcWork, width, height, px(8));
        let region = CreateRoundRectRgn(0, 0, width + 1, height + 1, px(22), px(22));
        if !region.0.is_null() && SetWindowRgn(h, Some(region), false) == 0 {
            let _ = DeleteObject(region.into());
        }
        let _ = SetLayeredWindowAttributes(h, COLORREF(0), 255, LWA_ALPHA);
        let _ = InvalidateRect(Some(h), None, false);
        START.set(Some(Instant::now()));
        if SetTimer(Some(h), 1, 25, None) != 0 {
            let _ = SetWindowPos(
                h,
                Some(HWND_TOPMOST),
                x,
                y,
                width,
                height,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
    }
}
fn alpha(ms: u128) -> u8 {
    (800u128.saturating_sub(ms).min(200) * 255 / 200) as u8
}
unsafe extern "system" fn proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // SAFETY: chizish faqat BeginPaint va EndPaint oralig'ida bajariladi.
    unsafe {
        match msg {
            WM_TIMER => {
                let ms = START.get().map_or(800, |t| t.elapsed().as_millis());
                if ms >= 800 {
                    hide()
                } else if ms >= 600 {
                    let _ = SetLayeredWindowAttributes(h, COLORREF(0), alpha(ms), LWA_ALPHA);
                }
            }
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(h, &mut ps);
                let mut r = RECT::default();
                let _ = GetClientRect(h, &mut r);
                let px = |v: i32| v * r.bottom / 42;
                let (id, label) = tray::status(ON.get());
                let brush = CreateSolidBrush(COLORREF(0x302820));
                FillRect(dc, &r, brush);
                let _ = DeleteObject(brush.into());
                let _ = DrawIconEx(
                    dc,
                    px(11),
                    px(10),
                    tray::icon(id),
                    px(22),
                    px(22),
                    0,
                    None,
                    DI_NORMAL,
                );
                let font = CreateFontW(
                    -px(14),
                    0,
                    0,
                    0,
                    600,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET,
                    OUT_DEFAULT_PRECIS,
                    CLIP_DEFAULT_PRECIS,
                    ANTIALIASED_QUALITY,
                    0,
                    w!("Segoe UI"),
                );
                let prev = SelectObject(dc, font.into());
                SetBkMode(dc, TRANSPARENT);
                SetTextColor(dc, COLORREF(0xffffff));
                let mut text: Vec<_> = if id == 102 { "Öçirildi" } else { label }
                    .encode_utf16()
                    .collect();
                r.left = px(43);
                DrawTextW(
                    dc,
                    &mut text,
                    &mut r,
                    DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );
                SelectObject(dc, prev);
                let _ = DeleteObject(font.into());
                let _ = EndPaint(h, &ps);
            }
            _ => return DefWindowProcW(h, msg, w, l),
        }
        LRESULT(0)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timing_and_edges() {
        assert_eq!(
            [alpha(0), alpha(600), alpha(700), alpha(800)],
            [255, 255, 127, 0]
        );
        let r = RECT {
            left: -1920,
            right: 0,
            top: 0,
            bottom: 1000,
        };
        assert_eq!(
            position(POINT { x: -1, y: 995 }, r, 200, 42, 8),
            (-200, 921)
        );
    }
    #[test]
    fn resources() {
        for id in 101..=106 {
            assert!(!tray::icon(id).0.is_null(), "{id}");
        }
    }
}
