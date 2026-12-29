//! macOS daemon: `CGEventTap` orqali yangi o'zbek alifbosiga konvertatsiya.
//!
//! Dizayn qarori: `docs/adr/0001-daemon-instead-of-native-os-layout.md`.

#[cfg(any(target_os = "macos", test))]
use yangi_klaviyatura_daemon_common::completion;
#[cfg(any(target_os = "macos", test))]
mod desktop;
#[cfg(any(target_os = "macos", test))]
mod events;
#[cfg(any(target_os = "macos", test))]
mod geometry;
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
mod keymap;
#[cfg(any(target_os = "macos", test))]
mod scope;
#[cfg(target_os = "macos")]
mod tap;

use yangi_klaviyatura_daemon_common::cli;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if cli::maybe_print_passport(&args, env!("CARGO_PKG_VERSION"), env!("CARGO_PKG_LICENSE")) {
        return;
    }

    if cli::is_selftest(&args) {
        let mut cfg = cli::load_launch_config(&args);
        cli::maybe_run_selftest(&args, &mut cfg);
        return;
    }

    #[cfg(target_os = "macos")]
    {
        let Some(_guard) = yangi_klaviyatura_daemon_common::instance::start() else {
            eprintln!("[yangi-klaviyatura] boshqa nusxa allaqachon ishlamoqda.");
            return;
        };
        let cfg = cli::load_launch_config(&args);
        let has_model = cfg.has_model;
        let dictionary = completion::Dictionary::load(&cfg.lexicon_path)
            .map_err(|e| eprintln!("Takliflar yuklanmadi: {e}"))
            .ok();
        let has_dictionary = dictionary.is_some();
        if cfg.debug {
            eprintln!(
                "[yangi-klaviyatura] debug: data={}, model={} (yuklandi={}), lug'at={} (takliflar={})",
                cfg.data_dir.display(),
                cfg.model_path.display(),
                has_model,
                cfg.lexicon_path.display(),
                has_dictionary,
            );
        }
        let state = cli::init_daemon_state("macOS daemon (CGEventTap)", "Ctrl+Option+Y", cfg);
        tap::run(
            desktop::Desktop::new(state, dictionary),
            has_model,
            has_dictionary,
        );
    }

    #[cfg(not(target_os = "macos"))]
    {
        eprintln!("yangi-klaviyatura-macos faqat macOS'da ishlaydi (--selftest bundan mustasno).");
        std::process::exit(1);
    }
}

/// Sozlamalar oynasidagi bitta qator uchun C-ABI tuzilmasi.
#[cfg(target_os = "macos")]
#[repr(C)]
pub struct CSettingsRow {
    pub label: *const std::ffi::c_char,
    pub note: *const std::ffi::c_char,
    pub checked: bool,
}

#[cfg(target_os = "macos")]
#[no_mangle]
pub extern "C" fn yk_settings_hit(input: yk_desktop_ui::SettingsInput, x: i32, y: i32) -> i32 {
    input.hit(x, y)
}

#[cfg(target_os = "macos")]
#[no_mangle]
pub extern "C" fn yk_settings_next(
    input: yk_desktop_ui::SettingsInput,
    current: i32,
    backwards: bool,
) -> i32 {
    // AppKit bo‘limlarni Tab va yon o‘qlar bilan alohida tanlaydi.
    let mut items: Vec<_> = input.targets().filter(|&id| id < 10).collect();
    if backwards {
        items.reverse();
    }
    let next = items
        .iter()
        .position(|&id| id == current)
        .map_or(0, |i| i + 1);
    items.get(next).or(items.first()).copied().unwrap_or(-1)
}

#[cfg(target_os = "macos")]
#[no_mangle]
pub static YK_SETTINGS_WIDTH: i32 = yk_desktop_ui::SETTINGS_WIDTH;
#[cfg(target_os = "macos")]
#[no_mangle]
pub static YK_SETTINGS_HEIGHT: i32 = yk_desktop_ui::SETTINGS_HEIGHT;

/// Tasvir chaqiruvdan keyin ham kerak bo‘lgani uchun RGB buferini AppKit boshqaradi.
///
/// # Safety
/// `rows` `row_count` ta yaroqli `CSettingsRow` elementiga ishora qilishi (yoki `row_count == 0`),
/// har bir null bo‘lmagan `label`/`note` NUL bilan tugaydigan C satri bo‘lishi,
/// `out` esa kamida `len` bayt yoziladigan xotira bo‘lishi shart.
#[cfg(target_os = "macos")]
#[no_mangle]
pub unsafe extern "C" fn yk_render_settings(
    screen: u8,
    hover: i32,
    power: bool,
    excluded: bool,
    unavailable: bool,
    rows: *const CSettingsRow,
    row_count: usize,
    scale: u8,
    out: *mut u8,
    len: usize,
) -> bool {
    if out.is_null() {
        return false;
    }
    let slice = if rows.is_null() || row_count == 0 {
        &[]
    } else {
        // SAFETY: Chaqiruvchi `row_count` uzunlikdagi yaroqli `CSettingsRow` massivini beradi.
        unsafe { std::slice::from_raw_parts(rows, row_count) }
    };
    let mut ui_rows = Vec::with_capacity(slice.len());
    for row in slice {
        let label = if row.label.is_null() {
            ""
        } else {
            // SAFETY: Chaqiruvchi null bo‘lmagan `label` NUL bilan tugaydigan C satri ekanini kafolatlaydi.
            match unsafe { std::ffi::CStr::from_ptr(row.label) }.to_str() {
                Ok(s) => s,
                Err(err) => {
                    eprintln!("yk_render_settings: noto‘g‘ri UTF-8 label: {err}");
                    ""
                }
            }
        };
        let note = if row.note.is_null() {
            ""
        } else {
            // SAFETY: Chaqiruvchi null bo‘lmagan `note` NUL bilan tugaydigan C satri ekanini kafolatlaydi.
            match unsafe { std::ffi::CStr::from_ptr(row.note) }.to_str() {
                Ok(s) => s,
                Err(err) => {
                    eprintln!("yk_render_settings: noto‘g‘ri UTF-8 note: {err}");
                    ""
                }
            }
        };
        ui_rows.push(yk_desktop_ui::SettingsRow {
            label,
            note,
            checked: row.checked,
        });
    }
    let view = yk_desktop_ui::SettingsView {
        screen,
        hover,
        power,
        excluded,
        unavailable,
        version: env!("CARGO_PKG_VERSION"),
        rows: &ui_rows,
    };
    let data = yk_desktop_ui::render_settings(&view, scale);
    if data.len() != len {
        return false;
    }
    // SAFETY: AppKit buferi chaqiruv davomida tirik va uzunligi tekshirildi.
    unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), out, len) };
    true
}

/// AppKit tray popover (`306 × 266`) RGB buferini Windows bilan bir xil Slint dizaynida to‘ldiradi.
///
/// # Safety
/// `out` kamida `len` bayt yoziladigan xotira bo‘lishi shart.
#[cfg(target_os = "macos")]
#[no_mangle]
pub unsafe extern "C" fn yk_render_tray_menu(
    hover: i32,
    power: bool,
    suggest: bool,
    has_dictionary: bool,
    excluded: bool,
    unavailable: bool,
    scale: u8,
    out: *mut u8,
    len: usize,
) -> bool {
    if out.is_null() {
        return false;
    }
    let view = yk_desktop_ui::TrayMenuView {
        hover,
        power,
        suggest,
        has_dictionary,
        excluded,
        unavailable,
    };
    let data = yk_desktop_ui::render_tray_menu(&view, scale);
    if data.len() != len {
        return false;
    }
    // SAFETY: AppKit buferi chaqiruv davomida tirik va uzunligi tekshirildi.
    unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), out, len) };
    true
}

/// AppKit takliflar uchun ajratgan RGB buferini strukturalangan ro‘yxat bilan to‘ldiradi.
///
/// # Safety
/// `count > 0` bo‘lsa, `words` kamida `count` ta NUL bilan tugaydigan C satri ko‘rsatkichiga
/// ishora qilishi, `out` esa kamida `len` bayt yoziladigan xotira bo‘lishi shart.
#[cfg(target_os = "macos")]
#[no_mangle]
pub unsafe extern "C" fn yk_popup_frame(
    words: *const *const std::ffi::c_char,
    count: usize,
    selected: i32,
    strip: bool,
    scale: u8,
    out: *mut u8,
    len: usize,
) -> bool {
    if out.is_null() || (count > 0 && words.is_null()) {
        return false;
    }
    let n = count.min(5);
    let mut items = Vec::with_capacity(n);
    if n > 0 {
        // SAFETY: Chaqiruvchi `count` ta ko‘rsatkichli yaroqli massiv beradi.
        let ptrs = unsafe { std::slice::from_raw_parts(words, n) };
        for &ptr in ptrs {
            if ptr.is_null() {
                return false;
            }
            // SAFETY: Har bir ko‘rsatkich chaqiruv davomida yaroqli C satri.
            let Ok(word) = unsafe { std::ffi::CStr::from_ptr(ptr) }.to_str() else {
                return false;
            };
            items.push(word);
        }
    }
    let sel = usize::try_from(selected).ok();
    let rgb = yk_desktop_ui::popup_frame(&items, sel, strip, scale);
    if rgb.len() != len {
        return false;
    }
    // SAFETY: AppKit ajratgan bufer uzunligi tekshirildi.
    unsafe { std::ptr::copy_nonoverlapping(rgb.as_ptr(), out, len) };
    true
}

/// Tanishtiruv oynasi yopilganda Slint fon tasviri xotirasini bo‘shatadi.
#[cfg(target_os = "macos")]
#[no_mangle]
pub extern "C" fn yk_release_intro() {
    yk_desktop_ui::release_intro();
}

/// Taniştiruv kadrini AppKit buferiga yozadi.
///
/// # Safety
/// `out` kamida `len` bayt yoziladigan xotira bölişi kerak.
#[cfg(target_os = "macos")]
#[no_mangle]
pub unsafe extern "C" fn yk_journey_frame(
    page: u8,
    tick: u32,
    bits: u16,
    last_toggle: i8,
    scale: u8,
    out: *mut u8,
    len: usize,
) {
    let data = yk_desktop_ui::desktop_journey(page, tick, bits, last_toggle, scale);
    if !out.is_null() && data.len() == len {
        // SAFETY: AppKit buferi kadr çizilgunça saqlanadi.
        unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), out, len) };
    }
}

/// macOS Retina (@2x 36x36 PNG) menyu belgilari dastur bilan birga yiğiladi.
#[cfg(target_os = "macos")]
#[no_mangle]
pub extern "C" fn yk_icon(index: usize, install: extern "C" fn(*const u8, usize)) {
    const ICONS: [&[u8]; 6] = [
        include_bytes!("../assets/tray-active.png"),
        include_bytes!("../assets/tray-off.png"),
        include_bytes!("../assets/tray-old.png"),
        include_bytes!("../assets/tray-exception.png"),
        include_bytes!("../assets/tray-unavailable.png"),
        include_bytes!("../assets/tray-error.png"),
    ];
    if let Some(data) = ICONS.get(index) {
        install(data.as_ptr(), data.len());
    }
}

#[cfg(all(test, target_os = "macos"))]
mod ffi_tests {
    use super::*;
    use std::cell::RefCell;
    use std::ffi::CString;

    #[test]
    fn journey_autostart_only_affects_the_preferences_page() {
        fn frame(page: u8, bits: u16) -> Vec<u8> {
            let mut rgb = vec![0; 800 * 520 * 3];
            // SAFETY: Bir o‘lchamli RGB kadr uchun to‘liq bufer ajratilgan.
            unsafe { yk_journey_frame(page, 2000, bits, -1, 1, rgb.as_mut_ptr(), rgb.len()) };
            rgb
        }
        for page in 0..=4 {
            let off = frame(page, 1);
            let on = frame(page, 1 | (1 << 8));
            assert!(off.iter().any(|&v| v != 0));
            assert_eq!(off != on, page == 3);
        }
        yk_release_intro();
    }

    #[test]
    fn structured_popup_frame_renders_tab_and_enter_selection() {
        let w0 = CString::new("özbek").unwrap();
        let w1 = CString::new("özbekiston").unwrap();
        let ptrs = [w0.as_ptr(), w1.as_ptr()];
        let expected_len = 282 * (10 + 38 * 2) * 3;
        let mut tab_buf = vec![0u8; expected_len];
        let mut enter_buf = vec![0u8; expected_len];

        // SAFETY: `ptrs` va buferlar joriy stekda yaroqli.
        unsafe {
            assert!(yk_popup_frame(
                ptrs.as_ptr(),
                ptrs.len(),
                -1,
                false,
                1,
                tab_buf.as_mut_ptr(),
                tab_buf.len(),
            ));
            assert!(yk_popup_frame(
                ptrs.as_ptr(),
                ptrs.len(),
                0,
                false,
                1,
                enter_buf.as_mut_ptr(),
                enter_buf.len(),
            ));
            assert!(!yk_popup_frame(
                std::ptr::null(),
                1,
                -1,
                false,
                1,
                tab_buf.as_mut_ptr(),
                tab_buf.len(),
            ));
        }
        assert_ne!(tab_buf, enter_buf);

        // Gorizontal tasma (strip=true) rejimi: (10 + 180 * 2) x 48 x 3.
        let strip_len = (10 + 180 * 2) * 48 * 3;
        let mut strip_buf = vec![0u8; strip_len];
        // SAFETY: `ptrs` va `strip_buf` joriy stekda yaroqli.
        unsafe {
            assert!(yk_popup_frame(
                ptrs.as_ptr(),
                ptrs.len(),
                -1,
                true,
                1,
                strip_buf.as_mut_ptr(),
                strip_buf.len(),
            ));
        }

        // Tray popover (306 x 266 x 3) FFI tekshiruvi.
        let tray_len = 306 * 266 * 3;
        let mut tray_idle = vec![0u8; tray_len];
        let mut tray_hover = vec![0u8; tray_len];
        // SAFETY: `tray_idle` va `tray_hover` joriy stekda yaroqli.
        unsafe {
            assert!(yk_render_tray_menu(
                -1,
                true,
                true,
                true,
                false,
                false,
                1,
                tray_idle.as_mut_ptr(),
                tray_idle.len(),
            ));
            assert!(yk_render_tray_menu(
                0,
                true,
                true,
                true,
                false,
                false,
                1,
                tray_hover.as_mut_ptr(),
                tray_hover.len(),
            ));
            assert_ne!(tray_idle, tray_hover);
            assert!(!yk_render_tray_menu(
                -1,
                true,
                true,
                true,
                false,
                false,
                1,
                std::ptr::null_mut(),
                tray_len,
            ));
        }
    }

    #[test]
    fn app_version_ffi_returns_cargo_pkg_version() {
        let ptr = tap::yk_app_version();
        assert!(!ptr.is_null());
        // SAFETY: `yk_app_version` statik NUL bilan tugaydigan satr qaytaradi.
        let version = unsafe { std::ffi::CStr::from_ptr(ptr) }.to_str().unwrap();
        assert_eq!(version, env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn settings_input_skips_unavailable_rows_and_reaches_pagination() {
        let input = yk_desktop_ui::SettingsInput {
            tab: 1,
            apps: 0,
            dictionary: false,
            model: true,
        };
        assert_eq!(yk_settings_hit(input, 300, 90), -1);
        assert_eq!(yk_settings_next(input, -1, false), 1);
        let apps = yk_desktop_ui::SettingsInput { tab: 2, ..input };
        assert_eq!(yk_settings_next(apps, -1, true), 9);
        assert_eq!(yk_settings_next(apps, 9, false), 7);
    }

    #[test]
    fn render_settings_ffi_draws_all_five_tabs() {
        let label = CString::new("Klaviatura").unwrap();
        let note = CString::new("Barcha ilovalarda yoqiş").unwrap();
        let rows = [CSettingsRow {
            label: label.as_ptr(),
            note: note.as_ptr(),
            checked: true,
        }];
        let expected_len = 660 * 396 * 3;
        let mut frames = Vec::new();
        for screen in 0..5u8 {
            let mut buf = vec![0u8; expected_len];
            // SAFETY: `rows` va `buf` joriy stekda yaroqli.
            let ok = unsafe {
                yk_render_settings(
                    screen,
                    -1,
                    true,
                    false,
                    false,
                    rows.as_ptr(),
                    rows.len(),
                    1,
                    buf.as_mut_ptr(),
                    buf.len(),
                )
            };
            assert!(ok);
            frames.push(buf);
        }
        assert_ne!(frames[0], frames[1]);
        assert_ne!(frames[1], frames[2]);
        assert_ne!(frames[2], frames[3]);
        assert_ne!(frames[3], frames[4]);
    }

    #[test]
    fn fallback_keys_summary_ffi_writes_nul_terminated_utf8() {
        let mut buf = [0u8; 128];
        // SAFETY: `buf` 128 bayt yoziladigan stek buferi.
        let written =
            unsafe { tap::yk_fallback_keys_summary(buf.as_mut_ptr().cast(), buf.len()) };
        assert!(written > 0);
        assert_eq!(buf[written], 0);
        let text = std::str::from_utf8(&buf[..written]).unwrap();
        assert!(!text.is_empty());
        // SAFETY: null / 0 uzunlik xavfsiz 0 qaytarishi kerak.
        unsafe {
            assert_eq!(tap::yk_fallback_keys_summary(std::ptr::null_mut(), 16), 0);
            assert_eq!(tap::yk_fallback_keys_summary(buf.as_mut_ptr().cast(), 0), 0);
        }
    }

    #[test]
    fn retina_tray_icons_are_embedded_pngs() {
        thread_local! {
            static CAPTURED: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
        }
        extern "C" fn capture(ptr: *const u8, len: usize) {
            // SAFETY: `yk_icon` statik bayt massiviga ishora beradi.
            let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
            CAPTURED.with(|c| *c.borrow_mut() = bytes.to_vec());
        }
        for i in 0..6 {
            CAPTURED.with(|c| c.borrow_mut().clear());
            yk_icon(i, capture);
            CAPTURED.with(|c| {
                let b = c.borrow();
                assert!(b.len() > 8, "ikonka {i} bo‘sh bo‘lmasligi kerak");
                assert_eq!(&b[..8], b"\x89PNG\r\n\x1a\n", "ikonka {i} PNG bo‘lishi kerak");
            });
        }
        yk_release_intro();
    }
}
