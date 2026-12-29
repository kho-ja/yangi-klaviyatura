//! Linux daemon: `evdev` + `uinput` orqali yangi o'zbek alifbosiga konvertatsiya.
//!
//! Wayland va X11 da bir xil ishlaydi.
//! Dizayn qarori: `docs/adr/0001-daemon-instead-of-native-os-layout.md`.

use yangi_klaviyatura_daemon_common::action::{Action, KeyEvent};
use yangi_klaviyatura_daemon_common::cli;
use yangi_klaviyatura_daemon_common::completion;

mod desktop;
mod keymap;
mod panel;
mod settings;
#[cfg(target_os = "linux")]
mod uinput_loop;

use desktop::Desktop;
use keymap::{
    char_to_evdev_stroke, evdev_code_to_char, key_event_vk, plan_injection, Injection, Modifiers,
    KEY_BACKSPACE, KEY_CAPSLOCK, KEY_DELETE, KEY_DOWN, KEY_END, KEY_ENTER, KEY_ESC, KEY_HOME,
    KEY_KPENTER, KEY_LEFT, KEY_LEFTALT, KEY_LEFTCTRL, KEY_LEFTSHIFT, KEY_PAGEDOWN, KEY_PAGEUP,
    KEY_RIGHT, KEY_SPACE, KEY_TAB, KEY_UP,
};
use settings::DesktopPrefs;

/// RGB888 buferini GTK/Cairo uchun tayyor RGBA8888 (alpha = 255) ko'rinishiga o'tkazadi.
fn rgb_to_rgba(rgb: &[u8]) -> Vec<u8> {
    let mut rgba = Vec::with_capacity((rgb.len() / 3) * 4);
    for px in rgb.as_chunks::<3>().0 {
        rgba.extend_from_slice(&[px[0], px[1], px[2], 255]);
    }
    rgba
}

fn clamp_scale(scale: f32) -> u8 {
    if !scale.is_finite() {
        return 1;
    }
    scale.round().clamp(1.0, 4.0) as u8
}

/// `--desktop-frames` protokolining bitta qatorini qayta ishlab `(width, height, rgba)` qaytaradi.
///
/// Qo'llab-quvvatlanadigan buyruqlar:
/// - `journey <page:u8> <phase:f32> <flags:u16> <last_toggle:i8> <scale:f32>`
/// - `popup <selected:i8> <strip:u8> <scale:f32> <word1>\t<word2>...`
/// - `tray <flags:u16> <hover:i8> <scale:f32>[\t<app_name>]`
/// - `settings <tab:u8> <flags:u16> <hover:i8> <page:u16> <scale:f32>[\t<fallback>\t<app_payload>]`
/// - `release-intro`
pub(crate) fn handle_frame_command(line: &str) -> Option<(u32, u32, Vec<u8>)> {
    let trimmed = line.trim_end_matches(['\r', '\n']);
    if trimmed == "release-intro" {
        yk_desktop_ui::release_intro();
        return Some((0, 0, Vec::new()));
    }

    if let Some(rest) = trimmed.strip_prefix("journey ") {
        let mut fields = rest.split_whitespace();
        let page: u8 = fields.next()?.parse().ok()?;
        let phase: f32 = fields.next()?.parse().ok()?;
        let flags: u16 = fields.next()?.parse().ok()?;
        let last_toggle: i8 = fields.next()?.parse().ok()?;
        let scale_f: f32 = fields.next()?.parse().ok()?;
        let scale = clamp_scale(scale_f);
        let tick = if phase <= 1.0 {
            (phase.clamp(0.0, 1.0) * 2000.0).round() as u32
        } else {
            phase.clamp(0.0, 60000.0).round() as u32
        };
        let state = yk_desktop_ui::JourneyState {
            page,
            tick,
            power: flags & (1 << 0) != 0,
            old: flags & (1 << 1) != 0,
            suggest: flags & (1 << 2) != 0,
            sound: flags & (1 << 4) == 0,
            motion: flags & (1 << 5) == 0,
            indicator: flags & (1 << 6) != 0,
            autostart: flags & (1 << 8) != 0,
            has_dictionary: flags & (1 << 9) == 0,
            unavailable: false,
            last_toggle: u8::try_from(last_toggle).ok(),
        };
        let rgb = yk_desktop_ui::render_journey_for_os(
            &state,
            yk_desktop_ui::TargetOs::Linux,
            scale,
        );
        let s = u32::from(scale);
        return Some((800 * s, 520 * s, rgb_to_rgba(&rgb)));
    }

    if let Some(rest) = trimmed.strip_prefix("popup ") {
        let mut parts = rest.splitn(4, ' ');
        let selected_i8: i8 = parts.next()?.parse().ok()?;
        let strip_u8: u8 = parts.next()?.parse().ok()?;
        let scale_f: f32 = parts.next()?.parse().ok()?;
        let scale = clamp_scale(scale_f);
        let tail = parts.next().unwrap_or("");
        let words: Vec<&str> = if tail.is_empty() {
            Vec::new()
        } else {
            tail.split('\t').filter(|w| !w.is_empty()).take(5).collect()
        };
        let selected = usize::try_from(selected_i8).ok();
        let strip = strip_u8 != 0;
        let rgb = yk_desktop_ui::popup_frame(&words, selected, strip, scale);
        let rows = words.len().min(5) as u32;
        let (lw, lh) = if strip {
            (10 + 180 * rows, 48)
        } else {
            (282, 10 + 38 * rows)
        };
        let s = u32::from(scale);
        return Some((lw * s, lh * s, rgb_to_rgba(&rgb)));
    }

    if let Some(rest) = trimmed.strip_prefix("tray ") {
        let (head, _app_name) = rest.split_once('\t').unwrap_or((rest, ""));
        let mut fields = head.split_whitespace();
        let flags: u16 = fields.next()?.parse().ok()?;
        let hover: i8 = fields.next()?.parse().ok()?;
        let scale_f: f32 = fields.next()?.parse().ok()?;
        let scale = clamp_scale(scale_f);
        let view = yk_desktop_ui::TrayMenuView {
            hover: i32::from(hover),
            power: flags & (1 << 0) != 0,
            suggest: flags & (1 << 2) != 0,
            excluded: flags & (1 << 3) != 0,
            has_dictionary: flags & (1 << 5) == 0,
            unavailable: false,
        };
        let rgb = yk_desktop_ui::render_tray_menu(&view, scale);
        let s = u32::from(scale);
        return Some((306 * s, 266 * s, rgb_to_rgba(&rgb)));
    }

    if let Some(rest) = trimmed.strip_prefix("settings ") {
        let mut tab_parts = rest.splitn(3, '\t');
        let head = tab_parts.next()?;
        let fallback = tab_parts.next().unwrap_or("");
        let app_payload = tab_parts.next().unwrap_or("");

        let mut fields = head.split_whitespace();
        let tab: u8 = fields.next()?.parse().ok()?;
        let flags: u16 = fields.next()?.parse().ok()?;
        let hover: i8 = fields.next()?.parse().ok()?;
        let page: u16 = fields.next()?.parse().ok()?;
        let scale_f: f32 = fields.next()?.parse().ok()?;
        let scale = clamp_scale(scale_f);

        let active = flags & (1 << 0) != 0;
        let old = flags & (1 << 1) != 0;
        let suggest = flags & (1 << 2) != 0;
        let model = flags & (1 << 3) != 0;
        let indicator = flags & (1 << 4) != 0;
        let autostart = flags & (1 << 5) != 0;
        let auto_capitalize = flags & (1 << 6) != 0;
        let has_model = flags & (1 << 7) == 0;
        let has_dictionary = flags & (1 << 8) == 0;
        let excluded = flags & (1 << 9) != 0;

        let fallback_note = if fallback.trim().is_empty() {
            "Sozlanmagan (settings.txt)"
        } else {
            fallback.trim()
        };
        let version_note = format!("Linux uçun · {}", env!("CARGO_PKG_VERSION"));

        // `Ilovalar` bo'limi uchun dinamik qatorlarni tayyorlaymiz.
        let parsed_apps: Vec<(&str, &str, bool)> = app_payload
            .split(';')
            .filter(|entry| !entry.is_empty())
            .filter_map(|entry| {
                let mut parts = entry.splitn(3, '|');
                let name = parts.next()?.trim();
                let id = parts.next()?.trim();
                let on = parts.next().unwrap_or("1").trim() != "0";
                (!name.is_empty()).then_some((name, id, on))
            })
            .collect();

        let owned_rows: Vec<yk_desktop_ui::SettingsRow<'_>> = match tab.min(4) {
            0 => vec![
                yk_desktop_ui::SettingsRow {
                    label: "Klaviatura",
                    note: "Barça ilovalarda klaviaturani yoqiş",
                    checked: active,
                },
                yk_desktop_ui::SettingsRow {
                    label: "Eski yozuv",
                    note: "Oʻ va Gʻ bilan yoziş",
                    checked: old,
                },
                yk_desktop_ui::SettingsRow {
                    label: "Ekran indikatori",
                    note: "Holatni 800 ms körsatiş",
                    checked: indicator,
                },
                yk_desktop_ui::SettingsRow {
                    label: "Linux bilan işga tuşiriş",
                    note: "Hisobga kirganingizda avtomatik yoqiladi",
                    checked: autostart,
                },
            ],
            1 => vec![
                yk_desktop_ui::SettingsRow {
                    label: "Söz takliflari",
                    note: if has_dictionary {
                        "Yozayotganda luğatdan söz taklif qiliş"
                    } else {
                        "Luğat yuklanmadi"
                    },
                    checked: has_dictionary && suggest,
                },
                yk_desktop_ui::SettingsRow {
                    label: "Aqlli model",
                    note: if has_model {
                        "Söz tanlaşda kontekstni hisobga oliş"
                    } else {
                        "Model yuklanmadi"
                    },
                    checked: has_model && model,
                },
                yk_desktop_ui::SettingsRow {
                    label: "Gap boşida katta harf",
                    note: "Nuqtadan keyin birinçi harfni kattalaştiriş",
                    checked: auto_capitalize,
                },
                yk_desktop_ui::SettingsRow {
                    label: "Zaxira tugmalar",
                    note: fallback_note,
                    checked: false,
                },
            ],
            2 => {
                if parsed_apps.is_empty() {
                    vec![yk_desktop_ui::SettingsRow {
                        label: "Oçiq ilova topilmadi",
                        note: "Ilovalarni köriş uçun röyxatni yangilang",
                        checked: false,
                    }]
                } else {
                    let slice = if parsed_apps.len() > 3 {
                        let start = usize::from(page) * 3;
                        parsed_apps.get(start..).unwrap_or(&[])
                    } else {
                        &parsed_apps[..]
                    };
                    slice
                        .iter()
                        .take(3)
                        .map(|&(name, id, on)| yk_desktop_ui::SettingsRow {
                            label: name,
                            note: id,
                            checked: on,
                        })
                        .collect()
                }
            }
            3 => vec![
                yk_desktop_ui::SettingsRow {
                    label: "Oflayn işlaydi",
                    note: "Heç qanday matn serverga yuborilmaydi",
                    checked: false,
                },
                yk_desktop_ui::SettingsRow {
                    label: "Parol maydonlari himoyasi",
                    note: "Parol kiritişda konvertatsiya avtomatik töxtaydi",
                    checked: false,
                },
                yk_desktop_ui::SettingsRow {
                    label: "Telemetriya yöq",
                    note: "Sozlamalar faqat şaxsiy kompyuteringizda saqlanadi",
                    checked: false,
                },
            ],
            _ => vec![
                yk_desktop_ui::SettingsRow {
                    label: "Yangi Klaviyatura",
                    note: &version_note,
                    checked: false,
                },
                yk_desktop_ui::SettingsRow {
                    label: "Taklifni tanlaş",
                    note: "↑ ↓ tanlaş · Tab qabul qiliş · Esc yopiş",
                    checked: false,
                },
                yk_desktop_ui::SettingsRow {
                    label: "Taniştiruvni qayta oçiş  ›",
                    note: "Birinçi söz oynasini yana köriş",
                    checked: false,
                },
            ],
        };

        let view = yk_desktop_ui::SettingsView {
            screen: tab.min(4),
            hover: i32::from(hover),
            power: active,
            excluded,
            unavailable: false,
            version: env!("CARGO_PKG_VERSION"),
            rows: &owned_rows,
        };
        let rgb =
            yk_desktop_ui::render_settings_for_os(&view, yk_desktop_ui::TargetOs::Linux, scale);
        let s = u32::from(scale);
        return Some((
            yk_desktop_ui::SETTINGS_WIDTH as u32 * s,
            yk_desktop_ui::SETTINGS_HEIGHT as u32 * s,
            rgb_to_rgba(&rgb),
        ));
    }

    None
}

/// GTK yordamchisi bilan faqat tayyor kadrlar almashiladi (`<w> <h> <len>\n` + RGBA8888).
fn frames() -> std::io::Result<()> {
    use std::io::{BufRead, Write};
    let mut output = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let Some((w, h, rgba)) = handle_frame_command(&line) else {
            break;
        };
        writeln!(output, "{w} {h} {}", rgba.len())?;
        if !rgba.is_empty() {
            output.write_all(&rgba)?;
        }
        output.flush()?;
    }
    Ok(())
}

/// `--simulate` natijasi: ekrandagi yakuniy matn, kiritish qadamlari va popup holati.
#[derive(Debug)]
pub(crate) struct SimulationResult {
    pub text: String,
    pub steps: Vec<Injection>,
    pub popup_words: Vec<String>,
    pub popup_selected: i8,
    pub active: bool,
    pub old: bool,
    pub suggest: bool,
}

fn apply_injection_to_screen(screen: &mut String, step: Injection, caps_lock: bool) {
    match step {
        Injection::Delete => {
            screen.pop();
        }
        Injection::Pause(_) => {}
        Injection::Key(code, shift) => {
            if let Some(ch) = evdev_code_to_char(code, shift, caps_lock) {
                screen.push(ch);
            }
        }
        Injection::UnicodeHex(ch) => {
            screen.push(ch);
        }
    }
}

fn parse_named_key(name: &str) -> Option<(u16, bool)> {
    match name {
        "Space" => Some((KEY_SPACE, false)),
        "Tab" => Some((KEY_TAB, false)),
        "Enter" | "Return" => Some((KEY_ENTER, false)),
        "KPEnter" => Some((KEY_KPENTER, false)),
        "Esc" | "Escape" => Some((KEY_ESC, false)),
        "Backspace" | "Back" => Some((KEY_BACKSPACE, false)),
        "Delete" | "Del" => Some((KEY_DELETE, false)),
        "Up" => Some((KEY_UP, false)),
        "Down" => Some((KEY_DOWN, false)),
        "Left" => Some((KEY_LEFT, false)),
        "Right" => Some((KEY_RIGHT, false)),
        "Home" => Some((KEY_HOME, false)),
        "End" => Some((KEY_END, false)),
        "PageUp" => Some((KEY_PAGEUP, false)),
        "PageDown" => Some((KEY_PAGEDOWN, false)),
        "CapsLock" => Some((KEY_CAPSLOCK, false)),
        _ => {
            let mut chars = name.chars();
            let ch = chars.next()?;
            if chars.next().is_none() {
                char_to_evdev_stroke(ch)
            } else {
                None
            }
        }
    }
}

/// Tugma tokenlari ketma-ketligini `Modifiers` → `Desktop` → `plan_injection` orqali simulyatsiya qiladi.
pub(crate) fn simulate_tokens(tokens: &[&str], desktop: &mut Desktop) -> SimulationResult {
    let mut mods = Modifiers::default();
    let mut screen = String::new();
    let mut all_steps = Vec::new();

    for &token in tokens {
        if token == "Shown" {
            desktop.mark_shown(desktop.revision);
            continue;
        }
        if let Some(idx) = token.strip_prefix("Click:").and_then(|s| s.parse::<usize>().ok()) {
            if let Some(outputs) = desktop.accept_visible(desktop.revision, idx) {
                let steps = plan_injection(&outputs, mods.caps_lock());
                for &step in &steps {
                    apply_injection_to_screen(&mut screen, step, mods.caps_lock());
                }
                all_steps.extend(steps);
            }
            continue;
        }
        if let Some(app_id) = token.strip_prefix("App:") {
            desktop.focus_changed(app_id);
            continue;
        }
        if let Some(app_id) = token.strip_prefix("Exclude:") {
            desktop.toggle_exception(app_id);
            continue;
        }
        if token == "CapsLock" {
            mods.update(KEY_CAPSLOCK, 1);
            mods.update(KEY_CAPSLOCK, 0);
            continue;
        }

        let mut want_ctrl = false;
        let mut want_alt = false;
        let mut want_shift = false;
        let mut key_part = token;
        if token.contains('+') && token.len() > 1 {
            let parts: Vec<&str> = token.split('+').collect();
            if let Some((&last, mods_slice)) = parts.split_last() {
                key_part = last;
                for &m in mods_slice {
                    match m {
                        "Ctrl" | "Control" => want_ctrl = true,
                        "Alt" | "LAlt" => want_alt = true,
                        "Shift" => want_shift = true,
                        _ => {}
                    }
                }
            }
        }

        let Some((code, char_shift)) = parse_named_key(key_part) else {
            continue;
        };
        // `Ctrl+Alt+L` / `Ctrl+Alt+Y` yozuvida katta harf Shift degani emas; Shift faqat
        // `Shift+...` bilan yoki oddiy katta harf tokenida (`O`, `G`) faollashadi.
        let shift_down = want_shift || (!want_ctrl && !want_alt && char_shift);

        if want_ctrl {
            mods.update(KEY_LEFTCTRL, 1);
        }
        if want_alt {
            mods.update(KEY_LEFTALT, 1);
        }
        if shift_down {
            mods.update(KEY_LEFTSHIFT, 1);
        }

        if let Some(cmd) = mods.shortcut(code, 1) {
            desktop.command(cmd);
            mods.swallow(code);
            let _ = mods.should_swallow(code, 0);
        } else {
            let ch = if !mods.ctrl() && !mods.alt() {
                evdev_code_to_char(code, mods.shift(), mods.caps_lock())
            } else {
                None
            };
            let vk = key_event_vk(code, ch);
            let event = KeyEvent {
                vk,
                down: true,
                injected: false,
                ctrl: mods.ctrl(),
                alt: mods.alt(),
                shift: mods.shift(),
                ch,
            };
            let allowed = !desktop.is_excluded();
            match desktop.press(code, event, allowed) {
                Action::PassThrough | Action::Ignore => {
                    if code == KEY_BACKSPACE {
                        screen.pop();
                    } else if let Some(c) = ch {
                        screen.push(c);
                    }
                }
                Action::Execute(outputs) => {
                    mods.swallow(code);
                    let steps = plan_injection(&outputs, mods.caps_lock());
                    for &step in &steps {
                        apply_injection_to_screen(&mut screen, step, mods.caps_lock());
                    }
                    all_steps.extend(steps);
                    let _ = mods.should_swallow(code, 0);
                }
            }
        }

        if shift_down {
            mods.update(KEY_LEFTSHIFT, 0);
        }
        if want_alt {
            mods.update(KEY_LEFTALT, 0);
        }
        if want_ctrl {
            mods.update(KEY_LEFTCTRL, 0);
        }
    }

    let (page, rel) = desktop.visible_page();
    SimulationResult {
        text: screen,
        steps: all_steps,
        popup_words: page.to_vec(),
        popup_selected: rel.and_then(|i| i8::try_from(i).ok()).unwrap_or(-1),
        active: desktop.state.enabled,
        old: desktop.old,
        suggest: desktop.suggest,
    }
}

fn run_simulate(args: &[String]) {
    let Some(pos) = args.iter().position(|a| a == "--simulate") else {
        return;
    };
    let raw_tokens: Vec<String> = args[pos + 1..]
        .iter()
        .take_while(|a| !a.starts_with("--"))
        .flat_map(|arg| arg.split_whitespace().map(str::to_owned))
        .collect();
    let cfg = cli::load_launch_config(args);
    let has_model = cfg.has_model;
    let dictionary = completion::Dictionary::load(&cfg.lexicon_path).ok();
    let common_settings = yangi_klaviyatura_daemon_common::settings::Settings::load();
    let fallback_summary =
        yangi_klaviyatura_daemon_common::settings::format_fallback_keys(&common_settings.fallback_keys);
    let mut state = yangi_klaviyatura_daemon_common::action::DaemonState::with_engine(cfg.engine);
    state
        .engine
        .set_auto_capitalize(common_settings.auto_capitalize);
    state.set_fallback_keys(common_settings.fallback_keys);

    let mut desktop = Desktop::new(
        state,
        dictionary,
        DesktopPrefs::default(),
        has_model,
        common_settings.auto_capitalize,
        fallback_summary,
    );
    let token_refs: Vec<&str> = raw_tokens.iter().map(String::as_str).collect();
    let res = simulate_tokens(&token_refs, &mut desktop);

    println!("matn: {}", res.text);
    println!(
        "holat: active={} old={} suggest={}",
        res.active, res.old, res.suggest
    );
    println!(
        "popup: selected={} words={:?}",
        res.popup_selected, res.popup_words
    );
    println!("qadamlar ({}): {:?}", res.steps.len(), res.steps);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--settings-layout") {
        println!("{}", panel::settings_layout());
        return;
    }
    if args.get(1).map(String::as_str) == Some("--desktop-frames") {
        if let Err(e) = frames() {
            eprintln!("Slint: {e}");
        }
        return;
    }
    if cli::maybe_print_passport(&args, env!("CARGO_PKG_VERSION"), env!("CARGO_PKG_LICENSE")) {
        return;
    }
    if args.iter().any(|a| a == "--simulate") {
        run_simulate(&args);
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
            eprintln!("[yangi-klaviyatura] boshqa nusxa allaqachon ishlamoqda.");
            return;
        };
        let headless = args.iter().any(|a| a == "--headless");
        let cfg = cli::load_launch_config(&args);
        let has_model = cfg.has_model;
        let dictionary = completion::Dictionary::load(&cfg.lexicon_path)
            .map_err(|e| eprintln!("Takliflar yuklanmadi: {e}"))
            .ok();
        let has_dictionary = dictionary.is_some();
        if cfg.debug {
            eprintln!(
                "[yangi-klaviyatura] debug: data={}, model={} (yuklandi={}), lug'at={} (takliflar={}), headless={}",
                cfg.data_dir.display(),
                cfg.model_path.display(),
                has_model,
                cfg.lexicon_path.display(),
                has_dictionary,
                headless,
            );
        }
        let common_settings = yangi_klaviyatura_daemon_common::settings::Settings::load();
        let auto_capitalize = common_settings.auto_capitalize;
        let fallback_summary =
            yangi_klaviyatura_daemon_common::settings::format_fallback_keys(
                &common_settings.fallback_keys,
            );
        let state = cli::init_daemon_state(
            "Linux daemon (evdev+uinput)",
            "Ctrl+Alt+Y / Ctrl+Alt+L",
            cfg,
        );
        let code = uinput_loop::run(
            state,
            dictionary,
            has_model,
            auto_capitalize,
            fallback_summary,
            headless,
        );
        if code != 0 {
            std::process::exit(code);
        }
    }

    #[cfg(not(target_os = "linux"))]
    {
        eprintln!(
            "yangi-klaviyatura-linux faqat Linux'da ishlaydi (--selftest, --simulate, --settings-layout va --desktop-frames bundan mustasno)."
        );
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yangi_klaviyatura_daemon_common::action::DaemonState;

    #[test]
    fn desktop_frames_renders_all_surfaces_as_rgba8888() {
        // Tray popover (306 x 266)
        let (tw, th, t_rgba) = handle_frame_command("tray 5 -1 1").unwrap();
        assert_eq!((tw, th), (306, 266));
        assert_eq!(t_rgba.len(), (tw * th * 4) as usize);
        assert!(t_rgba.iter().any(|&b| b != 0 && b != 255));

        let (_, _, t_hover) = handle_frame_command("tray 5 0 1\tTerminal").unwrap();
        assert_ne!(t_rgba, t_hover);

        // Barcha 5 ta sozlamalar bo'limi (660 x 396)
        let mut tab_frames = Vec::new();
        for tab in 0..5 {
            let cmd = format!(
                "settings {tab} 31 -1 0 1\tShift+X → ş, Shift+V → ç\tTerminal|org.gnome.Terminal|1;Firefox|firefox|0"
            );
            let (sw, sh, s_rgba) = handle_frame_command(&cmd).unwrap();
            assert_eq!((sw, sh), (660, 396));
            assert_eq!(s_rgba.len(), (sw * sh * 4) as usize);
            tab_frames.push(s_rgba);
        }
        assert_ne!(tab_frames[0], tab_frames[1]);
        assert_ne!(tab_frames[1], tab_frames[2]);
        assert_ne!(tab_frames[2], tab_frames[3]);
        assert_ne!(tab_frames[3], tab_frames[4]);

        // Welcome / Journey (800 x 520, Linux OS-aware)
        let (jw, jh, j0) = handle_frame_command("journey 3 1.0 325 2 1").unwrap();
        assert_eq!((jw, jh), (800, 520));
        assert_eq!(j0.len(), (jw * jh * 4) as usize);
        let (_, _, j1) = handle_frame_command("journey 3 1.0 325 0 1").unwrap();
        assert_ne!(j0, j1);

        // Popup: Tab belgisi (-1) vs Enter belgisi (0) va strip rejimi
        let (pw, ph, p_tab) = handle_frame_command("popup -1 0 1 özbek\tözbekiston").unwrap();
        assert_eq!((pw, ph), (282, 86));
        assert_eq!(p_tab.len(), (pw * ph * 4) as usize);
        let (_, _, p_enter) = handle_frame_command("popup 0 0 1 özbek\tözbekiston").unwrap();
        assert_ne!(p_tab, p_enter);

        let (sw, sh, p_strip) = handle_frame_command("popup 1 1 1 özbek\tözbekiston").unwrap();
        assert_eq!((sw, sh), (370, 48));
        assert_eq!(p_strip.len(), (sw * sh * 4) as usize);

        // release-intro
        assert_eq!(handle_frame_command("release-intro"), Some((0, 0, vec![])));
    }

    #[test]
    fn simulate_handles_conversion_hotkeys_and_exceptions() {
        let mut d = Desktop::new(
            DaemonState::new(),
            None,
            DesktopPrefs::default(),
            false,
            false,
            String::new(),
        );
        // "g'isht " -> "ğişt ", Ctrl+Alt+L -> eski yozuv, "o'zbek " -> "o'zbek "
        let res = simulate_tokens(
            &[
                "g", "'", "i", "s", "h", "t", "Space", "Ctrl+Alt+L", "o", "'", "z", "b", "e", "k",
                "Space",
            ],
            &mut d,
        );
        assert_eq!(res.text, "ğisht o'zbek ");
        assert!(res.active);
        assert!(res.old);
        assert!(res.steps.contains(&Injection::UnicodeHex('ğ')));
        assert!(res.steps.contains(&Injection::Delete));

        // Ctrl+Alt+Y -> o'chiriladi
        let res_off = simulate_tokens(&["Ctrl+Alt+Y", "o", "'"], &mut d);
        assert!(!res_off.active);
        assert_eq!(res_off.text, "o'");
    }
}
