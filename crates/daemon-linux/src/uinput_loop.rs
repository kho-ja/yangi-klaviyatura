//! Linux `evdev` + `uinput` klaviatura tutqichi (Wayland va X11 uchun).
//!
//! Ishlash uchun joriy foydalanuvchida `/dev/input/event*` (`input` guruhi) va
//! `/dev/uinput` (udev qoidasi) ruxsatlari bo'lishi kerak.

use std::os::fd::AsRawFd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use evdev::uinput::{VirtualDevice, VirtualDeviceBuilder};
use evdev::{AttributeSet, Device, EventType, InputEvent, Key, LedType};
use yangi_klaviyatura_core::Output;
use yangi_klaviyatura_daemon_common::action::{Action, DaemonState, KeyEvent};

use crate::desktop::Desktop;
use crate::keymap::{
    evdev_code_to_char, key_event_vk, plan_injection, unicode_hex_keys, Injection, Modifiers,
    KEY_BACKSPACE, KEY_ENTER, KEY_LEFTCTRL, KEY_LEFTSHIFT, KEY_RIGHTSHIFT, KEY_U,
};
use crate::panel::Panel;
use crate::settings::{load_prefs, save_prefs};

const VIRTUAL_DEVICE_NAME: &str = "Yangi O'zbek Klaviaturasi";

static RUNNING: AtomicBool = AtomicBool::new(true);
extern "C" fn handle_signal(_sig: libc::c_int) {
    RUNNING.store(false, Ordering::SeqCst);
}

/// Linux `evdev` + `uinput` asosiy hodisa siklini ishga tushiradi.
///
/// `headless == true` bo'lganda GTK yordamchisi (`panel.py`) ishga tushirilmaydi;
/// odatdagi rejimda `panel.py` ishga tushmasa ham konvertatsiya to'xtab qolmasdan
/// headless zaxira rejimida davom etadi.
pub fn run(
    state: DaemonState,
    dictionary: Option<crate::completion::Dictionary>,
    has_model: bool,
    auto_capitalize: bool,
    fallback_summary: String,
    headless: bool,
) -> i32 {
    RUNNING.store(true, Ordering::SeqCst);

    // SAFETY: `handle_signal` faqat async-signal-safe `AtomicBool::store` bajaradi.
    unsafe {
        libc::signal(libc::SIGINT, handle_signal as *const () as usize);
        libc::signal(libc::SIGTERM, handle_signal as *const () as usize);
    }

    let prefs = load_prefs();
    let show_welcome = !prefs.seen;
    let mut desktop = Desktop::new(
        state,
        dictionary,
        prefs,
        has_model,
        auto_capitalize,
        fallback_summary,
    );

    // Terminalda Enter bosib ishga tushirilganda Enter qo'yib yuborilishini kutamiz.
    thread::sleep(Duration::from_millis(150));

    let mut keyboards = find_keyboards();
    if keyboards.is_empty() {
        eprintln!("[yangi-klaviyatura] hech qanday klaviatura topilmadi (/dev/input/event*).");
        eprintln!(
            "  Foydalanuvchini 'input' guruhiga qo'shing yoki docs/install-linux.md ni ko'ring."
        );
        return 1;
    }

    let mut vdev = match create_virtual_keyboard() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("[yangi-klaviyatura] /dev/uinput ochilmadi: {e}");
            eprintln!("  udev qoidasini o'rnating (scripts/install-linux.sh).");
            return 1;
        }
    };

    let mut mods = Modifiers::default();
    keyboards.retain_mut(|(path, dev)| {
        if let Err(e) = dev.grab() {
            eprintln!("[yangi-klaviyatura] ogohlantirish: {path} grab qilinmadi: {e}");
            false
        } else {
            // Apparat CapsLock LED holatini boshlang'ich modifier bilan sinxronlaymiz.
            if let Ok(leds) = dev.get_led_state() {
                if leds.contains(LedType::LED_CAPSL) {
                    mods.set_caps_lock(true);
                }
            }
            println!(
                "[yangi-klaviyatura] ulandi: {} ({path})",
                dev.name().unwrap_or("klaviatura")
            );
            true
        }
    });
    if keyboards.is_empty() {
        return 1;
    }

    let mut panel = if headless {
        println!("[yangi-klaviyatura] headless rejim (--headless): GTK yordamchisi o'chirilgan.");
        None
    } else {
        match Panel::start(show_welcome) {
            Ok(mut p) => {
                p.update_all(&desktop);
                Some(p)
            }
            Err(e) => {
                eprintln!(
                    "[yangi-klaviyatura] ogohlantirish: GTK yordamchisi ishga tushmadi ({e}); headless rejimda davom etiladi."
                );
                None
            }
        }
    };

    if panel.is_none() {
        desktop.disable_popup();
    }

    println!("[yangi-klaviyatura] Linux evdev+uinput faol (Ctrl+C — to'xtatish).");

    while RUNNING.load(Ordering::SeqCst) {
        let mut pollfds: Vec<libc::pollfd> = keyboards
            .iter()
            .map(|(_, dev)| libc::pollfd {
                fd: dev.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            })
            .collect();

        // SAFETY: `pollfds` yaroqli `libc::pollfd` massivi va uning uzunligi aniq berilgan.
        let ready = unsafe { libc::poll(pollfds.as_mut_ptr(), pollfds.len() as libc::nfds_t, 20) };
        if let Some(p) = panel.as_mut() {
            let outcome = p.poll(&mut desktop);
            if !outcome.outputs.is_empty() {
                if let Err(e) = emit_outputs(&mut vdev, &outcome.outputs, &mods) {
                    eprintln!("[yangi-klaviyatura] uinput yozish xatosi: {e}");
                    desktop.error = true;
                    p.show_osd(&desktop, "error");
                    p.update_all(&desktop);
                }
            }
            if !outcome.running {
                break;
            }
        }
        if ready <= 0 {
            continue;
        }

        for (idx, pfd) in pollfds.iter().enumerate() {
            if (pfd.revents & libc::POLLIN) == 0 {
                continue;
            }
            let events: Vec<InputEvent> = match keyboards[idx].1.fetch_events() {
                Ok(iter) => iter.collect(),
                Err(_) => continue,
            };

            for ev in events {
                if ev.event_type() != EventType::KEY {
                    let _ = vdev.emit(&[ev]);
                    continue;
                }

                let code = ev.code();
                let value = ev.value(); // 0 = up, 1 = down, 2 = repeat

                if mods.update(code, value) {
                    let _ = vdev.emit(&[ev]);
                    continue;
                }

                if value == 0 {
                    if !mods.should_swallow(code, 0) {
                        let _ = vdev.emit(&[ev]);
                    }
                    continue;
                }
                if value == 2 && mods.should_swallow(code, 2) {
                    continue;
                }

                let ctrl = mods.ctrl();
                let alt = mods.alt();
                let shift = mods.shift();

                if mods.meta() {
                    desktop.reset();
                    if let Some(p) = panel.as_mut() {
                        p.update_popup(&desktop);
                    }
                    let _ = vdev.emit(&[ev]);
                    continue;
                }

                if let Some(command) = mods.shortcut(code, value) {
                    if let Some(p) = panel.as_mut() {
                        p.command(&mut desktop, command);
                    } else if desktop.command(command) {
                        let _ = save_prefs(&desktop.prefs());
                    }
                    mods.swallow(code);
                    continue;
                }

                let ch = if !ctrl && !alt {
                    evdev_code_to_char(code, shift, mods.caps_lock())
                } else {
                    None
                };
                let vk = key_event_vk(code, ch);

                let key_event = KeyEvent {
                    vk,
                    down: true,
                    injected: false,
                    ctrl,
                    alt,
                    shift,
                    ch,
                };

                // AT-SPI fail-open: faqat aniq parol maydoni yoki istisno ilovada konvertatsiya to'xtaydi.
                let allowed =
                    !panel.as_ref().is_some_and(Panel::is_password) && !desktop.is_excluded();
                let act = desktop.press(code, key_event, allowed);
                if let Some(p) = panel.as_mut() {
                    p.update_popup(&desktop);
                }

                match act {
                    Action::PassThrough | Action::Ignore => {
                        let _ = vdev.emit(&[ev]);
                    }
                    Action::Execute(outputs) => {
                        mods.swallow(code);
                        if !outputs.is_empty() {
                            if let Err(e) = emit_outputs(&mut vdev, &outputs, &mods) {
                                eprintln!("[yangi-klaviyatura] uinput yozish xatosi: {e}");
                                desktop.error = true;
                                if let Some(p) = panel.as_mut() {
                                    p.show_osd(&desktop, "error");
                                    p.update_all(&desktop);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    for (_, dev) in &mut keyboards {
        let _ = dev.ungrab();
    }
    drop(panel);
    println!("[yangi-klaviyatura] to'xtatildi, klaviaturalar bo'shatildi.");
    0
}

fn find_keyboards() -> Vec<(String, Device)> {
    let mut found = Vec::new();
    for (path, dev) in evdev::enumerate() {
        if dev.name() == Some(VIRTUAL_DEVICE_NAME) {
            continue;
        }
        let is_kbd = dev.supported_keys().is_some_and(|keys| {
            keys.contains(Key::KEY_A)
                && keys.contains(Key::KEY_ENTER)
                && keys.contains(Key::KEY_SPACE)
        });
        if is_kbd {
            found.push((path.display().to_string(), dev));
        }
    }
    found
}

fn create_virtual_keyboard() -> std::io::Result<VirtualDevice> {
    let mut keys = AttributeSet::<Key>::new();
    for code in 1..248u16 {
        keys.insert(Key::new(code));
    }
    VirtualDeviceBuilder::new()?
        .name(VIRTUAL_DEVICE_NAME)
        .with_keys(&keys)?
        .build()
}

fn emit_key(vdev: &mut VirtualDevice, code: u16, pressed: bool) -> std::io::Result<()> {
    let ev = InputEvent::new(EventType::KEY, code, if pressed { 1 } else { 0 });
    vdev.emit(&[ev])
}

fn tap_key(vdev: &mut VirtualDevice, code: u16) -> std::io::Result<()> {
    emit_key(vdev, code, true)?;
    emit_key(vdev, code, false)
}

fn emit_outputs(
    vdev: &mut VirtualDevice,
    outputs: &[Output],
    mods: &Modifiers,
) -> std::io::Result<()> {
    let steps = plan_injection(outputs, mods.caps_lock());
    // Agar Shift bosilib turgan bo'lsa, vaqtinchalik bo'shatamiz.
    if mods.lshift() {
        emit_key(vdev, KEY_LEFTSHIFT, false)?;
    }
    if mods.rshift() {
        emit_key(vdev, KEY_RIGHTSHIFT, false)?;
    }

    let mut result = Ok(());
    for step in steps {
        result = match step {
            Injection::Delete => tap_key(vdev, KEY_BACKSPACE),
            Injection::Pause(d) => {
                thread::sleep(d);
                Ok(())
            }
            Injection::Key(code, need_shift) => {
                if need_shift {
                    emit_key(vdev, KEY_LEFTSHIFT, true)?;
                }
                let r = tap_key(vdev, code);
                if need_shift {
                    let _ = emit_key(vdev, KEY_LEFTSHIFT, false);
                }
                r
            }
            Injection::UnicodeHex(ch) => {
                // Non-ASCII Unicode (ö, ğ, ş, ç, ...): standart Linux Ctrl+Shift+U <hex> Enter
                emit_key(vdev, KEY_LEFTCTRL, true)?;
                emit_key(vdev, KEY_LEFTSHIFT, true)?;
                tap_key(vdev, KEY_U)?;
                emit_key(vdev, KEY_LEFTSHIFT, false)?;
                emit_key(vdev, KEY_LEFTCTRL, false)?;
                for hex_code in unicode_hex_keys(ch) {
                    tap_key(vdev, hex_code)?;
                }
                let r = tap_key(vdev, KEY_ENTER);
                thread::sleep(Duration::from_millis(2));
                r
            }
        };
        if result.is_err() {
            break;
        }
    }

    if mods.lshift() {
        let _ = emit_key(vdev, KEY_LEFTSHIFT, true);
    }
    if mods.rshift() {
        let _ = emit_key(vdev, KEY_RIGHTSHIFT, true);
    }
    result
}
