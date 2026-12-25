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
        let mut cfg = config(&args);
        cli::maybe_run_selftest(&args, &mut cfg);
        return;
    }

    #[cfg(target_os = "macos")]
    {
        let Some(_guard) = yangi_klaviyatura_daemon_common::instance::start() else {
            return;
        };
        let cfg = config(&args);
        let dictionary = completion::Dictionary::load(&cfg.lexicon_path)
            .map_err(|e| eprintln!("Takliflar yuklanmadi: {e}"))
            .ok();
        let state = cli::init_daemon_state("macOS daemon (CGEventTap)", "Ctrl+Option+Y", cfg);
        tap::run(desktop::Desktop::new(state, dictionary));
    }

    #[cfg(not(target_os = "macos"))]
    {
        eprintln!("yangi-klaviyatura-macos faqat macOS'da ishlaydi (--selftest bundan mustasno).");
        std::process::exit(1);
    }
}

fn config(args: &[String]) -> cli::LaunchConfig {
    let mut args = args.to_vec();
    if !args.iter().any(|a| a == "--data") {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                for path in [dir.join("data"), dir.join("../Resources/data")] {
                    if path.join("model.ykmm").is_file() {
                        args.extend(["--data".into(), path.to_string_lossy().into_owned()]);
                        break;
                    }
                    if path.join("model.bin").is_file() {
                        break;
                    }
                }
            }
        }
    }
    let mut cfg = cli::load_launch_config(&args);
    let mapped = cfg.data_dir.join("model.ykmm");
    if !cfg.has_model && mapped.is_file() && cfg.model_path != mapped {
        cfg.model_path = mapped;
        let suffix = ["suffixes.txt", "affixes.txt", "uz_UZ.aff"]
            .into_iter()
            .map(|n| cfg.data_dir.join(n))
            .find(|p| p.exists());
        cfg.has_model = cfg.engine.load_resources(
            &cfg.model_path,
            &cfg.lexicon_path,
            Some(&cfg.data_dir.join("english_reject.txt")),
            suffix.as_deref(),
        );
    }
    cfg
}

/// Sozlamalar oynasidagi bitta qator uchun C-ABI tuzilmasi.
#[cfg(target_os = "macos")]
#[repr(C)]
pub struct CSettingsRow {
    pub label: *const std::ffi::c_char,
    pub note: *const std::ffi::c_char,
    pub checked: bool,
}

/// To‘rt bo‘limli sozlamalar oynasini AppKit ajratgan RGB buferiga chizadi.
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
        // SAFETY: Chaqiruvchi null bo‘lmagan `label` NUL bilan tugaydigan C satri ekanini kafolatlaydi.
        let label = if row.label.is_null() {
            ""
        } else {
            match unsafe { std::ffi::CStr::from_ptr(row.label) }.to_str() {
                Ok(s) => s,
                Err(err) => {
                    eprintln!("yk_render_settings: noto‘g‘ri UTF-8 label: {err}");
                    ""
                }
            }
        };
        // SAFETY: Chaqiruvchi null bo‘lmagan `note` NUL bilan tugaydigan C satri ekanini kafolatlaydi.
        let note = if row.note.is_null() {
            ""
        } else {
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
    let rgb = yk_desktop_ui::popup_frame(&items, sel, scale);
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
    bits: u8,
    scale: u8,
    out: *mut u8,
    len: usize,
) {
    let data = yk_desktop_ui::desktop_journey(page, tick, bits, scale);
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
                1,
                tab_buf.as_mut_ptr(),
                tab_buf.len(),
            ));
            assert!(yk_popup_frame(
                ptrs.as_ptr(),
                ptrs.len(),
                0,
                1,
                enter_buf.as_mut_ptr(),
                enter_buf.len(),
            ));
            assert!(!yk_popup_frame(
                std::ptr::null(),
                1,
                -1,
                1,
                tab_buf.as_mut_ptr(),
                tab_buf.len(),
            ));
        }
        assert_ne!(tab_buf, enter_buf);
    }

    #[test]
    fn render_settings_ffi_draws_all_four_tabs() {
        let label = CString::new("Klaviatura").unwrap();
        let note = CString::new("Barcha ilovalarda yoqiş").unwrap();
        let rows = [CSettingsRow {
            label: label.as_ptr(),
            note: note.as_ptr(),
            checked: true,
        }];
        let expected_len = 660 * 396 * 3;
        let mut frames = Vec::new();
        for screen in 0..4u8 {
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
