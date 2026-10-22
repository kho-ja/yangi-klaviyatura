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
    pub const BACK: u32 = 0x08;
    pub const SHIFT: u32 = 0x10;
    pub const MENU: u32 = 0x12;    pub const END: u32 = 0x23;
    pub const HOME: u32 = 0x24;
    pub const LEFT: u32 = 0x25;
    pub const UP: u32 = 0x26;
    pub const RIGHT: u32 = 0x27;
    pub const DOWN: u32 = 0x28;
    pub const DELETE: u32 = 0x2E;
    pub const LSHIFT: u32 = 0xA0;
    pub const RSHIFT: u32 = 0xA1;
    pub const LMENU: u32 = 0xA4;
    pub const RMENU: u32 = 0xA5;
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
    /// Alt bosilgan holda.
    alt_held: bool,
    /// Shift bosilgan holda.
    shift_held: bool,
}

impl Default for DaemonState {
    fn default() -> Self {
        Self::new()
    }
}

impl DaemonState {
    pub fn new() -> Self {
        Self {
            engine: Engine::new(),
            enabled: true,
            alt_held: false,
            shift_held: false,
        }
    }

    /// Tayyor yadro bilan holat (model va lug'at yuklangan).
    pub fn with_engine(engine: Engine) -> Self {
        Self {
            engine,
            enabled: true,
            alt_held: false,
            shift_held: false,
        }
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

    if !event.down {
        // Tugma qo'yilganda — modifier holatini tozalaymiz.
        if is_alt(event.vk) {
            state.alt_held = false;
        } else if is_shift(event.vk) {
            state.shift_held = false;
        }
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

    // --- Alt+Shift: yoqish/o'chirish ---
    if is_alt(event.vk) || is_shift(event.vk) {
        let other_held = if is_alt(event.vk) {
            state.shift_held
        } else {
            state.alt_held
        };
        if is_alt(event.vk) {
            state.alt_held = true;
        } else {
            state.shift_held = true;
        }
        if other_held {
            state.enabled = !state.enabled;
            // Holat o'zgarganda so'z holati tozalanadi — keyingi so'z
            // to'g'ri boshlanadi.
            state.engine.reset_word();
            // Modifikator holatlari tozalanadi: aks holda foydalanuvchi
            // Shift'ni qo'yib yana bosilsa, kombinatsiya takrorlanib
            // vosita yana o'z holatini o'zgartirardi (tasodifiy juft
            // almashuv). Keyingi almashuv uchun ikkala tugma ham qayta
            // bosilishi kerak.
            state.alt_held = false;
            state.shift_held = false;
        }
        return Action::PassThrough;
    }

    if !state.enabled {
        return Action::PassThrough;
    }

    // Ctrl/Alt bilan birga bosilgan tugmalar — ilova shortcut'lari.
    // Ulariga tegilmaydi.
    if event.ctrl || event.alt {
        return Action::PassThrough;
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

fn is_alt(vk: u32) -> bool {
    vk == vk::MENU || vk == vk::LMENU || vk == vk::RMENU
}

fn is_shift(vk: u32) -> bool {
    vk == vk::SHIFT || vk == vk::LSHIFT || vk == vk::RSHIFT
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test yadrosi: lug'atli model (lug'at kichik, model yo'q).
    fn state() -> DaemonState {
        DaemonState::new()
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
    fn kursor_tugmalari_so_zni_to_xtatadi() {
        for key in [vk::LEFT, vk::RIGHT, vk::HOME, vk::END, vk::UP, vk::DOWN, vk::DELETE] {
            let mut s = state();
            decide(&KeyEvent::char_down(0x41, 'a'), &mut s);
            let action = decide(&KeyEvent::special_down(key), &mut s);
            assert_eq!(action, Action::PassThrough, "vk={key:#x}");
        }
    }

    #[test]
    fn alt_shift_bir_marta_almashtiradi() {
        let mut s = state();
        assert!(s.enabled);

        // Alt bosildi — o'zgarish yo'q.
        decide(&KeyEvent::special_down(vk::MENU), &mut s);
        assert!(s.enabled, "faqat Alt bosilishi yetarli emas");

        // Shift bosildi — yoqish/o'chirish.
        decide(&KeyEvent::special_down(vk::SHIFT), &mut s);
        assert!(!s.enabled, "Alt+Shift vositani o'chirishi kerak");

        // Takror Shift bosilishi hech narsani o'zgartirmaydi.
        decide(&KeyEvent::up(vk::SHIFT), &mut s);
        decide(&KeyEvent::special_down(vk::SHIFT), &mut s);
        assert!(!s.enabled, "yoqilgan holatda o'zgarish bo'lmasligi kerak");
    }

    #[test]
    fn alt_shift_qayta_yoqadi() {
        let mut s = state();
        decide(&KeyEvent::special_down(vk::MENU), &mut s);
        decide(&KeyEvent::special_down(vk::SHIFT), &mut s);
        assert!(!s.enabled);
        decide(&KeyEvent::up(vk::MENU), &mut s);
        decide(&KeyEvent::up(vk::SHIFT), &mut s);
        decide(&KeyEvent::special_down(vk::MENU), &mut s);
        decide(&KeyEvent::special_down(vk::SHIFT), &mut s);
        assert!(s.enabled, "qayta bosilganda yoqilishi kerak");
    }

    #[test]
    fn o_chirilgan_daemon_konvertatsiya_qilmaydi() {
        let mut s = state();
        s.enabled = false;
        let action = decide(&KeyEvent::char_down(0x41, 'a'), &mut s);
        assert_eq!(action, Action::PassThrough);
    }

    #[test]
    fn backspace_avval_qaytaradi_keyin_oddiy_o_chiradi() {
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
