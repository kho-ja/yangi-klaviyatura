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

/// AppKit ajratgan RGB xotiraga bitta kadr yozadi.
///
/// # Safety
/// `out` kamida `len` bayt yoziladigan xotira bo‘lishi kerak.
#[cfg(target_os = "macos")]
#[no_mangle]
pub unsafe extern "C" fn yk_settings_frame(bits: u8, scale: u8, out: *mut u8, len: usize) {
    let data = yk_desktop_ui::settings_frame(bits, scale, env!("CARGO_PKG_VERSION"));
    if !out.is_null() && data.len() == len {
        // SAFETY: AppKit buferi chaqiruv davomida tirik va uzunligi tekshirildi.
        unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), out, len) };
    }
}

/// AppKit takliflar uchun ajratgan RGB buferini to‘ldiradi.
///
/// # Safety
/// `text` NUL bilan tugaydi, `out` kamida `len` bayt yoziladigan xotira.
#[cfg(target_os = "macos")]
#[no_mangle]
pub unsafe extern "C" fn yk_popup_frame(
    text: *const std::ffi::c_char,
    scale: u8,
    out: *mut u8,
    len: usize,
) -> bool {
    if text.is_null() || out.is_null() {
        return false;
    }
    // SAFETY: NSString chaqiruv oxirigacha saqlanadi.
    let Ok(value) = unsafe { std::ffi::CStr::from_ptr(text) }.to_str() else {
        return false;
    };
    let mut selected = None;
    let words: Vec<_> = value
        .split("     ")
        .enumerate()
        .map(|(i, w)| {
            if let Some(word) = w.strip_prefix("▶ ") {
                selected = Some(i);
                word
            } else {
                w
            }
        })
        .collect();
    let rgb = yk_desktop_ui::popup_frame(&words, selected, scale);
    if rgb.len() != len {
        return false;
    }
    // SAFETY: AppKit ajratgan bufer uzunligi tekshirildi.
    unsafe { std::ptr::copy_nonoverlapping(rgb.as_ptr(), out, len) };
    true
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

/// Windows bilan bir xil tartibdagi menyu belgilari dastur bilan birga yiğiladi.
#[cfg(target_os = "macos")]
#[no_mangle]
pub extern "C" fn yk_icon(index: usize, install: extern "C" fn(*const u8, usize)) {
    const ICONS: [&[u8]; 6] = [
        include_bytes!("../../daemon-windows/active.ico"),
        include_bytes!("../../daemon-windows/off.ico"),
        include_bytes!("../../daemon-windows/old.ico"),
        include_bytes!("../../daemon-windows/exception.ico"),
        include_bytes!("../../daemon-windows/unavailable.ico"),
        include_bytes!("../../daemon-windows/error.ico"),
    ];
    if let Some(data) = ICONS.get(index) {
        install(data.as_ptr(), data.len());
    }
}
