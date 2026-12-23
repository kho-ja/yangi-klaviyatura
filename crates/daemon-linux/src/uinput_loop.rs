//! Linux `evdev` + `uinput` klaviatura tutqichi (Wayland va X11 uchun).
//!
//! Ishlash uchun joriy foydalanuvchida `/dev/input/event*` (`input` guruhi) va
//! `/dev/uinput` (udev qoidasi) ruxsatlari bo'lishi kerak.

use std::collections::HashSet;
use std::os::fd::AsRawFd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use evdev::uinput::{VirtualDevice, VirtualDeviceBuilder};
use evdev::{AttributeSet, Device, EventType, InputEvent, Key};
use yangi_klaviyatura_core::Output;
use yangi_klaviyatura_daemon_common::action::{self, Action, DaemonState, KeyEvent};

use crate::keymap::{
    char_to_evdev_stroke, evdev_code_to_char, evdev_code_to_vk, unicode_hex_keys, KEY_BACKSPACE,
    KEY_CAPSLOCK, KEY_ENTER, KEY_LEFTALT, KEY_LEFTCTRL, KEY_LEFTMETA, KEY_LEFTSHIFT, KEY_RIGHTALT,
    KEY_RIGHTCTRL, KEY_RIGHTMETA, KEY_RIGHTSHIFT, KEY_U,
};

const VIRTUAL_DEVICE_NAME: &str = "Yangi O'zbek Klaviaturasi";

static RUNNING: AtomicBool = AtomicBool::new(true);
static DEBUG: AtomicBool = AtomicBool::new(false);

pub fn set_debug(enabled: bool) {
    DEBUG.store(enabled, Ordering::Relaxed);
}

extern "C" fn handle_signal(_sig: libc::c_int) {
    RUNNING.store(false, Ordering::SeqCst);
}

#[derive(Default)]
struct Modifiers {
    lshift: bool,
    rshift: bool,
    lctrl: bool,
    rctrl: bool,
    lalt: bool,
    ralt: bool,
    lmeta: bool,
    rmeta: bool,
    caps_lock: bool,
}

impl Modifiers {
    fn shift(&self) -> bool {
        self.lshift || self.rshift
    }
    fn ctrl(&self) -> bool {
        self.lctrl || self.rctrl
    }
    fn alt(&self) -> bool {
        self.lalt || self.ralt
    }
    fn meta(&self) -> bool {
        self.lmeta || self.rmeta
    }

    fn update(&mut self, code: u16, value: i32) -> bool {
        let pressed = value != 0;
        match code {
            KEY_LEFTSHIFT => self.lshift = pressed,
            KEY_RIGHTSHIFT => self.rshift = pressed,
            KEY_LEFTCTRL => self.lctrl = pressed,
            KEY_RIGHTCTRL => self.rctrl = pressed,
            KEY_LEFTALT => self.lalt = pressed,
            KEY_RIGHTALT => self.ralt = pressed,
            KEY_LEFTMETA => self.lmeta = pressed,
            KEY_RIGHTMETA => self.rmeta = pressed,
            KEY_CAPSLOCK => {
                if value == 1 {
                    self.caps_lock = !self.caps_lock;
                }
            }
            _ => return false,
        }
        true
    }
}

pub fn run(mut state: DaemonState) {
    // SAFETY: `handle_signal` faqat async-signal-safe `AtomicBool::store` bajaradi.
    unsafe {
        libc::signal(libc::SIGINT, handle_signal as *const () as usize);
        libc::signal(libc::SIGTERM, handle_signal as *const () as usize);
    }

    // Terminalda Enter bosib ishga tushirilganda Enter qo'yib yuborilishini kutamiz.
    thread::sleep(Duration::from_millis(150));

    let mut keyboards = find_keyboards();
    if keyboards.is_empty() {
        eprintln!("[yangi-klaviyatura] hech qanday klaviatura topilmadi (/dev/input/event*).");
        eprintln!("  Foydalanuvchini 'input' guruhiga qo'shing yoki docs/install-linux.md ni ko'ring.");
        std::process::exit(1);
    }

    let mut vdev = match create_virtual_keyboard() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("[yangi-klaviyatura] /dev/uinput ochilmadi: {e}");
            eprintln!("  udev qoidasini o'rnating (scripts/install-linux.sh).");
            std::process::exit(1);
        }
    };

    for (path, dev) in &mut keyboards {
        if let Err(e) = dev.grab() {
            eprintln!("[yangi-klaviyatura] ogohlantirish: {path} grab qilinmadi: {e}");
        } else {
            println!(
                "[yangi-klaviyatura] ulandi: {} ({path})",
                dev.name().unwrap_or("klaviatura")
            );
        }
    }

    let mut mods = Modifiers::default();
    let mut swallowed_down: HashSet<u16> = HashSet::new();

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
        let ready = unsafe { libc::poll(pollfds.as_mut_ptr(), pollfds.len() as libc::nfds_t, 100) };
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

                // Yutilgan tugmaning qo'yilishini ham yutamiz.
                if value == 0 && swallowed_down.remove(&code) {
                    continue;
                }

                // Super/Meta bosilgan — desktop shortcutlariga tegmaymiz.
                if mods.meta() {
                    if value == 1 {
                        state.engine.reset_word();
                    }
                    let _ = vdev.emit(&[ev]);
                    continue;
                }

                let down = value == 1 || value == 2;
                let ctrl = mods.ctrl();
                let alt = mods.alt();
                let shift = mods.shift();
                let ch = if down && !ctrl && !alt {
                    evdev_code_to_char(code, shift, mods.caps_lock)
                } else {
                    None
                };
                let vk = evdev_code_to_vk(code);

                let key_event = KeyEvent {
                    vk,
                    down,
                    injected: false,
                    ctrl,
                    alt,
                    shift,
                    ch,
                };

                let was_enabled = state.enabled;
                let act = action::decide(&key_event, &mut state);
                if state.enabled != was_enabled {
                    println!(
                        "[yangi-klaviyatura] holat: {}",
                        if state.enabled { "YOQILDI" } else { "O'CHIRILDI" }
                    );
                }

                if DEBUG.load(Ordering::Relaxed) && down {
                    eprintln!(
                        "[debug] code={code} vk={vk:#04x} ch={ch:?} ctrl={ctrl} alt={alt} shift={shift} -> {act:?}"
                    );
                }

                match act {
                    Action::PassThrough | Action::Ignore => {
                        let _ = vdev.emit(&[ev]);
                    }
                    Action::Execute(outputs) => {
                        if down {
                            swallowed_down.insert(code);
                        }
                        emit_outputs(&mut vdev, &outputs, &mods);
                    }
                }
            }
        }
    }

    for (_, dev) in &mut keyboards {
        let _ = dev.ungrab();
    }
    println!("[yangi-klaviyatura] to'xtatildi, klaviaturalar bo'shatildi.");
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

fn emit_key(vdev: &mut VirtualDevice, code: u16, pressed: bool) {
    let ev = InputEvent::new(EventType::KEY, code, if pressed { 1 } else { 0 });
    let _ = vdev.emit(&[ev]);
}

fn tap_key(vdev: &mut VirtualDevice, code: u16) {
    emit_key(vdev, code, true);
    emit_key(vdev, code, false);
}

fn emit_outputs(vdev: &mut VirtualDevice, outputs: &[Output], mods: &Modifiers) {
    // Agar Shift bosilib turgan bo'lsa, vaqtinchalik bo'shatamiz.
    if mods.lshift {
        emit_key(vdev, KEY_LEFTSHIFT, false);
    }
    if mods.rshift {
        emit_key(vdev, KEY_RIGHTSHIFT, false);
    }

    for output in outputs {
        match output {
            Output::Insert(text) => emit_text(vdev, text),
            Output::Replace {
                delete_before,
                text,
            } => {
                for _ in 0..*delete_before {
                    tap_key(vdev, KEY_BACKSPACE);
                }
                emit_text(vdev, text);
            }
        }
    }

    if mods.lshift {
        emit_key(vdev, KEY_LEFTSHIFT, true);
    }
    if mods.rshift {
        emit_key(vdev, KEY_RIGHTSHIFT, true);
    }
}

fn emit_text(vdev: &mut VirtualDevice, text: &str) {
    for ch in text.chars() {
        if let Some((code, need_shift)) = char_to_evdev_stroke(ch) {
            if need_shift {
                emit_key(vdev, KEY_LEFTSHIFT, true);
            }
            tap_key(vdev, code);
            if need_shift {
                emit_key(vdev, KEY_LEFTSHIFT, false);
            }
        } else {
            // Non-ASCII Unicode (ö, ğ, ş, ç, ...): standart Linux Ctrl+Shift+U <hex> Enter
            emit_key(vdev, KEY_LEFTCTRL, true);
            emit_key(vdev, KEY_LEFTSHIFT, true);
            tap_key(vdev, KEY_U);
            emit_key(vdev, KEY_LEFTSHIFT, false);
            emit_key(vdev, KEY_LEFTCTRL, false);
            for hex_code in unicode_hex_keys(ch) {
                tap_key(vdev, hex_code);
            }
            tap_key(vdev, KEY_ENTER);
            thread::sleep(Duration::from_millis(2));
        }
    }
}
