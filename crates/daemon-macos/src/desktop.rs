//! Takliflar faqat joriy maydondagi ko'rinadigan so'zga tegishli.
use crate::completion::{commit_diff, Dictionary};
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
    selected: usize,
    navigated: bool,
}
impl Desktop {
    pub fn new(state: DaemonState, dictionary: Option<Dictionary>) -> Self {
        Self {
            state,
            dictionary,
            scope: 0,
            prefix: String::new(),
            rows: vec![],
            selected: 0,
            navigated: false,
        }
    }
    pub fn reset(&mut self) {
        self.state.engine.reset_word();
        self.prefix.clear();
        self.dismiss_suggestions();
    }
    pub fn dismiss_suggestions(&mut self) {
        self.rows.clear();
        self.selected = 0;
        self.navigated = false;
    }
    /// Joriy ko‘rinishdagi 5 tagacha taklifni va tanlangan qatorning nisbiy indeksini qaytaradi.
    ///
    /// Windows bilan bir xil siljiydigan oyna (`(selected + 1).saturating_sub(count)`)
    /// ishlatiladi, shunda pastga/yuqoriga yurishda oyna balandligi o‘zgarmasdan qoladi.
    pub fn visible_page(&self) -> (&[String], Option<usize>) {
        const PAGE: usize = 5;
        if self.rows.is_empty() {
            return (&[], None);
        }
        let count = PAGE.min(self.rows.len());
        let selected = self.selected.min(self.rows.len() - 1);
        let start = (selected + 1).saturating_sub(count);
        let rel = self.navigated.then_some(selected - start);
        (&self.rows[start..start + count], rel)
    }
    /// Ko‘rinib turgan oynadagi `index` (0..5) taklifni bosib tanlaydi va minimal almashtirish buyrug‘ini qaytaradi.
    pub fn accept_visible(&mut self, index: usize) -> Option<Vec<Output>> {
        let (page, _) = self.visible_page();
        let word = page.get(index)?.clone();
        let (delete_before, text) = commit_diff(&self.prefix, &word);
        self.reset();
        Some(vec![Output::Replace {
            delete_before,
            text,
        }])
    }
    /// Gap boshida katta harf qoidasini joriy yadroda darhol yangilaydi.
    pub fn set_auto_capitalize(&mut self, enabled: bool) {
        self.state.engine.set_auto_capitalize(enabled);
    }
    #[cfg(test)]
    pub fn display(&self) -> String {
        let (page, selected) = self.visible_page();
        page.iter()
            .enumerate()
            .map(|(i, w)| {
                if selected == Some(i) {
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
                    self.selected = if code == 125 {
                        (self.selected + 1) % len
                    } else {
                        (self.selected + len - 1) % len
                    };
                    self.navigated = true;
                    return Action::Execute(vec![]);
                }
                53 => {
                    // Windows bilan bir xil: Esc takliflarni ham, yarim qolgan so‘z buferini ham tozalaydi.
                    self.reset();
                    return Action::Execute(vec![]);
                }
                48 | 36 | 76 if code == 48 || self.navigated => {
                    let idx = self.selected.min(len - 1);
                    if let Some(word) = self.rows.get(idx).cloned() {
                        let (delete_before, text) = commit_diff(&self.prefix, &word);
                        self.reset();
                        return Action::Execute(vec![Output::Replace {
                            delete_before,
                            text,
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
        self.selected = 0;
        self.navigated = false;
        let old = flags & OLD != 0;
        let act = if old {
            if e.vk == vk::BACK {
                self.prefix.pop();
            } else if let Some(c) = e.ch.filter(|c| c.is_alphabetic() || "'ʻʼ’‘".contains(*c))
            {
                // Windows bilan bir xil: 80 baytdan oshganda prefiks tozalanadi.
                if self.prefix.len() < 80 {
                    self.prefix.push(c);
                } else {
                    self.prefix.clear();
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
        d.selected = 0;
        d.navigated = true;
        d.dismiss_suggestions();
        assert_eq!(d.key(1, &key(48), 48), Action::PassThrough);
    }
    #[test]
    fn page_follows_selection() {
        let mut d = desktop();
        d.rows = (0..12).map(|i| format!("s{i}")).collect();
        // Boshlang‘ich holatda 0-indeks faol, lekin navigated=false (Tab belgisi).
        assert_eq!(d.visible_page(), (&d.rows[0..5], None));

        // Yuqoriga bosilganda oxirgi elementga (s11) o‘tadi va oyna 5 ta qatorni saqlab qoladi.
        d.key(1, &key(126), 126);
        assert_eq!(d.display(), "s7     s8     s9     s10     ▶ s11");
        assert_eq!(d.visible_page(), (&d.rows[7..12], Some(4)));

        // Pastga bosilganda s0 ga qaytadi.
        d.key(1, &key(125), 125);
        assert!(d.display().starts_with("▶ s0"));
        assert_eq!(d.visible_page(), (&d.rows[0..5], Some(0)));

        // 5 marta pastga: s5 tanlanadi, siljiydigan oyna s1..=s5 (5 qator) bo‘ladi.
        for _ in 0..5 {
            d.key(1, &key(125), 125);
        }
        assert_eq!(d.visible_page(), (&d.rows[1..6], Some(4)));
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
        // Birinchi Down 0 -> 1 ("ölka") ga o‘tadi; Up 0 -> len-1 ("ölka") ga o‘tadi.
        for (arrow, accept, expected_delete, expected_text) in [
            (None, 48, 0, "zbek "),
            (Some(126), 36, 0, "lka "),
            (Some(125), 76, 0, "lka "),
        ] {
            let mut d = desktop();
            if let Some(a) = arrow {
                assert_eq!(d.key(1, &key(a), a), Action::Execute(vec![]));
                assert!(d.display().contains('▶'));
            }
            assert_eq!(
                d.key(1, &key(accept), accept),
                Action::Execute(vec![Output::Replace {
                    delete_before: expected_delete,
                    text: expected_text.into()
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
        // Esc takliflarni ham, so‘z buferi va prefiksni ham tozalaydi (INP-5).
        let mut d = Desktop::new(DaemonState::new(), None);
        d.key(u64::from(POWER), &KeyEvent::char_down(79, 'o'), 31);
        d.rows = vec!["özbek".into()];
        assert_eq!(d.key(u64::from(POWER), &key(53), 53), Action::Execute(vec![]));
        assert!(d.rows.is_empty());
        assert!(d.prefix.is_empty());
        assert_eq!(d.key(u64::from(POWER), &key(48), 48), Action::PassThrough);
        // Engine buferi tozalangani uchun keyingi `'` `o'` → `ö` ga aylanmasligi kerak.
        assert_eq!(
            d.key(u64::from(POWER), &KeyEvent::char_down(0, '\''), 39),
            Action::PassThrough
        );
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
    #[test]
    fn visible_page_tracks_sliding_window_and_relative_selection() {
        let mut d = desktop();
        d.rows = (0..12).map(|i| format!("s{i}")).collect();

        let (page0, sel0) = d.visible_page();
        assert_eq!(page0, &["s0", "s1", "s2", "s3", "s4"]);
        assert_eq!(sel0, None);

        // Birinchi Down 1-indeksga (s1) o‘tadi.
        d.key(1, &key(125), 125);
        assert_eq!(d.visible_page(), (&d.rows[0..5], Some(1)));

        // Yuqoriga bosilganda s0 -> oxirgi elementga (s11, 5 qatorli oyna: s7..s12) o‘tadi.
        d.key(1, &key(126), 126);
        assert_eq!(d.visible_page(), (&d.rows[0..5], Some(0)));
        d.key(1, &key(126), 126);
        let (page_end, sel_end) = d.visible_page();
        assert_eq!(page_end, &["s7", "s8", "s9", "s10", "s11"]);
        assert_eq!(sel_end, Some(4));

        // Bo'sh ro'yxatda bo'sh slice qaytadi.
        d.dismiss_suggestions();
        assert_eq!(d.visible_page(), (&[][..], None));
    }
    #[test]
    fn accept_visible_uses_minimal_common_prefix_diff() {
        let mut d = desktop();
        d.prefix = "öz".into();
        d.rows = vec!["özbek".into(), "özbekiston".into(), "olma".into()];

        // Umumiy prefiks "öz" o‘chirilmasdan faqat "bek " qo‘shiladi (INP-7).
        assert_eq!(
            d.accept_visible(0),
            Some(vec![Output::Replace {
                delete_before: 0,
                text: "bek ".into(),
            }])
        );
        assert!(d.rows.is_empty());
        assert!(d.prefix.is_empty());
        assert_eq!(d.selected, 0);
        assert!(!d.navigated);

        // Umumiy prefiks bo‘lmaganda butun prefiks almashtiriladi.
        d.prefix = "ozb".into();
        d.rows = vec!["özbek".into()];
        assert_eq!(
            d.accept_visible(0),
            Some(vec![Output::Replace {
                delete_before: 3,
                text: "özbek ".into(),
            }])
        );

        // Siljiydigan oynada (s7..s11) bosish va chegaradan tashqari indeksni tekshirish.
        d.prefix = "s".into();
        d.rows = (0..12).map(|i| format!("s{i}")).collect();
        d.key(1, &key(126), 126); // selected = 11, oyna: ["s7", "s8", "s9", "s10", "s11"]
        assert_eq!(d.accept_visible(5), None);
        assert_eq!(
            d.accept_visible(0),
            Some(vec![Output::Replace {
                delete_before: 0,
                text: "7 ".into(),
            }])
        );
        assert!(d.rows.is_empty());
    }
    #[test]
    fn old_script_prefix_clears_at_80_bytes() {
        let mut d = Desktop::new(DaemonState::new(), None);
        let scope = u64::from(POWER | OLD);
        for _ in 0..80 {
            d.key(scope, &KeyEvent::char_down(65, 'a'), 0);
        }
        assert_eq!(d.prefix.len(), 80);
        // 81-bayt kelganda Windows bilan bir xil tarzda prefiks tozalanadi (INP-17).
        d.key(scope, &KeyEvent::char_down(65, 'a'), 0);
        assert!(d.prefix.is_empty());
    }
    #[test]
    fn set_auto_capitalize_updates_live_engine() {
        let mut d = Desktop::new(DaemonState::new(), None);
        d.set_auto_capitalize(true);
        // Gap boshida `o'zbek ` -> so'z chegarasida `Özbek ` bo'lishi kerak.
        for ch in "o'zbek".chars() {
            d.key(u64::from(POWER), &KeyEvent::char_down(0, ch), 0);
        }
        assert_eq!(
            d.key(u64::from(POWER), &KeyEvent::char_down(0x20, ' '), 49),
            Action::Execute(vec![
                Output::Replace {
                    delete_before: 5,
                    text: "Özbek".into(),
                },
                Output::Insert(" ".into()),
            ])
        );

        let mut d_off = Desktop::new(DaemonState::new(), None);
        d_off.set_auto_capitalize(false);
        for ch in "o'zbek".chars() {
            d_off.key(u64::from(POWER), &KeyEvent::char_down(0, ch), 0);
        }
        assert_eq!(
            d_off.key(u64::from(POWER), &KeyEvent::char_down(0x20, ' '), 49),
            Action::PassThrough
        );
    }
}
