//! GTK yordamchi jarayoni bilan JSON/matn UnixDatagram aloqa protokoli.
//!
//! Paket formatlash va kiruvchi buyruqlarni tahlil qilish platformadan mustaqil —
//! macOS va Windows'da ham test qilinadi. `Panel` jarayon boshqaruvi faqat Linux'da.

#![allow(dead_code)]

use crate::desktop::Desktop;
use yangi_klaviyatura_core::Output;

/// Yordamchi jarayondan (`panel.py`) keladigan buyruqlar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HelperCommand<'a> {
    Focus {
        editable: bool,
        password: bool,
        app_id: &'a str,
    },
    Shown(u64),
    Accept(u64, usize),
    Toggle(&'a str),
    Exception(&'a str),
    Seen,
    Quit,
}

/// JSON satri uchun maxsus belgilarni qochiradi.
pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Daemon → Helper `state` JSON paketini yaratadi.
pub fn encode_state(d: &Desktop) -> String {
    let exceptions = d
        .exceptions
        .iter()
        .map(|e| json_escape(e))
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"t\":\"state\",\"active\":{},\"old\":{},\"suggest\":{},\"model\":{},\"indicator\":{},\"sound\":{},\"still\":{},\"autostart\":{},\"auto_capitalize\":{},\"excluded\":{},\"has_model\":{},\"has_dict\":{},\"error\":{},\"version\":{},\"fallback\":{},\"exceptions\":[{exceptions}]}}",
        d.state.enabled,
        d.old,
        d.suggest,
        d.state.engine.model_enabled(),
        d.indicator,
        d.sound,
        d.still,
        d.autostart,
        d.auto_capitalize,
        d.is_excluded(),
        d.has_model,
        d.has_dictionary,
        d.error,
        json_escape(env!("CARGO_PKG_VERSION")),
        json_escape(&d.fallback_summary),
    )
}

/// Daemon → Helper `popup` JSON paketini yaratadi (`selected: -1` — `Tab` belgisi, `0..4` — `Enter`).
pub fn encode_popup(d: &Desktop) -> String {
    let (page, rel) = d.visible_page();
    let selected: i8 = rel.and_then(|i| i8::try_from(i).ok()).unwrap_or(-1);
    let words = page
        .iter()
        .map(|w| json_escape(w))
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"t\":\"popup\",\"rev\":{},\"selected\":{selected},\"words\":[{words}]}}",
        d.revision
    )
}

/// Daemon → Helper `osd` JSON paketini yaratadi.
pub fn encode_osd(kind: &str) -> String {
    format!("{{\"t\":\"osd\",\"kind\":{}}}", json_escape(kind))
}

/// Daemon → Helper boshqaruv paketini (`welcome`, `settings`, `quit`) yaratadi.
pub fn encode_control(kind: &str) -> String {
    format!("{{\"t\":{}}}", json_escape(kind))
}

/// Helper → Daemon matn buyrug'ini tahlil qiladi.
pub fn parse_helper_command(msg: &str) -> Option<HelperCommand<'_>> {
    let msg = msg.trim();
    if msg.is_empty() {
        return None;
    }
    if msg == "quit" {
        return Some(HelperCommand::Quit);
    }
    if msg == "seen" {
        return Some(HelperCommand::Seen);
    }
    if let Some(rest) = msg.strip_prefix("focus ") {
        let mut parts = rest.splitn(3, ' ');
        let editable = parts.next()? == "1";
        let password = parts.next()? == "1";
        let app_id = parts.next().unwrap_or("").trim();
        return Some(HelperCommand::Focus {
            editable,
            password,
            app_id,
        });
    }
    if let Some(rest) = msg.strip_prefix("shown ") {
        return rest.trim().parse::<u64>().ok().map(HelperCommand::Shown);
    }
    if let Some(rest) = msg.strip_prefix("accept ") {
        let (rev, index) = rest.split_once(' ')?;
        return Some(HelperCommand::Accept(rev.parse().ok()?, index.parse().ok()?));
    }
    if let Some(rest) = msg.strip_prefix("toggle ") {
        let target = rest.trim();
        return (!target.is_empty()).then_some(HelperCommand::Toggle(target));
    }
    if let Some(rest) = msg.strip_prefix("exception ") {
        let app_id = rest.trim();
        return (!app_id.is_empty()).then_some(HelperCommand::Exception(app_id));
    }
    // Orqaga moslik: eski yordamchi to'g'ridan-to'g'ri `power`/`alphabet` yuborishi mumkin.
    if matches!(
        msg,
        "power"
            | "alphabet"
            | "suggest"
            | "model"
            | "indicator"
            | "sound"
            | "still"
            | "autostart"
            | "auto_capitalize"
    ) {
        return Some(HelperCommand::Toggle(msg));
    }
    None
}

/// `Panel::poll` qaytargan natija: davom etish bayrog'i va sichqoncha tanlovi buyruqlari.
#[derive(Debug, Default)]
pub struct PollOutcome {
    pub running: bool,
    pub outputs: Vec<Output>,
}

/// GTK kursor harakatida kadr jarayonini kutmasligi uchun to‘rtburchaklar bir marta uzatiladi.
pub fn settings_layout() -> String {
    use yk_desktop_ui::{
        settings_rect, SettingsInput, SETTINGS_HEIGHT, SETTINGS_TABS, SETTINGS_WIDTH,
    };
    let tabs: Vec<Vec<_>> = (0..SETTINGS_TABS.len() as u8)
        .map(|tab| {
            let input = SettingsInput {
                tab,
                apps: 3,
                dictionary: true,
                model: true,
            };
            input
                .targets()
                .map(|id| {
                    let r = settings_rect(tab, id);
                    format!("[{id},{},{},{},{}]", r.x, r.y, r.w, r.h)
                })
                .collect()
        })
        .collect();
    let pages = tabs
        .iter()
        .map(|items| format!("[{}]", items.join(",")))
        .collect::<Vec<_>>()
        .join(",");
    format!("[{SETTINGS_WIDTH},{SETTINGS_HEIGHT},[{pages}]]")
}

#[cfg(target_os = "linux")]
mod linux_panel {
    use super::*;
    use std::io;
    use std::os::fd::OwnedFd;
    use std::os::unix::net::UnixDatagram;
    use std::process::{Child, Command, Stdio};
    use yangi_klaviyatura_daemon_common::settings::{persist_auto_capitalize, settings_path};

    use crate::settings::{save_prefs, sync_autostart};

    /// GTK yordamchi jarayoni va u bilan bog'lanish soketi.
    pub struct Panel {
        socket: UnixDatagram,
        child: Child,
        password: bool,
        state_dirty: bool,
        popup_dirty: bool,
    }

    impl Panel {
        /// `panel.py` yordamchi jarayonini alohida jarayonda ishga tushiradi.
        pub fn start(show_welcome: bool) -> io::Result<Self> {
            let (socket, peer) = UnixDatagram::pair()?;
            socket.set_nonblocking(true)?;
            let child = Command::new("/usr/bin/python3")
                .args(["-I", "-c", include_str!("panel.py")])
                .arg(std::env::current_exe()?)
                .arg(settings_layout())
                .stdin(Stdio::from(OwnedFd::from(peer)))
                .spawn()?;
            let panel = Self {
                socket,
                child,
                password: false,
                state_dirty: true,
                popup_dirty: true,
            };
            if show_welcome {
                panel.send_raw(&encode_control("welcome"));
            }
            Ok(panel)
        }

        /// Fokus parol maydonida ekanligini qaytaradi (AT-SPI fail-open: faqat parol bloklaydi).
        pub fn is_password(&self) -> bool {
            self.password
        }

        fn send_raw(&self, payload: &str) -> bool {
            self.socket.send(payload.as_bytes()).is_ok()
        }

        /// Mode OSD xabarini yuboradi (`error` bundan mustasno, `indicator` o'chiq bo'lsa yubormaydi).
        pub fn show_osd(&self, d: &Desktop, kind: &str) {
            if d.indicator || kind == "error" {
                let _ = self.send_raw(&encode_osd(kind));
            }
        }

        /// Bitta buyruqni bajaradi, sozlamalarni saqlaydi va kerak bo'lsa OSD ko'rsatadi.
        pub fn command(&mut self, d: &mut Desktop, cmd: &str) {
            if !d.command(cmd) {
                return;
            }
            self.state_dirty = true;
            self.popup_dirty = true;
            if let Err(e) = save_prefs(&d.prefs()) {
                eprintln!("[yangi-klaviyatura] sozlamalar saqlanmadi: {e}");
            }
            if cmd == "auto_capitalize" {
                if let Err(e) = persist_auto_capitalize(&settings_path(), d.auto_capitalize) {
                    eprintln!("[yangi-klaviyatura] auto_capitalize saqlanmadi: {e}");
                }
            }
            if cmd == "autostart" {
                if let Err(e) = sync_autostart(d.autostart) {
                    eprintln!("[yangi-klaviyatura] autostart yangilanmadi: {e}");
                }
            }
            if matches!(cmd, "power" | "alphabet") {
                self.show_osd(d, d.osd_kind());
            }
        }

        /// Yordamchidan kelgan barcha xabarlarni o'qiydi va holatni yangilaydi.
        pub fn poll(&mut self, d: &mut Desktop) -> PollOutcome {
            let mut out = PollOutcome {
                running: true,
                outputs: Vec::new(),
            };
            if !matches!(self.child.try_wait(), Ok(None)) {
                eprintln!("[yangi-klaviyatura] GTK yordamchisi to'xtadi");
                out.running = false;
                return out;
            }
            let mut buf = [0u8; 512];
            while let Ok(n) = self.socket.recv(&mut buf) {
                let Ok(msg) = std::str::from_utf8(&buf[..n]) else {
                    continue;
                };
                let Some(cmd) = parse_helper_command(msg) else {
                    continue;
                };
                match cmd {
                    HelperCommand::Quit => {
                        out.running = false;
                        return out;
                    }
                    HelperCommand::Focus {
                        editable: _,
                        password,
                        app_id,
                    } => {
                        let prev_excluded = d.is_excluded();
                        self.password = password;
                        self.state_dirty |= d.focus_changed(app_id);
                        self.popup_dirty = true;
                        if !prev_excluded && d.is_excluded() {
                            self.show_osd(d, "excluded");
                        }
                    }
                    HelperCommand::Shown(rev) => {
                        d.mark_shown(rev);
                    }
                    HelperCommand::Accept(rev, index) => {
                        if let Some(outputs) = d.accept_visible(rev, index) {
                            out.outputs.extend(outputs);
                            self.popup_dirty = true;
                        }
                    }
                    HelperCommand::Toggle(target) => {
                        self.command(d, target);
                    }
                    HelperCommand::Exception(app_id) => {
                        if d.toggle_exception(app_id) {
                            self.state_dirty = true;
                            self.popup_dirty = true;
                            if let Err(e) = save_prefs(&d.prefs()) {
                                eprintln!("[yangi-klaviyatura] istisnolar saqlanmadi: {e}");
                            }
                        }
                    }
                    HelperCommand::Seen => {
                        self.command(d, "seen");
                    }
                }
            }
            self.refresh(d);
            out
        }

        /// O'zgargan holat va taklif paketlarini yordamchiga yuboradi.
        pub fn refresh(&mut self, d: &Desktop) {
            if self.state_dirty {
                self.state_dirty = !self.send_raw(&encode_state(d));
            }
            if self.popup_dirty {
                self.popup_dirty = !self.send_raw(&encode_popup(d));
            }
        }

        /// Taklif oynasi yangilanganda yordamchiga darhol xabar yuboradi.
        pub fn update_popup(&mut self, d: &Desktop) {
            self.popup_dirty = true;
            self.refresh(d);
        }

        /// Holat va takliflarni majburiy qayta yuboradi.
        pub fn update_all(&mut self, d: &Desktop) {
            self.state_dirty = true;
            self.popup_dirty = true;
            self.refresh(d);
        }
    }

    impl Drop for Panel {
        fn drop(&mut self) {
            let _ = self.send_raw(&encode_control("quit"));
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

#[cfg(target_os = "linux")]
pub use linux_panel::Panel;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::DesktopPrefs;
    use yangi_klaviyatura_daemon_common::action::DaemonState;

    #[test]
    fn encodes_state_popup_and_osd_json_cleanly() {
        let mut d = Desktop::new(
            DaemonState::new(),
            None,
            DesktopPrefs {
                exceptions: vec!["org.gnome.terminal".into()],
                ..DesktopPrefs::default()
            },
            true,
            true,
            "Shift+X → ş".into(),
        );
        d.words = vec!["özbek".into(), "özbekiston".into()];
        let state_json = encode_state(&d);
        assert!(state_json.contains("\"t\":\"state\""));
        assert!(state_json.contains("\"active\":true"));
        assert!(state_json.contains("\"auto_capitalize\":true"));
        assert!(state_json.contains("\"has_model\":true"));
        assert!(state_json.contains("\"has_dict\":false"));
        assert!(state_json.contains("\"exceptions\":[\"org.gnome.terminal\"]"));
        assert!(state_json.contains("\"fallback\":\"Shift+X → ş\""));

        let popup_json = encode_popup(&d);
        assert!(popup_json.contains("\"t\":\"popup\""));
        assert!(popup_json.contains("\"selected\":-1"));
        assert!(popup_json.contains("\"words\":[\"özbek\",\"özbekiston\"]"));

        assert_eq!(encode_osd("active_old"), "{\"t\":\"osd\",\"kind\":\"active_old\"}");
        assert_eq!(encode_control("welcome"), "{\"t\":\"welcome\"}");
    }

    #[test]
    fn parses_all_helper_commands() {
        assert_eq!(
            parse_helper_command("focus 1 0 org.gnome.TextEditor"),
            Some(HelperCommand::Focus {
                editable: true,
                password: false,
                app_id: "org.gnome.TextEditor",
            })
        );
        assert_eq!(
            parse_helper_command("focus 0 1"),
            Some(HelperCommand::Focus {
                editable: false,
                password: true,
                app_id: "",
            })
        );
        assert_eq!(parse_helper_command("shown 42"), Some(HelperCommand::Shown(42)));
        assert_eq!(parse_helper_command("accept 42 2"), Some(HelperCommand::Accept(42, 2)));
        assert_eq!(parse_helper_command("accept 2"), None);
        assert_eq!(parse_helper_command("accept 42 2 1"), None);
        assert_eq!(
            parse_helper_command("toggle auto_capitalize"),
            Some(HelperCommand::Toggle("auto_capitalize"))
        );
        assert_eq!(
            parse_helper_command("exception firefox"),
            Some(HelperCommand::Exception("firefox"))
        );
        assert_eq!(parse_helper_command("seen"), Some(HelperCommand::Seen));
        assert_eq!(parse_helper_command("quit"), Some(HelperCommand::Quit));
        assert_eq!(parse_helper_command("invalid"), None);
    }
}
