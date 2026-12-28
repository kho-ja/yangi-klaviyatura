//! Sinov oynasida bitta standart Windows matn maydoni bor.
use std::cell::Cell;
use windows::Win32::{Graphics::Gdi::*, UI::HiDpi::*};
pub fn refresh() {
    let h = WIN.get();
    if !h.0.is_null() {
        // SAFETY: taniştiruv oynasini qayta çizamiz.
        unsafe {
            let _ = InvalidateRect(Some(h), None, false);
        }
    }
}
use windows::{
    core::w,
    Win32::{
        Foundation::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{Input::KeyboardAndMouse::SetFocus, WindowsAndMessaging::*},
    },
};

thread_local! {
 pub static CONFLICT:Cell<bool>=const{Cell::new(false)};
 static STEP:Cell<i32>=const{Cell::new(0)};
 static START:Cell<Option<std::time::Instant>>=const{Cell::new(None)};
 static SOUND:Cell<bool>=const{Cell::new(true)};
 static MOTION:Cell<bool>=const{Cell::new(true)};
 static AUTO:Cell<bool>=const{Cell::new(false)};
 static LAST:Cell<i32>=const{Cell::new(-1)};
 static FONT:Cell<HFONT>=Cell::default();
 static WIN:Cell<HWND>=Cell::default();
 static SEEN:Cell<bool>=const{Cell::new(false)};
}
pub fn restore(sound: bool, motion: bool, seen: bool) {
    SOUND.set(sound);
    MOTION.set(motion);
    SEEN.set(seen);
}
pub fn choices() -> [bool; 3] {
    [SOUND.get(), MOTION.get(), SEEN.get()]
}
pub fn first_run() {
    if !SEEN.get() {
        open()
    }
}
#[cfg(test)]
pub fn focused() -> bool {
    // SAFETY: faqat faol oyna identifikatori öqiladi.
    unsafe { GetForegroundWindow() == WIN.get() }
}
pub fn open() {
    // SAFETY: ikkala oyna ham shu oqimga tegishli. EDIT standart oyna protsedurasini ishlatadi.
    unsafe {
        let mut h = WIN.get();
        if h.0.is_null() {
            let class = w!("YangiKlaviyaturaWelcome");
            let instance = GetModuleHandleW(None).unwrap_or_default().into();
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(proc),
                hInstance: instance,
                lpszClassName: class,
                ..Default::default()
            });
            let Ok(new) = CreateWindowExW(
                Default::default(),
                class,
                w!("Yangi Klaviyatura"),
                WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                728 * GetDpiForSystem() as i32 / 96,
                606 * GetDpiForSystem() as i32 / 96,
                None,
                None,
                Some(instance),
                None,
            ) else {
                return;
            };
            h = new;
            let mut r = RECT::default();
            let _ = GetClientRect(h, &mut r);
            let dpi = GetDpiForWindow(h) as i32;
            if CreateWindowExW(
                Default::default(),
                w!("EDIT"),
                w!(""),
                WS_CHILD | WS_TABSTOP | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
                30 * dpi / 96,
                250 * dpi / 96,
                r.right - 60 * dpi / 96,
                r.bottom - 380 * dpi / 96,
                Some(h),
                None,
                Some(instance),
                None,
            )
            .is_err()
            {
                let _ = DestroyWindow(h);
                return;
            }
            WIN.set(h);
            // Windows birinçi ShowWindow uchun launcher bergan yashirin holatni qo‘llashi mumkin.
            let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
            let mut work = RECT::default();
            if SystemParametersInfoW(
                SPI_GETWORKAREA,
                0,
                Some((&mut work as *mut RECT).cast()),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )
            .is_ok()
            {
                let width = (728 * dpi / 96).min(work.right - work.left);
                let height = (606 * dpi / 96).min(work.bottom - work.top);
                let _ = SetWindowPos(
                    h,
                    None,
                    (work.right + work.left - width) / 2,
                    (work.bottom + work.top - height) / 2,
                    width,
                    height,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            AUTO.set(crate::desktop_settings::startup());
            LAST.set(-1);
            page(0);
        }
        let _ = ShowWindow(
            h,
            if IsIconic(h).as_bool() {
                SW_RESTORE
            } else {
                SW_SHOW
            },
        );
        let _ = SetForegroundWindow(h);
        focus(h);
    }
}
unsafe extern "system" fn proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // SAFETY: faqat oynaning öz farzandini joylashtiramiz. Matn va tugmalarni Windows boshqaradi.
    unsafe {
        let dpi = GetDpiForWindow(h).max(96) as i32;
        let mut r = RECT::default();
        let _ = GetClientRect(h, &mut r);
        match msg {
            WM_CTLCOLOREDIT => {
                let dc = HDC(w.0 as *mut _);
                SetTextColor(dc, COLORREF(0x00dff6ff));
                SetBkColor(dc, COLORREF(0x00221a09));
                SetDCBrushColor(dc, COLORREF(0x00221a09));
                return LRESULT(GetStockObject(DC_BRUSH).0 as isize);
            }
            WM_PAINT => {
                let mut paint = PAINTSTRUCT::default();
                let dc = BeginPaint(h, &mut paint);
                let (a, b) = (r.right, r.bottom);
                if a > 0 && b > 0 {
                    let page = STEP.get();
                    let on = crate::hook::controls().0;
                    let old = crate::popup::old();
                    let suggest = crate::popup::enabled();
                    let indicator = crate::indicator::enabled();
                    let hint = match page {
                        0 => "Örgangan klaviaturangizda ö, ğ, ş va ç bilan yozing.",
                        1 if CONFLICT.get() => "Ctrl + Alt + L band. Alifboni yuqoridan tanlang.",
                        1 => "Ctrl + Alt + L   ·   Alifboni almaştiriş",
                        2 if !on => "Ctrl + Alt + Y   ·   Yoqiş va öçiriş",
                        2 if suggest => "↑ ↓   Tanlaş       Tab   Qabul qiliş       Esc   Yopiş",
                        2 => "Söz takliflarini keyingi bosqiçda yoqişingiz mumkin.",
                        3 => match LAST.get() {
                            0 if !crate::popup::available() => "Luğat yuklanmadi.",
                            0 if suggest && old => "ozb   →   o‘zbek   ·   o‘zbekiston",
                            0 if suggest => "ozb   →   özbek   ·   özbekiston",
                            0 => "Takliflar öçirilgan.",
                            1 if indicator => "Rejim özgarganda indikator körinadi.",
                            1 => "Indikator öçirilgan.",
                            2 if AUTO.get() => "Windows oçilganda klaviatura işga tuşadi.",
                            2 => "Klaviaturani özingiz işga tuşirasiz.",
                            _ => "Tanlovlar darhol saqlanadi.",
                        },
                        _ => "Ctrl + Alt + Y   ·   Yoqiş va öçiriş",
                    };
                    let (clock, date) = if page == 4 {
                        // SAFETY: GetLocalTime faqat mahalliy vaqtni qaytaradi.
                        let now = windows::Win32::System::SystemInformation::GetLocalTime();
                        (
                            format!("{:02}:{:02}", now.wHour, now.wMinute),
                            format!("{:02}.{:02}.{}", now.wDay, now.wMonth, now.wYear),
                        )
                    } else {
                        (String::new(), String::new())
                    };
                    crate::panel::controls(
                        (a, b, dpi),
                        -1 - page,
                        elapsed(),
                        on,
                        old,
                        &[
                            (hint, &clock, MOTION.get()),
                            ("", &date, SOUND.get()),
                            ("", "", suggest),
                            ("", "", indicator),
                            ("", "", AUTO.get()),
                        ],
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
                let _ = EndPaint(h, &paint);
            }
            WM_TIMER if w.0 == 47 => {
                if elapsed() >= duration() {
                    let _ = KillTimer(Some(h), 47);
                }
                refresh();
            }
            WM_KEYDOWN if w.0 == 13 && STEP.get() != 2 && l.0 & (1 << 30) == 0 => next(h),
            WM_LBUTTONUP => {
                let x = (l.0 as u16 as i32) * 96 / dpi;
                let y = ((l.0 >> 16) as u16 as i32) * 96 / dpi;
                let width = r.right * 96 / dpi;
                let height = r.bottom * 96 / dpi;
                let dx = x - width / 2;
                let dy = y - height / 2;
                let step = STEP.get();
                if (18..55).contains(&y) && (38..75).contains(&(width - x)) {
                    SOUND.set(!SOUND.get());
                    crate::desktop_settings::save();
                    sound(false);
                } else if (18..55).contains(&y) && (84..121).contains(&(width - x)) {
                    MOTION.set(!MOTION.get());
                    crate::desktop_settings::save();
                    if MOTION.get() {
                        page(step)
                    } else {
                        let _ = KillTimer(Some(h), 47);
                        sound(false);
                    }
                } else if (30..=82).contains(&(height - y)) && (34..=198).contains(&(width - x)) {
                    next(h)
                } else if (30..=82).contains(&(height - y)) && (20..153).contains(&x) {
                    page((step - 1).max(0))
                } else if step == 1 && dx.abs() < 155 && (14..66).contains(&dy) {
                    if crate::popup::old() != (dx >= 0) {
                        crate::hook::welcome_command(crate::tray::CMD_OLD);
                        sound(false)
                    }
                } else if step == 1 && dx.abs() < 220 && (-109..0).contains(&dy) {
                    crate::hook::welcome_command(crate::tray::CMD_OLD);
                    sound(false);
                } else if step == 3 && dx.abs() < 190 && (-44..100).contains(&dy) {
                    let i = (dy + 44) / 48;
                    LAST.set(i);
                    match i {
                        0 if crate::popup::available() => {
                            crate::hook::welcome_command(crate::tray::CMD_SUGGEST)
                        }
                        1 => crate::indicator::toggle(),
                        2 => {
                            crate::desktop_settings::toggle_startup();
                            AUTO.set(crate::desktop_settings::startup())
                        }
                        _ => (),
                    }
                    crate::preferences::refresh();
                    sound(false);
                } else if step == 4 && (-117..-83).contains(&dx) && (55..93).contains(&dy) {
                    page(3)
                }
                refresh();
            }
            WM_DPICHANGED => {
                let rect = &*(l.0 as *const RECT);
                let _ = SetWindowPos(
                    h,
                    None,
                    rect.left,
                    rect.top,
                    rect.right - rect.left,
                    rect.bottom - rect.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                refresh();
            }
            WM_ACTIVATE if w.0 & 0xffff != 0 => {
                // WinEvent o'z jarayonimizdagi fokus hodisalarini o'tkazib yuboradi.
                crate::exceptions::sync();
                AUTO.set(crate::desktop_settings::startup());
                refresh();
            }
            WM_SIZE => layout(h),
            WM_SETFOCUS if STEP.get() == 2 => focus(h),
            WM_DESTROY if WIN.get() == h => {
                PlaySoundW(std::ptr::null(), std::ptr::null(), 0);
                let _ = KillTimer(Some(h), 47);
                let font = FONT.replace(HFONT::default());
                if !font.0.is_null() {
                    let _ = DeleteObject(font.into());
                }
                WIN.set(HWND::default());
                crate::panel::release_intro();
                if !SEEN.replace(true) {
                    crate::desktop_settings::save();
                }
            }
            _ => return DefWindowProcW(h, msg, w, l),
        }
        LRESULT(0)
    }
}
#[link(name = "winmm")]
unsafe extern "system" {
    fn PlaySoundW(data: *const u8, module: *const std::ffi::c_void, flags: u32) -> i32;
}
fn sound(intro: bool) {
    let data: &[u8] = if intro {
        include_bytes!("intro.wav")
    } else {
        include_bytes!("tap.wav")
    };
    // SAFETY: WAV baytlari statik, asinxron ijro tugagunça amal qiladi.
    unsafe {
        if SOUND.get() {
            PlaySoundW(data.as_ptr(), std::ptr::null(), 7);
        } else {
            PlaySoundW(std::ptr::null(), std::ptr::null(), 0);
        }
    }
}
fn duration() -> i32 {
    match STEP.get() {
        0 => 970,
        1 => 650,
        4 => 1870,
        _ => 0,
    }
}
fn elapsed() -> i32 {
    if MOTION.get() {
        START
            .get()
            .map_or(2000, |s| s.elapsed().as_millis().min(2000) as i32)
    } else {
        2000
    }
}
fn focus(h: HWND) {
    // SAFETY: faqat faol sinov maydoniga fokus beramiz.
    unsafe {
        if GetForegroundWindow() != h {
            return;
        }
        if STEP.get() == 2 {
            if let Ok(edit) = GetWindow(h, GW_CHILD) {
                let _ = SetFocus(Some(edit));
            }
        } else {
            let _ = SetFocus(Some(h));
        }
    }
}
fn layout(h: HWND) {
    // SAFETY: shriftni almaştirgaç eski resursni böşatamiz.
    unsafe {
        let Ok(edit) = GetWindow(h, GW_CHILD) else {
            return;
        };
        let mut r = RECT::default();
        let _ = GetClientRect(h, &mut r);
        let d = GetDpiForWindow(h) as i32;
        let _ = MoveWindow(
            edit,
            (r.right - 450 * d / 96) / 2,
            r.bottom / 2 + 12 * d / 96,
            450 * d / 96,
            33 * d / 96,
            true,
        );
        let font = CreateFontW(
            -25 * d / 96,
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            0,
            w!("Segoe UI"),
        );
        if !font.0.is_null() {
            SendMessageW(
                edit,
                WM_SETFONT,
                Some(WPARAM(font.0 as usize)),
                Some(LPARAM(1)),
            );
            let prev = FONT.replace(font);
            if !prev.0.is_null() {
                let _ = DeleteObject(prev.into());
            }
        }
    }
}
pub fn page(step: i32) {
    let h = WIN.get();
    STEP.set(step);
    START.set(Some(std::time::Instant::now()));
    // SAFETY: EDIT faqat sinov bosqiçida oçiladi. Harakat tugaganda taymer töxtaydi.
    unsafe {
        let _ = KillTimer(Some(h), 47);
        if let Ok(edit) = GetWindow(h, GW_CHILD) {
            let _ = ShowWindow(edit, if step == 2 { SW_SHOW } else { SW_HIDE });
        }
        layout(h);
        focus(h);
        if duration() > 0 && MOTION.get() {
            SetTimer(Some(h), 47, 16, None);
        }
    }
    sound(step == 0 || step == 4);
    refresh();
}
fn next(h: HWND) {
    if STEP.get() == 4 {
        // SAFETY: taniştiruv oynasini öz oqimida yopamiz.
        unsafe {
            let _ = DestroyWindow(h);
        }
    } else {
        page(STEP.get() + 1);
    }
}
