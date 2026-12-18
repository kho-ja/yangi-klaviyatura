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

mod guard;
mod hook;
mod inject;
mod layout;
mod tray;

use yangi_klaviyatura_daemon_common::{action, cli};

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

    let debug = cfg.debug;
    let state = cli::init_daemon_state("Windows daemon", "Ctrl+Alt+Y", cfg);
    if debug {
        hook::set_debug(true);
        println!("[yangi-klaviyatura] DEBUG yoqilgan — har bir belgi loglanadi");
    }
    hook::run(state); // bloklaydi (message loop)
}
