//! Fokus yo'qolganda yoki ilova o'zgarganda eski maydondagi so'z va tanlov darhol unutiladi.

#![allow(dead_code)]

use std::time::{Duration, Instant};

use crate::completion::{commit_diff, Dictionary};
use crate::keymap::*;
use crate::settings::DesktopPrefs;
use yangi_klaviyatura_core::Output;
use yangi_klaviyatura_daemon_common::action::{self, Action, DaemonState, KeyEvent};

/// Taklif oynasi `shown` javobini kutish uchun ruxsat etilgan qisqa oyna (tez yozish poygasi).
const PENDING_POPUP_TTL: Duration = Duration::from_millis(150);

/// Linux ish stoli holati: konvertatsiya yadrosi, taklif oynasi va foydalanuvchi sozlamalari.
pub struct Desktop {
    pub state: DaemonState,
    pub old: bool,
    pub suggest: bool,
    pub seen: bool,
    pub indicator: bool,
    pub sound: bool,
    pub still: bool,
    pub autostart: bool,
    pub auto_capitalize: bool,
    pub has_model: bool,
    pub has_dictionary: bool,
    pub exceptions: Vec<String>,
    pub active_app: String,
    pub error: bool,
    pub fallback_summary: String,
    pub words: Vec<String>,
    pub selected: usize,
    pub revision: u64,
    pub shown: Option<u64>,
    navigated: bool,
    pending_since: Option<Instant>,
    raw: String,
    dictionary: Option<Dictionary>,
}

impl Desktop {
    /// Berilgan yadro, lug'at va saqlangan sozlamalar bilan yangi `Desktop` holatini yaratadi.
    pub fn new(
        mut state: DaemonState,
        dictionary: Option<Dictionary>,
        prefs: DesktopPrefs,
        has_model: bool,
        auto_capitalize: bool,
        fallback_summary: String,
    ) -> Self {
        state.enabled = prefs.enabled;
        state.engine.set_model_enabled(prefs.model);
        state.engine.set_auto_capitalize(auto_capitalize);
        let has_dictionary = dictionary.is_some();
        Self {
            state,
            old: prefs.old,
            suggest: prefs.suggest,
            seen: prefs.seen,
            indicator: prefs.indicator,
            sound: prefs.sound,
            still: prefs.still,
            autostart: prefs.autostart,
            auto_capitalize,
            has_model,
            has_dictionary,
            exceptions: prefs.exceptions,
            active_app: String::new(),
            error: false,
            fallback_summary,
            words: Vec::new(),
            selected: 0,
            revision: 0,
            shown: None,
            navigated: false,
            pending_since: None,
            raw: String::new(),
            dictionary,
        }
    }

    /// Joriy holatni diskka saqlanadigan [`DesktopPrefs`] tuzilmasiga yig'adi.
    pub fn prefs(&self) -> DesktopPrefs {
        DesktopPrefs {
            enabled: self.state.enabled,
            old: self.old,
            suggest: self.suggest,
            model: self.state.engine.model_enabled(),
            indicator: self.indicator,
            sound: self.sound,
            still: self.still,
            autostart: self.autostart,
            seen: self.seen,
            exceptions: self.exceptions.clone(),
        }
    }

    /// Joriy faol ilova istisnolar ro'yxatida ekanligini tekshiradi.
    pub fn is_excluded(&self) -> bool {
        !self.active_app.is_empty()
            && self
                .exceptions
                .iter()
                .any(|e| e.eq_ignore_ascii_case(&self.active_app))
    }

    /// Faol ilova identifikatorini yangilaydi; o'zgarsa joriy so'z buferini tozalaydi.
    pub fn set_active_app(&mut self, app_id: &str) -> bool {
        let trimmed = app_id.trim();
        if self.active_app.eq_ignore_ascii_case(trimmed) {
            return false;
        }
        self.active_app = trimmed.to_owned();
        self.reset();
        true
    }

    /// Ilovani istisnolar ro'yxatiga qo'shadi yoki undan olib tashlaydi.
    pub fn toggle_exception(&mut self, app_id: &str) -> bool {
        let norm = app_id.trim().to_lowercase();
        if norm.is_empty() {
            return false;
        }
        if let Some(pos) = self.exceptions.iter().position(|e| e == &norm) {
            self.exceptions.remove(pos);
        } else {
            self.exceptions.push(norm);
        }
        self.reset();
        true
    }

    /// Gap boshida katta harf qoidasini joriy yadroda darhol yangilaydi.
    pub fn set_auto_capitalize(&mut self, enabled: bool) {
        self.auto_capitalize = enabled;
        self.state.engine.set_auto_capitalize(enabled);
    }

    /// Yordamchi jarayon yoki tezkor tugmadan kelgan buyruqni bajaradi.
    pub fn command(&mut self, command: &str) -> bool {
        match command {
            "power" => {
                self.state.toggle();
            }
            "alphabet" => self.old = !self.old,
            "suggest" => self.suggest = !self.suggest,
            "model" => self
                .state
                .engine
                .set_model_enabled(!self.state.engine.model_enabled()),
            "indicator" => self.indicator = !self.indicator,
            "sound" => self.sound = !self.sound,
            "still" => self.still = !self.still,
            "autostart" => self.autostart = !self.autostart,
            "auto_capitalize" => self.set_auto_capitalize(!self.auto_capitalize),
            "seen" => {
                self.seen = true;
                return true;
            }
            _ => return false,
        }
        self.reset();
        true
    }

    /// Joriy so'z buferi va takliflar oynasini to'liq tozalaydi.
    pub fn reset(&mut self) {
        self.state.engine.reset_word();
        self.raw.clear();
        self.clear();
    }

    fn clear(&mut self) {
        self.navigated = false;
        self.words.clear();
        self.selected = 0;
        self.shown = None;
        self.pending_since = None;
        self.revision = self.revision.wrapping_add(1);
    }

    /// Takliflar oynasi ekranda chizilganini qayd etadi.
    pub fn mark_shown(&mut self, rev: u64) {
        self.shown = Some(rev);
        if rev == self.revision {
            self.pending_since = None;
        }
    }

    /// Joriy ko'rinishdagi 5 tagacha taklifni va tanlangan qatorning nisbiy indeksini qaytaradi.
    ///
    /// Windows va macOS bilan bir xil siljiydigan oyna (`(selected + 1).saturating_sub(count)`)
    /// ishlatiladi. Foydalanuvchi strelka bilan yurmaganida `None` (`Tab` belgisi), yurganda esa
    /// `Some(rel)` (`Enter` belgisi) qaytadi.
    pub fn visible_page(&self) -> (&[String], Option<usize>) {
        const PAGE: usize = 5;
        if self.words.is_empty() {
            return (&[], None);
        }
        let count = PAGE.min(self.words.len());
        let selected = self.selected.min(self.words.len() - 1);
        let start = (selected + 1).saturating_sub(count);
        let rel = self.navigated.then_some(selected - start);
        (&self.words[start..start + count], rel)
    }

    /// Ko'rinib turgan oynadagi `index` (0..5) taklifni sichqoncha bosishi bilan qabul qiladi.
    pub fn accept_visible(&mut self, index: usize) -> Option<Vec<Output>> {
        let (page, _) = self.visible_page();
        let word = page.get(index)?.clone();
        let (delete_before, text) = commit_diff(self.prefix(), &word);
        self.reset();
        Some(vec![Output::Replace {
            delete_before,
            text,
        }])
    }

    /// Joriy rejimdagi (yangi alifbo yoki eski yozuv) faol so'z prefiksini qaytaradi.
    pub fn prefix(&self) -> &str {
        if self.old {
            &self.raw
        } else {
            self.state.engine.completion_prefix()
        }
    }

    /// Hozirgi holat uchun Mode OSD turini qaytaradi.
    pub fn osd_kind(&self) -> &'static str {
        if self.error {
            "error"
        } else if !self.state.enabled {
            "off"
        } else if self.is_excluded() {
            "excluded"
        } else if self.old {
            "active_old"
        } else {
            "active_new"
        }
    }

    fn popup_ready(&self) -> bool {
        !self.words.is_empty()
            && (self.shown == Some(self.revision)
                || self
                    .pending_since
                    .is_some_and(|t| t.elapsed() < PENDING_POPUP_TTL))
    }

    /// Bitta tugma bosilishini qayta ishlaydi.
    ///
    /// `allowed == false` faqat parol maydonida yoki istisno ilovada uzatiladi;
    /// AT-SPI fokus aniqlanmaganda ham yozish to'xtab qolmasligi uchun (fail-open)
    /// oddiy maydonlarda `allowed == true` bo'ladi.
    pub fn press(&mut self, code: u16, event: KeyEvent, allowed: bool) -> Action {
        if !allowed || !self.state.enabled || self.is_excluded() || event.ctrl || event.alt {
            self.reset();
            return Action::PassThrough;
        }
        // Shift+Enter, Shift+Tab va Shift+navigatsiya ilova tanlash/yangi qator amallari.
        if event.shift
            && matches!(
                code,
                KEY_ENTER
                    | KEY_KPENTER
                    | KEY_TAB
                    | KEY_LEFT
                    | KEY_RIGHT
                    | KEY_UP
                    | KEY_DOWN
                    | KEY_HOME
                    | KEY_END
                    | KEY_PAGEUP
                    | KEY_PAGEDOWN
            )
        {
            self.reset();
            return Action::PassThrough;
        }
        if !event.shift && self.popup_ready() {
            match code {
                KEY_UP | KEY_DOWN => {
                    self.navigated = true;
                    let n = self.words.len();
                    self.selected = (self.selected + if code == KEY_UP { n - 1 } else { 1 }) % n;
                    return Action::Execute(vec![]);
                }
                KEY_TAB | KEY_ENTER | KEY_KPENTER if code == KEY_TAB || self.navigated => {
                    let idx = self.selected.min(self.words.len() - 1);
                    let word = self.words[idx].clone();
                    let (delete_before, text) = commit_diff(self.prefix(), &word);
                    self.reset();
                    return Action::Execute(vec![Output::Replace {
                        delete_before,
                        text,
                    }]);
                }
                KEY_ESC => {
                    // Windows va macOS bilan bir xil: Esc takliflarni ham, yarim so'zni ham tozalaydi.
                    self.reset();
                    return Action::Execute(vec![]);
                }
                _ => {}
            }
        }
        self.clear();
        if event.ch.is_none() && code != KEY_BACKSPACE {
            self.reset();
            return Action::PassThrough;
        }
        let action = if self.old {
            if code == KEY_BACKSPACE {
                self.raw.pop();
            } else if let Some(c) = event
                .ch
                .filter(|c| c.is_alphabetic() || "'ʻʼ’‘".contains(*c))
            {
                // 80 baytdan oshganda bloklash o'rniga prefiks tozalanadi (Windows/macOS parity).
                if self.raw.len() < 80 {
                    self.raw.push(c);
                } else {
                    self.raw.clear();
                }
            } else {
                self.raw.clear();
            }
            Action::PassThrough
        } else {
            action::decide(&event, &mut self.state)
        };
        if self.suggest && !self.prefix().is_empty() {
            if let Some(dict) = &self.dictionary {
                self.words = dict.words(self.prefix(), self.old);
                if !self.words.is_empty() {
                    self.pending_since = Some(Instant::now());
                }
            }
        }
        action
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::parse_legacy_conf;

    fn key(code: u16) -> KeyEvent {
        let ch = evdev_code_to_char(code, false, false);
        let mut e = KeyEvent::special_down(key_event_vk(code, ch));
        e.ch = ch;
        e
    }

    fn desktop(legacy: &str) -> Desktop {
        Desktop::new(
            DaemonState::new(),
            None,
            parse_legacy_conf(legacy),
            false,
            false,
            "Shift+X → ş, Shift+V → ç".into(),
        )
    }

    #[test]
    #[ignore = "YANGI_KLAVIYATURA_DATA ichida suggestions.bin kerak"]
    fn packaged_suggestions() {
        let dir =
            std::path::PathBuf::from(std::env::var_os("YANGI_KLAVIYATURA_DATA").expect("data"));
        assert!(dir.join("suggestions.bin").is_file());
        let dict = Dictionary::load(&dir.join("lexicon.bin")).unwrap();
        for (old, expected) in [(false, "özbek"), (true, "o'zbek")] {
            assert!(!dict.words("o", old).is_empty());
            for prefix in ["ozb", "o'zb", "o‘zb"] {
                let words = dict.words(prefix, old);
                assert!(words.iter().any(|w| w == expected), "{prefix}: {words:?}");
            }
        }
    }

    #[test]
    fn independent_switches_and_prefs_roundtrip() {
        let mut d = desktop("");
        for cmd in [
            "power",
            "alphabet",
            "model",
            "suggest",
            "indicator",
            "sound",
            "still",
            "autostart",
            "auto_capitalize",
            "seen",
        ] {
            assert!(d.command(cmd), "cmd={cmd}");
        }
        let prefs = d.prefs();
        let mut d = Desktop::new(
            DaemonState::new(),
            None,
            prefs,
            true,
            d.auto_capitalize,
            String::new(),
        );
        assert!(
            d.old
                && !d.state.enabled
                && !d.suggest
                && !d.indicator
                && !d.sound
                && d.still
                && d.autostart
                && d.auto_capitalize
                && d.seen
                && d.has_model
                && !d.has_dictionary
        );
        d.command("power");
        for c in [KEY_O, KEY_APOSTROPHE] {
            assert!(matches!(d.press(c, key(c), true), Action::PassThrough));
        }
        assert_eq!(d.prefix(), "o'");
        d.command("alphabet");
        d.press(KEY_O, key(KEY_O), true);
        assert!(matches!(
            d.press(KEY_APOSTROPHE, key(KEY_APOSTROPHE), true),
            Action::Execute(_)
        ));
        assert_eq!(d.prefix(), "ö");
        assert!(matches!(
            d.press(KEY_A, key(KEY_A), false),
            Action::PassThrough
        ));
        assert_eq!(d.prefix(), "");
    }

    #[test]
    fn focus_and_shortcuts_cancel_candidates() {
        for (allowed, ctrl) in [(false, false), (true, true)] {
            let mut d = desktop("old");
            d.press(KEY_A, key(KEY_A), true);
            d.words = vec!["aka".into()];
            d.shown = Some(d.revision);
            assert!(matches!(
                d.press(
                    KEY_TAB,
                    key(KEY_TAB).with_modifiers(ctrl, false, false),
                    allowed
                ),
                Action::PassThrough
            ));
            assert!(d.words.is_empty() && d.prefix().is_empty() && d.shown.is_none());
        }
    }

    #[test]
    fn commit_diff_avoids_full_word_delete() {
        let mut d = desktop("");
        d.press(KEY_O, key(KEY_O), true);
        d.press(KEY_APOSTROPHE, key(KEY_APOSTROPHE), true);
        assert_eq!(d.prefix(), "ö");
        d.words = vec!["özbek".into(), "ölka".into()];
        d.mark_shown(d.revision);
        // Umumiy prefiks "ö" saqlanib, faqat "zbek " qo'shiladi.
        assert_eq!(
            d.press(KEY_TAB, key(KEY_TAB), true),
            Action::Execute(vec![Output::Replace {
                delete_before: 0,
                text: "zbek ".into(),
            }])
        );
    }

    #[test]
    fn visible_page_sliding_window_and_accept_visible() {
        let mut d = desktop("old");
        d.press(KEY_S, key(KEY_S), true);
        d.words = (0..12).map(|i| format!("s{i}")).collect();
        d.mark_shown(d.revision);

        assert_eq!(d.visible_page(), (&d.words[0..5], None));
        // Up 0 -> 11 (oxirgi element, 5 qatorli oyna: s7..=s11)
        assert_eq!(d.press(KEY_UP, key(KEY_UP), true), Action::Execute(vec![]));
        assert_eq!(d.visible_page(), (&d.words[7..12], Some(4)));

        // Sichqoncha bilan 0-ko'rinadigan qatorni ("s7") bosish: "s" saqlanib "7 " qo'shiladi.
        assert_eq!(d.accept_visible(5), None);
        assert_eq!(
            d.accept_visible(0),
            Some(vec![Output::Replace {
                delete_before: 0,
                text: "7 ".into(),
            }])
        );
        assert!(d.words.is_empty());
        assert!(d.prefix().is_empty());
    }

    #[test]
    fn esc_resets_word_buffer_completely() {
        let mut d = desktop("");
        d.press(KEY_O, key(KEY_O), true);
        d.words = vec!["özbek".into()];
        d.mark_shown(d.revision);
        assert_eq!(d.press(KEY_ESC, key(KEY_ESC), true), Action::Execute(vec![]));
        assert!(d.words.is_empty());
        assert!(d.prefix().is_empty());
        // Engine ham tozalangani uchun keyingi `'` `ö` ga aylanmasligi kerak.
        assert_eq!(
            d.press(KEY_APOSTROPHE, key(KEY_APOSTROPHE), true),
            Action::PassThrough
        );
    }

    #[test]
    fn enter_kpenter_and_shift_enter_behavior() {
        for accept_code in [KEY_ENTER, KEY_KPENTER] {
            let mut d = desktop("old");
            d.press(KEY_A, key(KEY_A), true);
            d.words = vec!["aka".into(), "ari".into()];
            d.mark_shown(d.revision);
            // Navigatessiz Enter/KPEnter ilovaga o'tadi.
            assert_eq!(d.press(accept_code, key(accept_code), true), Action::PassThrough);

            // Navigatsiya bilan Enter/KPEnter tanlangan so'zni kiritadi.
            d.press(KEY_A, key(KEY_A), true);
            d.words = vec!["aka".into(), "ari".into()];
            d.mark_shown(d.revision);
            d.press(KEY_DOWN, key(KEY_DOWN), true);
            assert_eq!(
                d.press(accept_code, key(accept_code), true),
                Action::Execute(vec![Output::Replace {
                    delete_before: 0,
                    text: "ri ".into(),
                }])
            );
        }

        // Shift+Enter har doim buferni tozalab ilovaga o'tadi.
        let mut d = desktop("");
        d.press(KEY_O, key(KEY_O), true);
        d.words = vec!["özbek".into()];
        d.mark_shown(d.revision);
        let shift_enter = key(KEY_ENTER).with_modifiers(false, false, true);
        assert_eq!(d.press(KEY_ENTER, shift_enter, true), Action::PassThrough);
        assert!(d.words.is_empty());
        assert!(d.prefix().is_empty());
    }

    #[test]
    fn tab_reaches_engine_for_word_boundary_when_popup_hidden() {
        let mut d = desktop("no-suggestions");
        d.set_auto_capitalize(true);
        for c in [KEY_O, KEY_APOSTROPHE, KEY_Z, KEY_B, KEY_E, KEY_K] {
            d.press(c, key(c), true);
        }
        // Popup yopiq bo'lganda Tab `action::decide` ga yetib borib gap boshini katta qilishi kerak.
        assert_eq!(
            d.press(KEY_TAB, key(KEY_TAB), true),
            Action::Execute(vec![
                Output::Replace {
                    delete_before: 5,
                    text: "Özbek".into(),
                },
                Output::Insert("\t".into()),
            ])
        );
    }

    #[test]
    fn old_script_accepts_curly_apostrophes_and_clears_at_80_bytes() {
        let mut d = desktop("old");
        let mut curly = KeyEvent::char_down(0, 'ʻ');
        curly.ch = Some('ʻ');
        d.press(KEY_O, key(KEY_O), true);
        d.press(0, curly, true);
        assert_eq!(d.prefix(), "oʻ");

        let mut d = desktop("old");
        for _ in 0..80 {
            d.press(KEY_A, key(KEY_A), true);
        }
        assert_eq!(d.prefix().len(), 80);
        // 81-baytda prefiks tozalanadi (bloklanmaydi).
        d.press(KEY_A, key(KEY_A), true);
        assert!(d.prefix().is_empty());
        // Keyingi harf yana yig'iladi.
        d.press(KEY_B, key(KEY_B), true);
        assert_eq!(d.prefix(), "b");
    }

    #[test]
    fn pending_popup_grace_window_allows_fast_tab() {
        let mut d = desktop("old");
        d.press(KEY_A, key(KEY_A), true);
        d.words = vec!["aka".into(), "ari".into()];
        d.pending_since = Some(Instant::now());
        // `shown` hali kelmagan bo'lsa ham 150 ms ichida Tab qabul qiladi.
        assert_eq!(
            d.press(KEY_TAB, key(KEY_TAB), true),
            Action::Execute(vec![Output::Replace {
                delete_before: 0,
                text: "ka ".into(),
            }])
        );

        // 150 ms dan oshgan eskirgan pending oynada Tab ilovaga o'tadi.
        let mut d = desktop("old");
        d.press(KEY_A, key(KEY_A), true);
        d.words = vec!["aka".into()];
        d.pending_since = Some(Instant::now() - Duration::from_millis(200));
        assert_eq!(d.press(KEY_TAB, key(KEY_TAB), true), Action::PassThrough);
    }

    #[test]
    fn exceptions_disable_conversion_for_matching_app() {
        let mut d = desktop("");
        assert!(d.toggle_exception("org.gnome.Terminal"));
        assert!(d.set_active_app("org.gnome.terminal"));
        assert!(d.is_excluded());
        assert_eq!(d.osd_kind(), "excluded");

        d.press(KEY_O, key(KEY_O), true);
        assert_eq!(
            d.press(KEY_APOSTROPHE, key(KEY_APOSTROPHE), true),
            Action::PassThrough
        );

        assert!(d.toggle_exception("org.gnome.Terminal"));
        assert!(!d.is_excluded());
        assert_eq!(d.osd_kind(), "active_new");
    }
}
