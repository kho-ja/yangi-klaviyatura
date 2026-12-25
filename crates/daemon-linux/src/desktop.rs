//! Fokus yo'qolganda eski maydondagi so'zni va tanlovni darhol unutamiz.
use crate::{completion::Dictionary, keymap::*};
use yangi_klaviyatura_core::Output;
use yangi_klaviyatura_daemon_common::action::{self, Action, DaemonState, KeyEvent};

pub struct Desktop {
    pub state: DaemonState,
    pub old: bool,
    pub suggest: bool,
    pub seen: bool,
    pub words: Vec<String>,
    pub selected: usize,
    pub revision: u64,
    pub shown: Option<u64>,
    navigated: bool,
    raw: String,
    blocked: bool,
    dictionary: Option<Dictionary>,
}

impl Desktop {
    pub fn new(mut state: DaemonState, dictionary: Option<Dictionary>, settings: &str) -> Self {
        let mut old = false;
        let mut suggest = true;
        let mut seen = false;
        for line in settings.lines() {
            match line {
                "off" => state.enabled = false,
                "old" => old = true,
                "no-suggestions" => suggest = false,
                "no-model" => state.engine.set_model_enabled(false),
                "seen" => seen = true,
                _ => {}
            }
        }
        Self {
            state,
            old,
            suggest,
            seen,
            words: vec![],
            selected: 0,
            revision: 0,
            shown: None,
            navigated: false,
            raw: String::new(),
            blocked: false,
            dictionary,
        }
    }
    pub fn settings(&self) -> String {
        [
            (self.old, "old"),
            (!self.state.enabled, "off"),
            (!self.suggest, "no-suggestions"),
            (!self.state.engine.model_enabled(), "no-model"),
            (self.seen, "seen"),
        ]
        .into_iter()
        .filter_map(|(on, s)| on.then_some(s))
        .collect::<Vec<_>>()
        .join("\n")
    }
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
            "seen" => self.seen = true,
            _ => return false,
        }
        self.reset();
        true
    }
    pub fn reset(&mut self) {
        self.state.engine.reset_word();
        self.raw.clear();
        self.blocked = false;
        self.clear();
    }
    fn clear(&mut self) {
        self.navigated = false;
        self.words.clear();
        self.selected = 0;
        self.shown = None;
        self.revision = self.revision.wrapping_add(1);
    }
    fn prefix(&self) -> &str {
        if self.old {
            &self.raw
        } else {
            self.state.engine.completion_prefix()
        }
    }
    pub fn press(&mut self, code: u16, event: KeyEvent, editable: bool) -> Action {
        if !editable || !self.state.enabled || event.ctrl || event.alt {
            self.reset();
            return Action::PassThrough;
        }
        if !event.shift && !self.words.is_empty() && self.shown == Some(self.revision) {
            match code {
                KEY_UP | KEY_DOWN => {
                    self.navigated = true;
                    let n = self.words.len();
                    self.selected = (self.selected + if code == KEY_UP { n - 1 } else { 1 }) % n;
                    return Action::Execute(vec![]);
                }
                KEY_TAB | KEY_ENTER if code == KEY_TAB || self.navigated => {
                    let output = Output::Replace {
                        delete_before: self.prefix().chars().count(),
                        text: format!("{} ", self.words[self.selected]),
                    };
                    self.reset();
                    return Action::Execute(vec![output]);
                }
                1 => {
                    self.clear();
                    return Action::Execute(vec![]);
                }
                _ => {}
            }
        }
        self.clear();
        if code == KEY_TAB || (event.ch.is_none() && code != KEY_BACKSPACE) {
            self.reset();
            return Action::PassThrough;
        }
        let action = if self.old {
            match event.ch {
                Some(c) if c.is_ascii_alphabetic() || c == '\'' => {
                    if self.raw.len() < 80 {
                        self.raw.push(c)
                    } else {
                        self.blocked = true
                    }
                }
                Some(c) => {
                    self.raw.clear();
                    self.blocked = !c.is_whitespace()
                }
                None => {
                    self.raw.pop();
                }
            }
            Action::PassThrough
        } else {
            action::decide(&event, &mut self.state)
        };
        if self.suggest && !self.blocked && !self.prefix().is_empty() {
            if let Some(dict) = &self.dictionary {
                self.words = dict.words(self.prefix(), self.old);
            }
        }
        action
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn key(code: u16) -> KeyEvent {
        let mut e = KeyEvent::special_down(evdev_code_to_vk(code));
        e.ch = evdev_code_to_char(code, false, false);
        e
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
    fn independent_switches() {
        let mut d = Desktop::new(DaemonState::new(), None, "");
        for cmd in ["power", "alphabet", "model", "suggest", "seen"] {
            assert!(d.command(cmd));
        }
        let mut d = Desktop::new(DaemonState::new(), None, &d.settings());
        assert!(d.old && !d.state.enabled && !d.suggest && d.seen);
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
        for (editable, ctrl) in [(false, false), (true, true)] {
            let mut d = Desktop::new(DaemonState::new(), None, "old");
            d.press(KEY_A, key(KEY_A), true);
            d.words = vec!["aka".into()];
            d.shown = Some(d.revision);
            assert!(matches!(
                d.press(
                    KEY_TAB,
                    key(KEY_TAB).with_modifiers(ctrl, false, false),
                    editable
                ),
                Action::PassThrough
            ));
            assert!(d.words.is_empty() && d.prefix().is_empty() && d.shown.is_none());
        }
    }
    #[test]
    fn enter_requires_current_navigation() {
        for (navigate, stale) in [(false, false), (true, true), (true, false)] {
            let mut d = Desktop::new(DaemonState::new(), None, "old");
            d.press(KEY_A, key(KEY_A), true);
            d.words = vec!["aka".into(), "ari".into()];
            d.shown = Some(d.revision);
            if navigate {
                d.press(KEY_DOWN, key(KEY_DOWN), true);
            }
            if stale {
                d.shown = None;
            }
            let result = d.press(KEY_ENTER, key(KEY_ENTER), true);
            if navigate && !stale {
                assert!(
                    matches!(result,Action::Execute(ref v) if v==&[Output::Replace{delete_before:1,text:"ari ".into()}])
                );
            } else {
                assert!(matches!(result, Action::PassThrough));
            }
        }
    }
    #[test]
    fn visible_only() {
        let mut d = Desktop::new(DaemonState::new(), None, "old");
        d.press(KEY_A, key(KEY_A), true);
        d.words = vec!["aka".into(), "ari".into()];
        assert!(matches!(
            d.press(KEY_TAB, key(KEY_TAB), true),
            Action::PassThrough
        ));
        d.press(KEY_A, key(KEY_A), true);
        d.words = vec!["aka".into(), "ari".into()];
        d.shown = Some(d.revision);
        d.press(KEY_UP, key(KEY_UP), true);
        assert_eq!(d.selected, 1);
        d.press(KEY_DOWN, key(KEY_DOWN), true);
        assert_eq!(d.selected, 0);
        assert!(
            matches!(d.press(KEY_TAB,key(KEY_TAB),true),Action::Execute(ref v) if v==&[Output::Replace{delete_before:1,text:"aka ".into()}])
        );
        assert!(d.words.is_empty());
    }
}
