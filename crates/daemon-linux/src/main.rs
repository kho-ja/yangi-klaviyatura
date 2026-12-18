//! Linux daemon: `evdev` + `uinput` orqali yangi o'zbek alifbosiga konvertatsiya.
//!
//! Wayland va X11 da bir xil ishlaydi.
//! Dizayn qarori: `docs/adr/0001-daemon-instead-of-native-os-layout.md`.

mod keymap;
#[cfg(target_os = "linux")]
mod uinput_loop;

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

    #[cfg(target_os = "linux")]
    {
        let Some(_guard) = yangi_klaviyatura_daemon_common::instance::start() else {
            return;
        };
        let cfg = cli::load_launch_config(&args);
        let debug = cfg.debug;
        let state = cli::init_daemon_state("Linux daemon (evdev+uinput)", "Ctrl+Alt+Y", cfg);
        if debug {
            uinput_loop::set_debug(true);
            println!("[yangi-klaviyatura] DEBUG yoqilgan — har bir belgi loglanadi");
        }
        uinput_loop::run(state);
    }

    #[cfg(not(target_os = "linux"))]
    {
        eprintln!("yangi-klaviyatura-linux faqat Linux'da ishlaydi (--selftest bundan mustasno).");
        std::process::exit(1);
    }
}
