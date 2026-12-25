#![cfg_attr(feature = "desktop", windows_subsystem = "windows")]
//! Windows daemon: pastki darajali keyboard hook (`WH_KEYBOARD_LL`) orqali
//! konvertatsiya.
//!
//! Ikki qatlam:
//! - **Aniq qoidalar** — `o'` → `ö`, `g'` → `ğ` (darhol, kechikishsiz).
//! - **Model** — so'z chegarasida: tashlab yozilgan tutuq belgisini
//!   tiklash va `sh`/`ch` → `ş`/`ç`.
//!
//! Dizayn qarorlari: docs/adr/0001-daemon-instead-of-native-os-layout.md
//!
//! Xavfsizlik qatlamlari:
//! - O'zimiz yuborga injected eventlarni filtrlaymiz (recursiya uchun)
//! - Ctrl/Alt bosilgan holatda konvertatsiya qilmaymiz (dastur shortcutlari buzilmasin)
//! - Elevated (admin) oynalarga yuborish saklansa — asl tugma o'tib ketadi

mod caret;
use yangi_klaviyatura_daemon_common::completion;
#[cfg(feature = "desktop")]
mod desktop_settings;
#[cfg(feature = "desktop")]
mod exceptions;
mod guard;
mod hook;
mod indicator;
mod inject;
mod layout;
mod panel;
mod popup;
#[cfg(feature = "desktop")]
mod preferences;
mod tray;
#[cfg(feature = "desktop")]
mod welcome;

use yangi_klaviyatura_daemon_common::{action, cli};

#[cfg(feature = "desktop")]
static MODEL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
#[cfg(feature = "desktop")]
fn model_available() -> bool {
    MODEL.get().copied().unwrap_or(true)
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if cli::maybe_print_passport(&args, env!("CARGO_PKG_VERSION"), env!("CARGO_PKG_LICENSE")) {
        return;
    }

    let mut cfg = cli::load_launch_config(&args);
    if cli::maybe_run_selftest(&args, &mut cfg) {
        return;
    }

    // Yakka nusxa nazorati: ikki daemon bir vaqtda ishlasa, ular bir-birining
    // yuborgan belgilarini ko'rmaydi (LLKHF_INJECTED filtri) va engine holati
    // ekrandan ajraladi — matn buziladi.
    if !guard::acquire_single_instance() {
        eprintln!("[yangi-klaviyatura] daemon allaqachon ishlayapti (yakka nusxa nazorati).");
        std::process::exit(1);
    }

    if cfg!(feature = "desktop") {
        popup::init(&cfg.lexicon_path);
    }
    #[cfg(feature = "desktop")]
    let _ = MODEL.set(cfg.has_model);
    let debug = cfg.debug;
    let state = cli::init_daemon_state("Windows daemon", "Ctrl+Alt+Y", cfg);
    #[cfg(feature = "desktop")]
    let state = desktop_settings::restore(state);
    if debug {
        println!("[yangi-klaviyatura] Diagnostika yoqilgan. Matn va tugmalar yozilmaydi.");
    }
    hook::run(state); // bloklaydi (message loop)
}
