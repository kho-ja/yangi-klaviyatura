//! Platforma qatlamining qaror mantiqi — Win32 dan butunlay mustaqil.
//!
//! Bu modul faqat **kirish hodisasi** va **holat**ni oladi, chiqishda
//! **harakat** qaytaradi. Shu sabab u Windows'siz test qilinadi.
//!
//! Nima uchun ajratilgan: platforma qatlamida testlar yo'q edi, va aynan
//! u yerda (yuborilgan belgilar filtri, modifier gate, kursor harakati,
//! backspace) kuzatilgan buzilishlar kelib chiqqan. Qaror mantiqi
//! platformadan ajratilganda u testlanadi — va kelajakda Linux/macOS
//! qatlamlari ham aynan shu funksiyani ishlatadi.

use yangi_klaviyatura_core::Output;
use yangi_klaviyatura_engine::Engine;

/// Standart Windows virtual key kodlari.
///
/// Ataylab yoziladi, shunda bu modul Windows API'siga bog'liq bo'lmaydi
/// va hamma platformada bir xil ishlaydi.
pub mod vk {
    pub const A: u32 = 0x41;
    pub const BACK: u32 = 0x08;
    pub const END: u32 = 0x23;
    pub const HOME: u32 = 0x24;
    pub const LEFT: u32 = 0x25;
    pub const UP: u32 = 0x26;
    pub const RIGHT: u32 = 0x27;
    pub const DOWN: u32 = 0x28;
    pub const DELETE: u32 = 0x2E;
    /// Y — yoqish/o'chirish kombinatsiyasining tugmasi (Ctrl+Alt+Y).
    pub const Y: u32 = 0x59;
}

/// Shift bilan bosilganda to'g'ridan-to'g'ri yoziladigan yangi harf.
///
/// Bu zaxira yo'l `sh`/`ch` so'z chegarasidagi avtomatik qarordan mustaqil:
/// tugma yutiladi, Unicode harf yuboriladi va engine so'z holati tozalanadi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FallbackKey {
    pub vk: u32,
    pub output: char,
}

/// Klaviatura hodisasi — platformaga bog'liq bo'lmagan ko'rinish.
#[derive(Debug, Clone, Copy)]
pub struct KeyEvent {
    /// Virtual key kodi.
    pub vk: u32,
    /// Tugma bosilganmi (bosilgan bo'lsa `true`).
    pub down: bool,
    /// Boshqa dastur tomonidan yuborilgan belgimi (bizning o'z
    /// yuborganlarimiz ham shunday belgilanadi).
    pub injected: bool,
    /// Ctrl bosilgan holda.
    pub ctrl: bool,
    /// Alt bosilgan holda.
    pub alt: bool,
    /// Shift bosilgan holda.
    pub shift: bool,
    /// Joriy klaviatura layoutiga ko'ra belgi (`None` — belgi yo'q).
    pub ch: Option<char>,
}

/// Modifier holatini qo'shish (platforma qatlami `GetAsyncKeyState` dan oladi).
impl KeyEvent {
    pub fn with_modifiers(mut self, ctrl: bool, alt: bool, shift: bool) -> Self {
        self.ctrl = ctrl;
        self.alt = alt;
        self.shift = shift;
        self
    }

    /// Belgi boshqa dastur tomonidan yuborilganmi belgilaydi.
    pub fn with_injected(mut self, injected: bool) -> Self {
        self.injected = injected;
        self
    }
}

impl KeyEvent {
    /// Oddiy belgi bosilgan hodisa.
    pub fn char_down(vk: u32, ch: char) -> Self {
        Self {
            vk,
            down: true,
            injected: false,
            ctrl: false,
            alt: false,
            shift: false,
            ch: Some(ch),
        }
    }

    /// Maxsus tugma (backspace, kursor va h.k.).
    pub fn special_down(vk: u32) -> Self {
        Self {
            vk,
            down: true,
            injected: false,
            ctrl: false,
            alt: false,
            shift: false,
            ch: None,
        }
    }

    /// Tugma qo'yilgan hodisa.
    pub fn up(vk: u32) -> Self {
        Self {
            vk,
            down: false,
            injected: false,
            ctrl: false,
            alt: false,
            shift: false,
            ch: None,
        }
    }
}

/// Daemonning o'zgaruvchan holati.
pub struct DaemonState {
    /// Konvertatsiya yadrosi.
    pub engine: Engine,
    /// Vosita yoqilganmi.
    pub enabled: bool,
    /// T6: foydalanuvchi sozlagan Shift+harf → yangi harf qoidalari.
    fallback_keys: Vec<FallbackKey>,
    /// Y tugmasi bosilib turibdimi — bitta bosilish bitta almashuv
    /// beradi (klaviatura takrori vositani bir necha marta
    /// almashtirmasin).
    y_held: bool,
}

impl Default for DaemonState {
    fn default() -> Self {
        Self::new()
    }
}

impl DaemonState {
    /// Tray va tezkor tugma uchun umumiy holat almashinuvi.
    pub fn toggle(&mut self) -> bool {
        self.enabled = !self.enabled;
        self.engine.reset_word();
        self.enabled
    }

    pub fn new() -> Self {
        Self {
            engine: Engine::new(),
            enabled: true,
            fallback_keys: Vec::new(),
            y_held: false,
        }
    }

    /// Tayyor yadro bilan holat (model va lug'at yuklangan).
    pub fn with_engine(engine: Engine) -> Self {
        Self {
            engine,
            enabled: true,
            fallback_keys: Vec::new(),
            y_held: false,
        }
    }

    /// T6 sozlamalarini biriktiradi. Takror virtual tugmalar bu yerda emas,
    /// `settings` parserida rad qilinadi.
    pub fn set_fallback_keys(&mut self, keys: Vec<FallbackKey>) {
        self.fallback_keys = keys;
    }
}

/// Platforma qatlami bajaradigan harakat.
#[derive(Debug, PartialEq)]
pub enum Action {
    /// Belgi o'z holicha o'tib ketadi (konvertatsiya yo'q).
    PassThrough,
    /// Voqeaga tegilmaydi — bizning yuborgan belgimiz yoki boshqa holat.
    Ignore,
    /// Tugma yutiladi va ko'rsatilgan buyruqlar bajariladi.
    Execute(Vec<Output>),
}

/// Klaviatura hodisasiga qarab harakatni belgilaydi.
///
/// Bu — platforma qatlamining **yagona** qaror nuqtasi. Platforma kodi
/// faqat Win32 hodisasini [`KeyEvent`] ga aylantiradi va qaytgan
/// [`Action`] ni bajaradi.
pub fn decide(event: &KeyEvent, state: &mut DaemonState) -> Action {
    // Boshqa dastur yuborgan belgi (va bizning o'z yuborganlarimiz ham) —
    // chetlab o'tamiz, aks holda konvertatsiya o'zini takror qilardi.
    if event.injected {
        return Action::Ignore;
    }

    // --- Ctrl+Alt+Y: yoqish/o'chirish ---
    // Y tugmasi bosilishi ham, qo'yilishi ham alohida kuzatiladi: bitta
    // bosilish bitta almashuv beradi. `y_held` tekshiruvi bo'lmasa,
    // foydalanuvchi tugmani ushlab turganda klaviatura takrori (autorepeat)
    // vositani bir necha marta bir ketda almashtirdi.
    // `!event.shift` sharti Ctrl+Alt+Shift+Y kabi boshqa ilova yorliqlarini
    // buzmaslik uchun kerak.
    if event.vk == vk::Y && (!event.down || (event.ctrl && event.alt && !event.shift)) {
        if event.down {
            if event.ctrl && event.alt && !event.shift && !state.y_held {
                state.toggle();
                state.y_held = true;
            }
        } else {
            state.y_held = false;
        }
        return Action::PassThrough;
    }

    if !state.enabled || !event.down {
        return Action::PassThrough;
    }

    // --- Backspace ---
    // Avval avtomatik to'g'rilgan so'zni qaytarish, keyin oddiy o'chirish.
    if event.vk == vk::BACK {
        if let Some(output) = state.engine.try_undo() {
            return Action::Execute(vec![output]);
        }
        state.engine.backspace();
        return Action::PassThrough;
    }

    // --- Kursor / kalitar tugmalari ---
    // Kursor ko'chirildi — joriy so'z to'xtaydi (biz kursor holatini
    // boshqaramiz, shuning uchun to'g'ri belgini aniqlay olmaymiz).
    if is_navigation(event.vk) {
        state.engine.reset_word();
        return Action::PassThrough;
    }


    // Ctrl/Alt bilan birga bosilgan tugmalar — ilova shortcut'lari.
    // Ulariga tegilmaydi.
    if event.ctrl || event.alt {
        return Action::PassThrough;
    }

    // --- T6: Shift zaxira tugmasi ---
    // Avtomatik `sh`/`ch` qoidasi bilan birga ishlamasligi uchun tugmani
    // shu yerning o'zida yutamiz, bevosita Unicode harfni yuboramiz va
    // so'z holatini tozalaymiz.
    if event.shift {
        if let Some(target_vk) = fallback_vk(event) {
            if let Some(entry) = state.fallback_keys.iter().find(|entry| entry.vk == target_vk) {
                state.engine.reset_word();
                return Action::Execute(vec![Output::Insert(entry.output.to_string())]);
            }
        }
    }

    let Some(ch) = event.ch else {
        return Action::PassThrough;
    };

    let outputs = state.engine.push(ch);
    // Faqat biror narsa **almashtirilganda** tugmani yutamiz; aks holda
    // belgi o'z holicha o'tib ketadi.
    if outputs.iter().any(|o| matches!(o, Output::Replace { .. })) {
        Action::Execute(outputs)
    } else {
        Action::PassThrough
    }
}

/// Shift-zaxira tugmasini moslashtirish uchun virtual key kodini aniqlaydi.
///
/// QWERTY bo'lmagan lotin tartiblarida (Dvorak, Colemak, AZERTY) jismoniy tugma kodi
/// emas, haqiqiy lotin harfi ishlashi uchun `event.ch` ustuvor olinadi; kirill yoki
/// boshqa lotin bo'lmagan belgilar esa zaxira qoidani noto'g'ri ishga tushirmasligi
/// uchun rad etiladi.
fn fallback_vk(event: &KeyEvent) -> Option<u32> {
    match event.ch {
        Some(ch) if ch.is_ascii_alphabetic() => Some(ch.to_ascii_uppercase() as u32),
        Some(_) => None,
        None => Some(event.vk),
    }
}

/// Kursor yoki o'chirish tugmalari — joriy so'zni to'xtatadi.
fn is_navigation(vk: u32) -> bool {
    matches!(
        vk,
        vk::DELETE
            | vk::LEFT
            | vk::RIGHT
            | vk::HOME
            | vk::END
            | vk::UP
            | vk::DOWN
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test yadrosi: lug'atli model (lug'at kichik, model yo'q).
    #[test]
    fn tray_toggle_clears_partial_word_and_passes_backspace() {
        let mut s = state();
        decide(&KeyEvent::char_down(0x4f, 'o'), &mut s);
        assert!(!s.toggle());
        assert_eq!(decide(&KeyEvent::special_down(vk::BACK), &mut s), Action::PassThrough);
        assert!(s.toggle());
        assert_eq!(decide(&KeyEvent::char_down(0xde, '’'), &mut s), Action::PassThrough);
    }

    fn state() -> DaemonState {
        DaemonState::new()
    }

    /// T2 (#5): qo'lda/past matn himoyasi — `injected` hodisalar
    /// konvertatsiyadan chetlab o'tiladi.
    #[test]
    fn manual_input_is_ignored() {
        let mut s = state();
        let mut ev = KeyEvent::char_down(0x41, 'o');
        ev.injected = true;
        assert_eq!(decide(&ev, &mut s), Action::Ignore);
    }

    #[test]
    fn oddiy_belgi_otkaziladi() {
        let mut s = state();
        let action = decide(&KeyEvent::char_down(0x41, 'a'), &mut s);
        assert_eq!(action, Action::PassThrough);
    }

    #[test]
    fn yuborilgan_belgi_chetlab_o_tiladi() {
        let mut s = state();
        let mut ev = KeyEvent::char_down(0x41, 'a');
        ev.injected = true;
        assert_eq!(decide(&ev, &mut s), Action::Ignore);
    }

    #[test]
    fn ctrl_bilan_tugma_konvertatsiya_qilinmaydi() {
        let mut s = state();
        let mut ev = KeyEvent::char_down(0x41, 'a');
        ev.ctrl = true;
        assert_eq!(decide(&ev, &mut s), Action::PassThrough);
    }

    #[test]
    fn alt_bilan_tugma_konvertatsiya_qilinmaydi() {
        let mut s = state();
        let mut ev = KeyEvent::char_down(0x41, 'a');
        ev.alt = true;
        assert_eq!(decide(&ev, &mut s), Action::PassThrough);
    }

    #[test]
    fn shift_zaxira_tugmasi_belgini_tog_ridan_tog_ri_yozadi() {
        let mut s = state();
        s.set_fallback_keys(vec![FallbackKey {
            vk: 0x58,
            output: 'ş',
        }]);
        let event = KeyEvent::char_down(0x58, 'X').with_modifiers(false, false, true);
        assert_eq!(
            decide(&event, &mut s),
            Action::Execute(vec![Output::Insert("ş".to_string())])
        );
    }

    #[test]
    fn shift_zaxira_tugmasi_ctrl_yoki_alt_bilan_ishlamaydi() {
        let mut s = state();
        s.set_fallback_keys(vec![FallbackKey {
            vk: 0x58,
            output: 'ş',
        }]);
        let ctrl = KeyEvent::char_down(0x58, 'X').with_modifiers(true, false, true);
        let alt = KeyEvent::char_down(0x58, 'X').with_modifiers(false, true, true);
        assert_eq!(decide(&ctrl, &mut s), Action::PassThrough);
        assert_eq!(decide(&alt, &mut s), Action::PassThrough);
    }

    #[test]
    fn shift_zaxira_tugmasi_ochirilganda_ishlamaydi() {
        let mut s = state();
        s.enabled = false;
        s.set_fallback_keys(vec![FallbackKey {
            vk: 0x58,
            output: 'ş',
        }]);
        let event = KeyEvent::char_down(0x58, 'X').with_modifiers(false, false, true);
        assert_eq!(decide(&event, &mut s), Action::PassThrough);
    }

    #[test]
    fn shift_zaxira_tugmasi_kirill_tartibida_ishlamaydi() {
        let mut s = state();
        s.set_fallback_keys(vec![FallbackKey {
            vk: 0x58,
            output: 'ş',
        }]);
        // Jismoniy X tugmasi (0x58) kirill tartibida 'Ч' beradi — zaxira qoida
        // noto'g'ri ishga tushmasligi kerak.
        let cyrillic = KeyEvent::char_down(0x58, 'Ч').with_modifiers(false, false, true);
        assert_eq!(decide(&cyrillic, &mut s), Action::PassThrough);
    }

    #[test]
    fn shift_zaxira_tugmasi_qwerty_bolmagan_tartibda_harfga_qaraydi() {
        let mut s = state();
        s.set_fallback_keys(vec![FallbackKey {
            vk: 0x58,
            output: 'ş',
        }]);
        // Masalan, Dvorak'da jismoniy B (0x42) tugmasi 'X' beradi -> 'ş' yozilishi kerak.
        let dvorak_x = KeyEvent::char_down(0x42, 'X').with_modifiers(false, false, true);
        assert_eq!(
            decide(&dvorak_x, &mut s),
            Action::Execute(vec![Output::Insert("ş".to_string())])
        );
        // Jismoniy X (0x58) tugmasi esa Dvorak'da 'Q' beradi -> 'ş' yozilmasligi kerak.
        let dvorak_q = KeyEvent::char_down(0x58, 'Q').with_modifiers(false, false, true);
        assert_eq!(decide(&dvorak_q, &mut s), Action::PassThrough);
    }

    #[test]
    fn kursor_tugmalari_so_zni_to_xtatadi() {
        for key in [vk::LEFT, vk::RIGHT, vk::HOME, vk::END, vk::UP, vk::DOWN, vk::DELETE] {
            let mut s = state();
            decide(&KeyEvent::char_down(0x41, 'a'), &mut s);
            let action = decide(&KeyEvent::special_down(key), &mut s);
            assert_eq!(action, Action::PassThrough, "vk={key:#x}");
        }
    }

    #[test]
    fn plain_y_is_part_of_the_completion_prefix() {
        let mut s = state();
        decide(&KeyEvent::char_down(vk::Y, 'y'), &mut s);
        assert_eq!(s.engine.completion_prefix(), "y");
    }

    #[test]
    fn ctrl_alt_y_bitta_marta_almashadi() {
        let mut s = state();
        assert!(s.enabled);

        let bosish = KeyEvent::special_down(vk::Y).with_modifiers(true, true, false);
        decide(&bosish, &mut s);
        assert!(!s.enabled, "Ctrl+Alt+Y vositani o'chirishi kerak");

        // Klaviatura takrori (autorepeat): tugma qo'yilmasdan yana
        // "bosilganda" — bitta bosilish bitta almashuv beradi.
        decide(&bosish, &mut s);
        assert!(!s.enabled, "usshlab turilgan Y yana almashmasligi kerak");
    }

    #[test]
    fn ctrl_alt_y_qayta_bosilganda_yana_almashadi() {
        let mut s = state();
        decide(&KeyEvent::special_down(vk::Y).with_modifiers(true, true, false), &mut s);
        assert!(!s.enabled);
        // Qo'yildi — holat tozalandi.
        decide(&KeyEvent::up(vk::Y).with_modifiers(true, true, false), &mut s);
        decide(&KeyEvent::special_down(vk::Y).with_modifiers(true, true, false), &mut s);
        assert!(s.enabled, "qayta bosilganda qayta yoqilishi kerak");
    }

    #[test]
    fn to_liq_kombinatsiyasiz_y_almashmaydi() {
        let mut s = state();
        decide(&KeyEvent::special_down(vk::Y).with_modifiers(false, false, false), &mut s);
        decide(&KeyEvent::special_down(vk::Y).with_modifiers(true, false, false), &mut s);
        decide(&KeyEvent::special_down(vk::Y).with_modifiers(false, true, false), &mut s);
        decide(&KeyEvent::special_down(vk::Y).with_modifiers(false, false, true), &mut s);
        assert!(s.enabled, "Ctrl+Alt'siz Y vositani almashirmasligi kerak");
    }

    #[test]
    fn ctrl_alt_shift_y_almashmaydi() {
        let mut s = state();
        assert!(s.enabled);
        let action = decide(
            &KeyEvent::special_down(vk::Y).with_modifiers(true, true, true),
            &mut s,
        );
        assert_eq!(action, Action::PassThrough);
        assert!(
            s.enabled,
            "Ctrl+Alt+Shift+Y vositani almashirmasligi kerak"
        );
    }

    #[test]
    fn y_tugmasi_qo_yilganda_almashmaydi() {
        let mut s = state();
        decide(&KeyEvent::special_down(vk::Y).with_modifiers(true, true, false), &mut s);
        assert!(!s.enabled);
        decide(&KeyEvent::up(vk::Y).with_modifiers(false, false, false), &mut s);
        decide(&KeyEvent::up(vk::Y).with_modifiers(false, false, false), &mut s);
        assert!(!s.enabled, "qo'yish hodisasi holatni o'zgartirmasligi kerak");
    }

    #[test]
    fn o_chirilgan_daemon_konvertatsiya_qilmaydi() {
        let mut s = state();
        s.enabled = false;
        let action = decide(&KeyEvent::char_down(0x41, 'a'), &mut s);
        assert_eq!(action, Action::PassThrough);
    }

    /// Resurslar (model + lug'at) bo'lsa — to'liq zanjir sinaladi.
    /// `target/release/data` git'ga kirmaydi, shuning uchun yo'q bo'lsa
    /// test o'tkazib yuboriladi (yangi klonda `cargo test` yashil qoladi).
    fn state_with_resources() -> Option<DaemonState> {
        let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("target")
            .join("release")
            .join("data");
        if !data.join("model.bin").exists() {
            return None;
        }
        let suffix_path = ["suffixes.txt", "uz_UZ.aff"]
            .iter()
            .map(|name| data.join(name))
            .find(|p| p.exists());
        let mut engine = Engine::new();
        let loaded = engine.load_resources(
            &data.join("model.bin"),
            &data.join("lexicon.txt"),
            Some(&data.join("english_reject.txt")),
            suffix_path.as_deref(),
        );
        loaded.then(|| DaemonState::with_engine(engine))
    }

    #[test]
    fn backspace_avval_probelni_ochiradi_keyin_so_zni_qaytaradi() {
        // Foydalanuvchi kutgan tartib: "özbek " da 1-backspace faqat probelni
        // o'chiradi, 2-backspace so'zni "ozbek" ga qaytaradi.
        let Some(mut s) = state_with_resources() else {
            eprintln!("o'tkazib yuborildi: target/release/data topilmadi");
            return;
        };

        // "ozbek " → so'z chegarasida avtomatik "özbek " bo'ladi.
        for ch in "ozbek".chars() {
            decide(&KeyEvent::char_down(0, ch), &mut s);
        }
        let space = decide(&KeyEvent::char_down(0x20, ' '), &mut s);
        assert!(
            matches!(space, Action::Execute(_)),
            "so'z almashtirilishi kerak"
        );

        // 1-backspace: faqat probel (bitta belgi) o'chadi, so'z tegilmaydi.
        match decide(&KeyEvent::special_down(vk::BACK), &mut s) {
            Action::Execute(outs) => match &outs[0] {
                Output::Replace {
                    delete_before,
                    text,
                } => {
                    assert_eq!(*delete_before, 1, "faqat bitta belgi o'chadi");
                    assert!(text.is_empty(), "so'z tegilmasligi kerak");
                }
                other => panic!("kutilgan Replace, natija {other:?}"),
            },
            other => panic!("kutilgan Execute, natija {other:?}"),
        }

        // 2-backspace: so'z asl holatiga qaytadi.
        match decide(&KeyEvent::special_down(vk::BACK), &mut s) {
            Action::Execute(outs) => match &outs[0] {
                Output::Replace {
                    delete_before,
                    text,
                } => {
                    assert_eq!(*delete_before, "özbek".chars().count());
                    assert_eq!(text, "ozbek");
                }
                other => panic!("kutilgan Replace, natija {other:?}"),
            },
            other => panic!("kutilgan Execute, natija {other:?}"),
        }

        // 3-backspace: undo tugadi — oddiy o'chirish.
        assert_eq!(
            decide(&KeyEvent::special_down(vk::BACK), &mut s),
            Action::PassThrough
        );
    }

    #[test]
    fn backspace_tahrirsiz_oddiy_o_chiradi() {
        let mut s = state();
        // Model yo'q — faqat mexanik qoida: "o'" → "ö" darhol.
        let outputs = s.engine.push('o');
        assert_eq!(outputs.len(), 1);
        let outputs = s.engine.push('\'');
        assert!(matches!(outputs[0], Output::Replace { .. }));

        // Endi backspace — so'z qaytarilmaydi (tahrir qilinmagan), lekin
        // oddiy o'chirish bajariladi va hech narsa yutilmaydi.
        let action = decide(&KeyEvent::special_down(vk::BACK), &mut s);
        assert_eq!(action, Action::PassThrough);
    }

    #[test]
    fn belgisiz_tugma_o_tkaziladi() {
        let mut s = state();
        let mut ev = KeyEvent::special_down(0x42);
        ev.ch = None;
        assert_eq!(decide(&ev, &mut s), Action::PassThrough);
    }
}
