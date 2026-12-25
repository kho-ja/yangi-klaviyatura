//! Takliflar faqat joriy maydondagi ko'rinadigan so'zga tegishli.
use crate::completion::Dictionary;
use yangi_klaviyatura_core::Output;
use yangi_klaviyatura_daemon_common::action::{self, vk, Action, DaemonState, KeyEvent};

pub const POWER: u32 = 1;
pub const OLD: u32 = 2;
pub const SUGGEST: u32 = 4;
pub const MODEL: u32 = 8;

pub struct Desktop {
    state: DaemonState,
    dictionary: Option<Dictionary>,
    scope: u64,
    prefix: String,
    rows: Vec<String>,
    selected: Option<usize>,
}
impl Desktop {
    pub fn new(state: DaemonState, dictionary: Option<Dictionary>) -> Self {
        Self {
            state,
            dictionary,
            scope: 0,
            prefix: String::new(),
            rows: vec![],
            selected: None,
        }
    }
    pub fn reset(&mut self) {
        self.state.engine.reset_word();
        self.prefix.clear();
        self.dismiss_suggestions();
    }
    pub fn dismiss_suggestions(&mut self) {
        self.rows.clear();
        self.selected = None;
    }
    pub fn display(&self) -> String {
        const PAGE: usize = 5;
        let start = self.selected.unwrap_or(0) / PAGE * PAGE;
        self.rows
            .iter()
            .enumerate()
            .skip(start)
            .take(PAGE)
            .map(|(i, w)| {
                if self.selected == Some(i) {
                    format!("▶ {w}")
                } else {
                    w.clone()
                }
            })
            .collect::<Vec<_>>()
            .join("     ")
    }
    pub fn key(&mut self, scope: u64, e: &KeyEvent, code: u16) -> Action {
        let flags = scope as u32;
        if self.scope != scope {
            self.reset();
            self.scope = scope;
            self.state.engine.set_model_enabled(flags & MODEL != 0);
        }
        if flags & POWER == 0
            || e.ctrl
            || e.alt
            || (e.shift && matches!(code, 36 | 48 | 76 | 123..=126))
        {
            self.reset();
            return Action::PassThrough;
        }
        if !self.rows.is_empty() {
            let len = self.rows.len();
            match code {
                125 | 126 => {
                    let next = if code == 125 {
                        self.selected.map_or(0, |i| (i + 1) % len)
                    } else {
                        self.selected.map_or(len - 1, |i| (i + len - 1) % len)
                    };
                    self.selected = Some(next);
                    return Action::Execute(vec![]);
                }
                53 => {
                    self.rows.clear();
                    self.selected = None;
                    return Action::Execute(vec![]);
                }
                48 | 36 | 76 if code == 48 || self.selected.is_some() => {
                    if let Some(text) = self.rows.get(self.selected.unwrap_or(0)).cloned() {
                        let delete_before = self.prefix.chars().count();
                        self.reset();
                        return Action::Execute(vec![Output::Replace {
                            delete_before,
                            text: format!("{text} "),
                        }]);
                    }
                }
                _ => {}
            }
        }
        if e.ch.is_none() && e.vk != vk::BACK {
            self.reset();
            return Action::PassThrough;
        }
        self.selected = None;
        let old = flags & OLD != 0;
        let act = if old {
            if e.vk == vk::BACK {
                self.prefix.pop();
            } else if let Some(c) = e.ch.filter(|c| c.is_alphabetic() || "'ʻʼ’‘".contains(*c))
            {
                if self.prefix.len() < 81 {
                    self.prefix.push(c);
                }
            } else {
                self.prefix.clear();
            }
            Action::PassThrough
        } else {
            let act = action::decide(e, &mut self.state);
            self.prefix = self.state.engine.completion_prefix().to_owned();
            act
        };
        self.rows = if flags & SUGGEST != 0 {
            self.dictionary
                .as_ref()
                .map(|d| d.words(&self.prefix, old))
                .unwrap_or_default()
        } else {
            vec![]
        };
        act
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn desktop() -> Desktop {
        let mut d = Desktop::new(DaemonState::new(), None);
        d.scope = 1;
        d.prefix = "ö".into();
        d.rows = vec!["özbek".into(), "ölka".into()];
        d
    }
    fn key(code: u16) -> KeyEvent {
        KeyEvent::special_down(crate::keymap::cg_keycode_to_vk(code))
    }
    #[test]
    fn hidden_popup_keeps_tab_for_the_application() {
        let mut d = desktop();
        d.scope = 1;
        d.rows = vec!["özbek".into()];
        d.selected = Some(0);
        d.dismiss_suggestions();
        assert_eq!(d.key(1, &key(48), 48), Action::PassThrough);
    }
    #[test]
    fn page_follows_selection() {
        let mut d = desktop();
        d.rows = (0..12).map(|i| format!("s{i}")).collect();
        assert_eq!(d.display().split_whitespace().count(), 5);
        d.key(1, &key(126), 126);
        assert_eq!(d.display(), "s10     ▶ s11");
        d.key(1, &key(125), 125);
        assert!(d.display().starts_with("▶ s0"));
        for _ in 0..5 {
            d.key(1, &key(125), 125);
        }
        assert!(d.display().starts_with("▶ s5"));
        assert_eq!(
            d.key(1, &key(48), 48),
            Action::Execute(vec![Output::Replace {
                delete_before: 1,
                text: "s5 ".into()
            }])
        );
    }
    #[test]
    fn tab_and_navigated_return() {
        for (arrow, accept, word) in [
            (None, 48, "özbek"),
            (Some(126), 36, "ölka"),
            (Some(125), 76, "özbek"),
        ] {
            let mut d = desktop();
            if let Some(a) = arrow {
                assert_eq!(d.key(1, &key(a), a), Action::Execute(vec![]));
                assert!(d.display().contains('▶'));
            }
            assert_eq!(
                d.key(1, &key(accept), accept),
                Action::Execute(vec![Output::Replace {
                    delete_before: 1,
                    text: format!("{word} ")
                }])
            );
            assert!(d.rows.is_empty());
        }
    }
    #[test]
    fn return_escape_and_focus() {
        for (scope, code) in [(1, 36), (17, 48), (0, 48), (1, 123)] {
            let mut d = desktop();
            assert_eq!(d.key(scope, &key(code), code), Action::PassThrough);
            assert!(d.rows.is_empty());
        }
        let mut d = desktop();
        assert_eq!(d.key(1, &key(53), 53), Action::Execute(vec![]));
        assert_eq!(d.key(1, &key(48), 48), Action::PassThrough);
    }
    #[test]
    #[ignore = "YANGI_KLAVIYATURA_DATA ichida suggestions.bin kerak"]
    fn real_dictionary_pages() {
        let data = std::path::PathBuf::from(std::env::var_os("YANGI_KLAVIYATURA_DATA").unwrap());
        let dict = Dictionary::load(&data.join("suggestions.bin")).unwrap();
        for (old, expected) in [(false, "özbek"), (true, "o'zbek")] {
            assert!(dict.words("ozb", old).iter().any(|w| w == expected));
            let mut d = desktop();
            d.rows = dict.words("o", old);
            assert_eq!(d.rows.len(), 20);
            d.key(1, &key(126), 126);
            assert!(d.display().contains(&format!("▶ {}", d.rows[19])));
        }
    }
    #[test]
    fn first_letter_uses_local_index_in_both_modes() {
        let path = std::env::temp_dir().join(format!("yk-mac-first-{}.bin", std::process::id()));
        let rows = ["salom", "savat", "suv", "soat", "sariq", "söz"];
        let entries = rows
            .into_iter()
            .enumerate()
            .map(|(i, w)| (w.to_owned(), i as u64 + 1))
            .collect();
        yangi_klaviyatura_engine::lexicon::write_binary_lexicon(&entries, &path).unwrap();
        let mut d = Desktop::new(DaemonState::new(), Some(Dictionary::load(&path).unwrap()));
        for (mode, first) in [(POWER | SUGGEST, "söz"), (POWER | SUGGEST | OLD, "so'z")] {
            d.key(mode.into(), &KeyEvent::char_down(83, 's'), 1);
            assert_eq!(d.rows.len(), rows.len());
            assert_eq!(d.display().split_whitespace().count(), 5);
            assert_eq!(d.rows[0], first);
        }
        d.key(POWER.into(), &KeyEvent::char_down(83, 's'), 1);
        assert!(d.rows.is_empty());
        drop(d);
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn focus_change_discards_partial_word() {
        for next in [257, 0] {
            let mut d = Desktop::new(DaemonState::new(), None);
            d.key(u64::from(POWER | MODEL), &KeyEvent::char_down(79, 'o'), 31);
            if next == 0 {
                d.key(0, &KeyEvent::char_down(83, 's'), 1);
            }
            d.key(
                next | u64::from(POWER | MODEL),
                &KeyEvent::char_down(65, 'a'),
                0,
            );
            assert_eq!(d.prefix, "a");
        }
    }
    #[test]
    fn old_and_power_are_independent() {
        let mut d = desktop();
        for mode in [3, 0, 1] {
            d.key(mode, &KeyEvent::char_down(79, 'o'), 31);
            let a = d.key(mode, &KeyEvent::char_down(0, '\''), 39);
            assert_eq!(matches!(a, Action::Execute(_)), mode == 1);
        }
    }
}
