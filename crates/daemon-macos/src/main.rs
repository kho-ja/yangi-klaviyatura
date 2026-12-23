//! macOS daemon: `CGEventTap` orqali yangi o'zbek alifbosiga konvertatsiya.
//!
//! Dizayn qarori: `docs/adr/0001-daemon-instead-of-native-os-layout.md`.

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
mod keymap;
#[cfg(any(target_os = "macos", test))]
mod events;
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
            return;
        };
        let cfg = cli::load_launch_config(&args);
        let debug = cfg.debug;
        let state = cli::init_daemon_state("macOS daemon (CGEventTap)", "Ctrl+Option+Y", cfg);
        if debug {
            tap::set_debug(true);
            println!("[yangi-klaviyatura] DEBUG yoqilgan — har bir belgi loglanadi");
        }
        tap::run(state);
    }

    #[cfg(not(target_os = "macos"))]
    {
        eprintln!("yangi-klaviyatura-macos faqat macOS'da ishlaydi (--selftest bundan mustasno).");
        std::process::exit(1);
    }
}
