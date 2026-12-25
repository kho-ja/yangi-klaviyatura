//! Linux daemon: `evdev` + `uinput` orqali yangi o'zbek alifbosiga konvertatsiya.
//!
//! Wayland va X11 da bir xil ishlaydi.
//! Dizayn qarori: `docs/adr/0001-daemon-instead-of-native-os-layout.md`.

#[cfg(any(test, target_os = "linux"))]
use yangi_klaviyatura_daemon_common::completion;
#[cfg(any(test, target_os = "linux"))]
mod desktop;
mod keymap;
#[cfg(target_os = "linux")]
mod panel;
#[cfg(target_os = "linux")]
mod uinput_loop;

use yangi_klaviyatura_daemon_common::cli;

/// GTK yordamçisi bilan faqat tayyor takliflar va sozlama bayroqlari almaşiladi.
fn frames() -> std::io::Result<()> {
    use std::io::{BufRead, Write};
    let mut output = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        let mut fields = line.split_whitespace();
        let kind = fields.next();
        let Some(scale @ 1..=4) = fields.next().and_then(|v| v.parse::<u8>().ok()) else {
            break;
        };
        let Some(value) = fields.next().and_then(|v| v.parse::<u8>().ok()) else {
            break;
        };
        let data = match kind {
            Some("journey") => {
                let Some(page) = fields.next().and_then(|v| v.parse::<u8>().ok()) else {
                    break;
                };
                let Some(tick) = fields.next().and_then(|v| v.parse::<u32>().ok()) else {
                    break;
                };
                yk_desktop_ui::desktop_journey(page, tick, value, scale)
            }
            Some("popup") => {
                let words: Vec<_> = fields.take(5).collect();
                yk_desktop_ui::popup_frame(&words, Some(value.into()), scale)
            }
            _ => break,
        };
        output.write_all(&(data.len() as u32).to_le_bytes())?;
        output.write_all(&data)?;
        output.flush()?;
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--desktop-frames") {
        if let Err(e) = frames() {
            eprintln!("Slint: {e}");
        }
        return;
    }
    if args.get(1).map(String::as_str) == Some("--settings-frame") {
        use std::io::Write;
        if let [_, _, bits, scale] = args.as_slice() {
            if let (Ok(bits), Ok(scale)) = (bits.parse::<u8>(), scale.parse::<u8>()) {
                let frame = yk_desktop_ui::settings_frame(bits, scale, env!("CARGO_PKG_VERSION"));
                let _ = std::io::stdout().write_all(&frame);
            }
        }
        return;
    }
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
        let dictionary = completion::Dictionary::load(&cfg.lexicon_path)
            .map_err(|e| eprintln!("Takliflar yuklanmadi: {e}"))
            .ok();
        let state = cli::init_daemon_state(
            "Linux daemon (evdev+uinput)",
            "Ctrl+Alt+Y / Ctrl+Alt+L",
            cfg,
        );
        uinput_loop::run(state, dictionary);
    }

    #[cfg(not(target_os = "linux"))]
    {
        eprintln!("yangi-klaviyatura-linux faqat Linux'da ishlaydi (--selftest bundan mustasno).");
        std::process::exit(1);
    }
}
