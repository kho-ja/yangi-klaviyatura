//! Umumiy Slint oynalari va dasturiy chizish.
use slint::{
    platform::{
        software_renderer::{MinimalSoftwareWindow, RepaintBufferType},
        Platform, WindowAdapter, WindowEvent,
    },
    ComponentHandle, PhysicalSize, Rgb8Pixel,
};
use std::{cell::OnceCell, rc::Rc};

mod settings;
pub use settings::*;

slint::slint! {
#[edition = "1.19"]
import { Journey } from "journey.slint";
export struct SettingsRect { x: int, y: int, w: int, h: int }
export component Suggestions inherits Window {
    background:#ffffff;
    in property<string> family:"Segoe UI"; default-font-family:root.family;
    in property<bool> unavailable;
    in property<bool> macos;
    in property<bool> linux;
    in property<string> shortcut:"Ctrl + Alt + Y";
    in property<[string]> words;
    in property<int> selected;
    in property<bool> enter;
    in property<bool> strip;
    in property <bool> excluded;
    in property <string> version;
    in property <int> screen;
    in property <int> hover: -1;
    in property <[string]> labels;
    in property <[string]> notes;
    in property <[bool]> flags;
    in property <[string]> tabs;
    in property <[SettingsRect]> rects;
    in property<image> wave-image;
    if screen<0:Journey {unavailable:root.unavailable;macos:root.macos;linux:root.linux;shortcut:root.shortcut;waves:root.wave-image;width:root.width;height:root.height;page:-root.screen - 1;tick:root.hover;old:root.excluded;flags:root.flags;hint:root.labels[0];clock-text:root.notes[0];date-text:root.notes[1];}
    if screen > 0 : Rectangle {
        width:root.width;height:root.height;
        background: #ffffff; border-radius:root.screen==1 ? 12px : 0px; border-color:#dce5e1; border-width:1px;
        property<bool> menu:root.screen==1;
        property<length> left:menu ? 0px : 186px;
        if !menu:Rectangle {x:0px;y:0px;height:root.height;width:186px; background:#f3f8f6;}
        Rectangle {
            x:16px;y:18px;width:36px;height:36px;border-radius:11px;background:#dbefe7;
            // Win32 joriy holat belgisini DrawIconEx orqali ustidan çizadi.
            if root.macos || root.linux: Rectangle {
                x:3px;y:3px;width:30px;height:30px;border-radius:6.56px;background:#08664f;
                for eye in [49,148]: Rectangle {
                    x:eye*30px/256;y:4.45px;width:6.91px;height:6.45px;border-radius:3.22px;background:white;
                }
                Path { x:6.56px;y:14.77px;width:16.88px;height:7.73px;fill:white;
                    commands:"M56 126H88C92 172 161 172 168 126H200C192 213 62 214 56 126Z";
                }
            }
        }
        Text {x:62px;y:15px;text:parent.menu ? "Yangi Klaviyatura" : "Klaviatura";font-size:15px;font-weight:600;color:#172e2a;}
        Text {x:62px;y:36px;text:root.unavailable ? "Ruxsat kerak" : root.flags[0] ? root.excluded ? "Istisno" : "Faol" : "Öçirilgan";font-size:13px;color:root.unavailable ? #9c3d38 : (root.flags[0] && !root.excluded) ? #086756 : #667976;}
        if !menu: Text {x:212px;y:22px;text:root.tabs[root.screen - 2];font-size:23px;font-weight:600;color:#172e2a;}
        if !menu: Rectangle {x:186px;width:1px;height:root.height;background:#dce5e1;}
        for tab[j] in root.tabs: Rectangle {
            visible:root.screen>1;
            property<SettingsRect> bounds:root.rects[j+10];
            x:bounds.x*1px;y:bounds.y*1px;width:bounds.w*1px;height:bounds.h*1px;border-radius:9px;
            background:root.hover==j+10 ? #c9e7dd : root.screen==j+2 ? #dbefe7 : transparent;
            Text {x:14px;text:tab;font-size:14px;font-weight:root.screen==j+2 ? 600 : 400;color:root.screen==j+2 ? #086756 : #425b56;vertical-alignment:center;}
        }
        if !menu:Text{x:24px;y:359px;text:"Desktop   ·   "+root.version;font-size:12px;color:#637b75;}
        Rectangle {x:parent.left + 16px;y:70px;width:parent.width - parent.left - 32px;height:1px;background:#dce5e1;}
        for label[i] in root.labels: Rectangle {
            property<SettingsRect> bounds:root.rects[i];
            property<bool> compact: !parent.menu && bounds.h < 60;
            x:parent.menu ? 8px : bounds.x*1px;y:parent.menu ? 76px+i*45px : bounds.y*1px;
            width:parent.menu ? parent.width - 16px : bounds.w*1px;height:parent.menu ? 44px : bounds.h*1px;
            background:root.hover==i ? #eff6f3 : transparent;border-radius:9px;
            Text {x:14px;y:root.screen==1 ? 11px : compact ? 8px : 12px;width:parent.width - 80px;overflow:elide;text:label;color:root.screen==1 && i==3 ? #9c3d38 : #172e2a;font-size:15px;font-weight:root.screen==1 ? 400 : 600;}
            if root.screen>1:Text{x:14px;y:compact ? 31px : 36px;width:parent.width - 80px;overflow:elide;text:root.notes[i];font-size:13px;color:#596b69;}
            if root.screen<=4 && root.notes[i]!="" && label!="Oçiq ilova topilmadi" && label!="Zaxira tugmalar":Rectangle{
                x:parent.width - 57px;y:(parent.height - 22px)/2;width:42px;height:22px;border-radius:11px;
                background:root.flags[i+1] ? #086756 : #859793;
                Rectangle{x:root.flags[i+1] ? 23px : 3px;y:3px;width:16px;height:16px;border-radius:8px;background:white;}
            }
            if root.screen==1 && i==2:Text{x:parent.width - 32px;y:5px;text:"›";font-size:22px;color:#52746f;}
        }
        if menu:Rectangle{x:16px;y:165px;height:1px;width:parent.width - 32px;background:#dce5e1;}
        if root.screen==4:Rectangle{
            x:root.rects[7].x*1px;y:root.rects[7].y*1px;
            width:(root.rects[9].x + root.rects[9].w - root.rects[7].x)*1px;height:root.rects[7].h*1px;border-radius:10px;background:#f3f8f6;
            for title[k] in ["↻   Röyxatni yangilaş","‹  Oldingi","Keyingi  ›"]:Rectangle{
                property<SettingsRect> bounds:root.rects[k+7];
                x:bounds.x*1px - parent.x;width:bounds.w*1px;height:bounds.h*1px;
                border-radius:10px;background:root.hover==7+k ? #dbefe7 : transparent;
                Text{text:title;font-size:14px;color:#086756;horizontal-alignment:center;vertical-alignment:center;}
            }
        }
        if !menu && root.screen!=4:Rectangle{x:208px;y:326px;width:parent.width - 230px;height:48px;border-radius:10px;background:#f3f8f6;
            Text{x:13px;vertical-alignment:center;text:"Yoqiş va öçiriş";font-size:13px;color:#425b56;}
            Text{x:140px;width:parent.width - 154px;horizontal-alignment:right;vertical-alignment:center;text:root.shortcut;font-size:14px;font-weight:600;color:#086756;}
        }
    }
    if screen==0: Rectangle {
        border-radius:12px;
        border-width:1px;
        border-color:#cadfd7;
        for word[i] in root.words: Rectangle {
            property<bool> active: i == root.selected;
            x:root.strip ? 5px + i * self.width : 5px;
            y:root.strip ? 5px : 5px + i * 38px;
            width:root.strip ? (parent.width - 10px) / max(1,root.words.length) : parent.width - 10px; height:38px;
            border-radius:8px;
            background: active ? #d5f3e7 : white;
            Text {
                x:12px; width:parent.width - (parent.active ? 79px : 24px);
                height:parent.height; vertical-alignment:center;
                text:word; font-size:16px; font-weight:parent.active ? 600 : 400;
                color:parent.active ? #045640 : #193b32;
                overflow:elide;
            }
            if active: Rectangle {
                x:parent.width - 57px; width:47px; height:23px;
                border-radius:5px; background:#f7fffb;
                border-width:1px; border-color:#acd9c6;
                Text {text:root.enter ? "Enter" : "Tab";font-size:12px;font-weight:600;
                    color:#12624b;horizontal-alignment:center;vertical-alignment:center;}
            }
        }
    }
}
}
pub struct Host(pub Rc<MinimalSoftwareWindow>);
impl Platform for Host {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

/// Tanishtiruv va yorliqlar uchun maqsadli operatsion tizim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetOs {
    /// macOS (AppKit / Accessibility).
    MacOs,
    /// Windows Desktop.
    Windows,
    /// Linux (Wayland / X11).
    Linux,
}

impl TargetOs {
    /// Joriy kompilyatsiya platformasini qaytaradi.
    pub const fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::MacOs
        } else if cfg!(target_os = "windows") {
            Self::Windows
        } else {
            Self::Linux
        }
    }
}

/// Platformaga mos asosiy shriftni tanlaydi, chunki Windows shrifti macOS/Linux da mavjud emas.
pub fn default_font_family() -> &'static str {
    if cfg!(target_os = "macos") {
        "Helvetica Neue"
    } else if cfg!(target_os = "windows") {
        "Segoe UI"
    } else {
        "sans-serif"
    }
}

/// macOS da klaviaturani yoqish/o‘chirish yorlig‘i — sozlamalar va tanishtiruvda bir xil bo‘lishi uchun.
pub fn macos_shortcut_label() -> &'static str {
    "Ctrl + Option + Y"
}

/// Berilgan platforma uchun klaviaturani yoqish/o‘chirish yorlig‘i.
pub const fn shortcut_label_for_os(os: TargetOs) -> &'static str {
    match os {
        TargetOs::MacOs => "Ctrl + Option + Y",
        TargetOs::Windows | TargetOs::Linux => "Ctrl + Alt + Y",
    }
}

/// Joriy platforma uchun klaviaturani yoqish/o‘chirish yorlig‘i.
pub fn default_shortcut_label() -> &'static str {
    shortcut_label_for_os(TargetOs::current())
}

/// Sozlamalar oynasidagi bitta qator ma’lumoti.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsRow<'a> {
    /// Qator sarlavhasi.
    pub label: &'a str,
    /// Qator ostidagi qisqa izoh.
    pub note: &'a str,
    /// Qator tugmachasining yoqilgan/o‘chirilgan holati.
    pub checked: bool,
}

/// Besh bo‘limli sozlamalar oynasini chizish uchun holat (`Umumiy`, `Yoziş`, `Ilovalar`, `Maxfiylik`, `Haqida`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsView<'a> {
    /// Faol bo‘lim indeksi: `0..=4` (`Umumiy`, `Yoziş`, `Ilovalar`, `Maxfiylik`, `Haqida`).
    pub screen: u8,
    /// Kursor ostidagi element indeksi (`-1` — hech narsa, `0..` — qator, `7..=9` — `Ilovalar` tugmalari, `10..=14` — bo‘limlar).
    pub hover: i32,
    /// Klaviatura umumiy holati (yoqilgan/o‘chirilgan).
    pub power: bool,
    /// Joriy ilova istisnolar ro‘yxatida ekanligi.
    pub excluded: bool,
    /// Tizim ruxsati (masalan, macOS Accessibility) yetishmasligi.
    pub unavailable: bool,
    /// Dastur versiya satri.
    pub version: &'a str,
    /// Joriy bo‘limda ko‘rsatiladigan qatorlar.
    pub rows: &'a [SettingsRow<'a>],
}

/// Besh bo‘limli sozlamalar oynasini (`Umumiy`, `Yoziş`, `Ilovalar`, `Maxfiylik`, `Haqida`) chizadi.
pub fn render_settings(view: &SettingsView<'_>, scale: u8) -> Vec<u8> {
    render_settings_for_os(view, TargetOs::current(), scale)
}

/// Besh bo‘limli sozlamalar oynasini ko‘rsatilgan operatsion tizim yorliqlari bilan chizadi.
pub fn render_settings_for_os(view: &SettingsView<'_>, os: TargetOs, scale: u8) -> Vec<u8> {
    render(SETTINGS_WIDTH as u32, SETTINGS_HEIGHT as u32, scale, |ui| {
        configure_settings(ui, view, os)
    })
}

/// Windows kasrli masshtabni saqlashi uchun o‘z Slint oynasiga shu ko‘rinishni o‘rnatadi.
pub fn configure_settings(ui: &Suggestions, view: &SettingsView<'_>, os: TargetOs) {
    ui.set_rects(slint::ModelRc::new(slint::VecModel::from(
        (0..=14)
            .map(|id| settings_rect(view.screen.min(4), id))
            .collect::<Vec<_>>(),
    )));
    ui.set_macos(matches!(os, TargetOs::MacOs));
    ui.set_linux(matches!(os, TargetOs::Linux));
    ui.set_screen(2 + i32::from(view.screen.min(4)));
    ui.set_hover(view.hover);
    ui.set_unavailable(view.unavailable);
    ui.set_excluded(view.excluded);
    ui.set_version(view.version.into());
    ui.set_shortcut(shortcut_label_for_os(os).into());
    ui.set_tabs(strings(&SETTINGS_TABS));
    ui.set_labels(slint::ModelRc::new(slint::VecModel::from(
        view.rows
            .iter()
            .map(|r| slint::SharedString::from(r.label))
            .collect::<Vec<_>>(),
    )));
    ui.set_notes(slint::ModelRc::new(slint::VecModel::from(
        view.rows
            .iter()
            .map(|r| slint::SharedString::from(r.note))
            .collect::<Vec<_>>(),
    )));
    ui.set_flags(slint::ModelRc::new(slint::VecModel::from(
        std::iter::once(view.power)
            .chain(view.rows.iter().map(|r| r.checked))
            .collect::<Vec<_>>(),
    )));
}

/// Tray (menyu satri) ochiladigan kartasi (`screen == 1`, `306 × 266`) uchun holat —
/// macOS va Windows da bir xil dizayn chiqishi uchun.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrayMenuView {
    /// Kursor ostidagi qator (`-1` — hech narsa, `0..=3` — `Klaviatura`, `Söz takliflari`, `Sozlamalar`, `Çiqiş`).
    pub hover: i32,
    /// Klaviatura umumiy holati (yoqilgan/o‘chirilgan).
    pub power: bool,
    /// So‘z takliflari yoqilganmi.
    pub suggest: bool,
    /// Lug‘at fayli mavjudmi (`false` bo‘lsa takliflar tugmasi o‘chiq ko‘rsatiladi).
    pub has_dictionary: bool,
    /// Joriy ilova istisnolar ro‘yxatidami.
    pub excluded: bool,
    /// Tizim ruxsati (Accessibility) yetishmayaptimi.
    pub unavailable: bool,
}

/// Windows Desktop bilan bir xil `306 × 266` yumaloq tray menyu kartasini (`screen == 1`) chizadi.
pub fn render_tray_menu(view: &TrayMenuView, scale: u8) -> Vec<u8> {
    let suggest_note = if view.has_dictionary {
        "Mahalliy luğatdan takliflar"
    } else {
        "Luğat yuklanmadi"
    };
    let suggest_on = view.has_dictionary && view.suggest;
    render(306, 266, scale, |ui| {
        ui.set_macos(true);
        ui.set_screen(1);
        ui.set_hover(view.hover);
        ui.set_unavailable(view.unavailable);
        ui.set_excluded(view.excluded);
        ui.set_labels(strings(&[
            "Klaviatura",
            "Söz takliflari",
            "Sozlamalar",
            "Çiqiş",
        ]));
        ui.set_notes(strings(&["Barça ilovalarda yoqiş", suggest_note, "", ""]));
        ui.set_flags(slint::ModelRc::new(slint::VecModel::from(vec![
            view.power, view.power, suggest_on, false, false,
        ])));
    })
}

/// Takliflar oynasida bir vaqtda beshtagacha so‘z ko‘rsatiladi.
/// `selected == None` bo‘lganda birinchi qatorda `Tab` belgisi, strelka bilan
/// tanlanganda esa (`Some(i)`) tanlangan qatorda `Enter` belgisi ko‘rsatiladi.
/// `strip == true` bo‘lganda kursor koordinatasi topilmagan ilovalar uchun
/// pastki-markaziy gorizontal qator (`10 + 180 * n` × `48`) chiziladi.
pub fn popup_frame(words: &[&str], selected: Option<usize>, strip: bool, scale: u8) -> Vec<u8> {
    let rows = words.len().min(5);
    let (width, height) = if strip {
        (10 + 180 * rows as u32, 48)
    } else {
        (282, 10 + 38 * rows as u32)
    };
    render(width, height, scale, |ui| {
        ui.set_screen(0);
        ui.set_strip(strip);
        let (index, enter) = match selected {
            Some(i) if i < rows => (i as i32, true),
            Some(_) => (-1, false),
            None => (if rows > 0 { 0 } else { -1 }, false),
        };
        ui.set_selected(index);
        ui.set_enter(enter);
        ui.set_words(strings(&words[..rows]));
    })
}

fn strings(items: &[&str]) -> slint::ModelRc<slint::SharedString> {
    slint::ModelRc::new(slint::VecModel::from(
        items
            .iter()
            .map(|s| slint::SharedString::from(*s))
            .collect::<Vec<_>>(),
    ))
}

/// Taniştiruv uchun fon tasviri.
pub fn waves() -> slint::Image {
    let mut buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(1080, 360);
    let bytes = buf.make_mut_bytes();
    for x in 0..1080 {
        let t = x as f32 / 1080.;
        for line in 0..34 {
            let f = line as f32 / 34.;
            let y = 110.
                + f * 128.
                + (t * 7.2 + f * 1.65 - 2.3).sin() * 72.
                + (t * 11. - f * 2.).sin() * 48.;
            for j in [0, 1] {
                let row = y.floor() as i32 + j;
                if (0..360).contains(&row) {
                    let offset = 4 * (row as usize * 1080 + x);
                    let a = (1. - (y - row as f32).abs()) * 80.;
                    bytes[offset..offset + 4].copy_from_slice(&[135, 221, 194, a as u8]);
                }
            }
        }
    }
    slint::Image::from_rgba8(buf)
}

/// Tanishtiruv oynasining (`Journey`) dinamik holati — ovoz, indikator va
/// 3-sahifadagi qatorga bog‘liq izohlarni aniq uzatish uchun.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JourneyState {
    pub page: u8,
    pub tick: u32,
    pub power: bool,
    pub old: bool,
    pub motion: bool,
    pub sound: bool,
    pub suggest: bool,
    pub indicator: bool,
    pub autostart: bool,
    pub unavailable: bool,
    pub has_dictionary: bool,
    /// 3-sahifada oxirgi bosilgan qator indeksi (`Some(0..=2)` — dinamik izoh uchun).
    pub last_toggle: Option<u8>,
}

/// Sinov maydonining matni va kursorini tizimning o‘zi chizadi.
pub fn journey_frame(
    page: u8,
    tick: u32,
    flags: [bool; 6],
    old: bool,
    unavailable: bool,
    hint: &str,
    scale: u8,
) -> Vec<u8> {
    journey_frame_for_os(
        page,
        tick,
        flags,
        old,
        unavailable,
        hint,
        TargetOs::current(),
        scale,
    )
}

#[allow(clippy::too_many_arguments)]
fn journey_frame_for_os(
    page: u8,
    tick: u32,
    flags: [bool; 6],
    old: bool,
    unavailable: bool,
    hint: &str,
    os: TargetOs,
    scale: u8,
) -> Vec<u8> {
    render(800, 520, scale, |ui| {
        ui.set_unavailable(unavailable && matches!(os, TargetOs::MacOs));
        ui.set_macos(matches!(os, TargetOs::MacOs));
        ui.set_linux(matches!(os, TargetOs::Linux));
        ui.set_shortcut(shortcut_label_for_os(os).into());
        if ui.get_wave_image().size().width == 0 {
            ui.set_wave_image(waves());
        }
        ui.set_screen(-1 - i32::from(page.min(4)));
        ui.set_hover(tick.min(60000) as i32);
        ui.set_excluded(old);
        ui.set_flags(slint::ModelRc::new(slint::VecModel::from(flags.to_vec())));
        ui.set_labels(strings(&[hint]));
        ui.set_notes(strings(&["", ""]));
    })
}

/// Tanishtiruv sahifasi uchun platformaga mos izoh satrini qaytaradi.
pub fn journey_hint_for_os(state: &JourneyState, os: TargetOs) -> &'static str {
    let mac = matches!(os, TargetOs::MacOs);
    match state.page {
        0 => "Özbekça qanday yozasiz?",
        1 if mac => "Ctrl + Option + L bilan ham almaştirasiz.",
        1 => "Ctrl + Alt + L bilan ham almaştirasiz.",
        2 if state.unavailable && mac => "Sinov uçun Accessibility ruxsatini bering.",
        2 if state.unavailable => "Sinov uçun tizim ruxsatini bering.",
        2 => "↑ ↓   Tanlaş     Tab   Qabul qiliş     Esc   Yopiş",
        3 => match state.last_toggle {
            Some(0) if !state.has_dictionary => "Luğat yuklanmadi.",
            Some(0) if state.suggest && state.old => "ozb   →   o‘zbek   ·   o‘zbekiston",
            Some(0) if state.suggest => "ozb   →   özbek   ·   özbekiston",
            Some(0) => "Takliflar öçirilgan.",
            Some(1) if state.indicator => "Rejim özgarganda indikator körinadi.",
            Some(1) => "Indikator öçirilgan.",
            Some(2) if state.autostart => match os {
                TargetOs::MacOs => "macOS oçilganda klaviatura işga tuşadi.",
                TargetOs::Windows => "Windows oçilganda klaviatura işga tuşadi.",
                TargetOs::Linux => "Linux oçilganda klaviatura işga tuşadi.",
            },
            Some(2) => "Klaviaturani özingiz işga tuşirasiz.",
            _ => "Tanlovlaringiz avtomatik saqlanadi.",
        },
        _ if mac => "Meni yuqoridagi menyu panelidan topasiz.",
        _ => "Meni tizim panelidan topasiz.",
    }
}

/// Tanishtiruv oynasini ko‘rsatilgan operatsion tizim yorliqlari bilan chizadi.
pub fn render_journey_for_os(state: &JourneyState, os: TargetOs, scale: u8) -> Vec<u8> {
    let hint = journey_hint_for_os(state, os);
    journey_frame_for_os(
        state.page,
        state.tick,
        [
            state.power,
            state.motion,
            state.sound,
            state.suggest,
            state.indicator,
            state.autostart,
        ],
        state.old,
        state.unavailable,
        hint,
        os,
        scale,
    )
}

/// Tanishtiruv oynasini to‘liq holat (ovoz, ekran indikatori, avto-ishga tushirish va
/// 3-sahifa dinamik izohlari) bilan chizadi.
pub fn render_journey(state: &JourneyState, scale: u8) -> Vec<u8> {
    render_journey_for_os(state, TargetOs::current(), scale)
}

/// Bit niqobli tanishtiruv o‘rami — C-ABI chaqiruvchilari uchun qulay ko‘prik.
///
/// Bitlar: `0=power`, `1=old`, `2=suggest`, `4=indicator`, `5=unavailable`,
/// `6=still (!motion)`, `7=sound`, `8=autostart`, `9=no_dictionary`.
pub fn desktop_journey(page: u8, tick: u32, bits: u16, last_toggle: i8, scale: u8) -> Vec<u8> {
    render_journey(
        &JourneyState {
            page,
            tick,
            power: bits & (1 << 0) != 0,
            old: bits & (1 << 1) != 0,
            suggest: bits & (1 << 2) != 0,
            indicator: bits & (1 << 4) != 0,
            unavailable: bits & (1 << 5) != 0,
            motion: bits & (1 << 6) == 0,
            sound: bits & (1 << 7) != 0,
            autostart: bits & (1 << 8) != 0,
            has_dictionary: bits & (1 << 9) == 0,
            last_toggle: u8::try_from(last_toggle).ok(),
        },
        scale,
    )
}

thread_local! {
    static VIEW: OnceCell<(Rc<MinimalSoftwareWindow>, Suggestions)> = const { OnceCell::new() };
}

/// Tanishtiruv oynasi yopilganda ~1.5 MB fon tasvirini xotiradan bo‘shatadi.
pub fn release_intro() {
    VIEW.with(|cell| {
        if let Some((_, ui)) = cell.get() {
            ui.set_wave_image(slint::Image::default());
        }
    });
}

fn render(width: u32, height: u32, scale: u8, configure: impl FnOnce(&Suggestions)) -> Vec<u8> {
    VIEW.with(|cell| {
        let (window, ui) = cell.get_or_init(|| {
            let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
            let _ = slint::platform::set_platform(Box::new(Host(window.clone())));
            let ui = Suggestions::new().unwrap();
            ui.show().unwrap();
            (window, ui)
        });
        let scale = u32::from(scale.clamp(1, 4));
        let size = PhysicalSize::new(width * scale, height * scale);
        window.dispatch_event(WindowEvent::ScaleFactorChanged {
            scale_factor: scale as f32,
        });
        window.set_size(size);
        ui.set_family(default_font_family().into());
        ui.set_macos(false);
        ui.set_linux(false);
        ui.set_hover(-1);
        ui.set_excluded(false);
        configure(ui);
        let mut pixels = vec![Rgb8Pixel::default(); (size.width * size.height) as usize];
        window.request_redraw();
        window.draw_if_needed(|renderer| {
            renderer.render(&mut pixels, size.width as usize);
        });
        pixels.into_iter().flat_map(|p| [p.r, p.g, p.b]).collect()
    })
}

#[test]
fn settings_pages() {
    let popup = popup_frame(&["özbek", "özbekiston"], Some(0), false, 1);
    assert_eq!(popup.len(), 282 * 86 * 3);
    assert!(popup != popup_frame(&["özbek", "özbekiston"], Some(1), false, 1));
    for page in 0..5 {
        assert_eq!(
            journey_frame(page, 2000, [true; 6], false, false, "", 1).len(),
            800 * 520 * 3
        );
    }
    assert_ne!(
        desktop_journey(1, 2000, 1, -1, 1),
        desktop_journey(1, 2000, 3, -1, 1)
    );
    assert_ne!(
        desktop_journey(3, 2000, 1, -1, 1),
        desktop_journey(3, 2000, 5, -1, 1)
    );
    // 3-sahifa dinamik izohlari qator bo'yicha o'zgarishi kerak.
    assert_ne!(
        desktop_journey(3, 2000, 1 | 4, 0, 1),
        desktop_journey(3, 2000, 1 | 4, 1, 1)
    );
    // Ovoz tugmasi (bit 7) macOS'da ham ko'rinishi va holatga qarab o'zgarishi kerak.
    assert_ne!(
        desktop_journey(0, 2000, 1, -1, 1),
        desktop_journey(0, 2000, 1 | 128, -1, 1)
    );
}

#[test]
fn platform_font_shortcut_and_glossary() {
    if cfg!(target_os = "macos") {
        assert_ne!(default_font_family(), "Segoe UI");
        assert!(!default_font_family().is_empty());
        assert_eq!(default_shortcut_label(), "Ctrl + Option + Y");
    } else if cfg!(target_os = "windows") {
        assert_eq!(default_font_family(), "Segoe UI");
        assert_eq!(default_shortcut_label(), "Ctrl + Alt + Y");
    } else {
        assert_ne!(default_font_family(), "Segoe UI");
        assert!(!default_font_family().is_empty());
        assert_eq!(default_shortcut_label(), "Ctrl + Alt + Y");
    }
    assert_eq!(macos_shortcut_label(), "Ctrl + Option + Y");

    let journey_src = include_str!("journey.slint");
    assert!(journey_src.contains("Eski yozuv"));
    assert!(!journey_src.contains("Eski alifbo"));
}

#[test]
fn popup_tab_and_enter_badges() {
    let words = ["özbek", "özbekiston"];
    let tab_frame = popup_frame(&words, None, false, 1);
    let enter_first = popup_frame(&words, Some(0), false, 1);
    let enter_second = popup_frame(&words, Some(1), false, 1);

    assert_eq!(tab_frame.len(), 282 * 86 * 3);
    assert_eq!(enter_first.len(), tab_frame.len());
    assert_eq!(enter_second.len(), tab_frame.len());

    // selected: None highlights row 0 with #d5f3e7 and shows the Tab badge.
    assert!(
        tab_frame.as_chunks::<3>().0.contains(&[0xd5, 0xf3, 0xe7]),
        "selected: None must highlight row 0"
    );
    // Tab badge vs Enter badge on row 0 must render visibly different frames.
    assert_ne!(tab_frame, enter_first);
    assert_ne!(enter_first, enter_second);
    assert_ne!(tab_frame, enter_second);

    // Gorizontal qator (strip: true) kursor topilmagan ilovalar uchun 10 + 180*n x 48 o'lchamda chiziladi.
    let strip_frame = popup_frame(&words, Some(1), true, 1);
    assert_eq!(strip_frame.len(), (10 + 180 * 2) * 48 * 3);
    assert_ne!(strip_frame, popup_frame(&words, Some(0), true, 1));

    // Empty word list renders cleanly without panic.
    let empty = popup_frame(&[], None, false, 1);
    assert_eq!(empty.len(), 282 * 10 * 3);
}

#[test]
fn render_settings_four_tabs_and_states() {
    let general_rows = [
        SettingsRow {
            label: "Klaviatura",
            note: "Barcha ilovalarda klaviaturani yoqiş",
            checked: true,
        },
        SettingsRow {
            label: "Eski yozuv",
            note: "Oʻ va Gʻ bilan yoziş",
            checked: false,
        },
    ];
    let writing_rows = [
        SettingsRow {
            label: "Söz takliflari",
            note: "Yozayotganda luğatdan söz taklif qiliş",
            checked: true,
        },
        SettingsRow {
            label: "Til modeli",
            note: "Söz tanlaşda kontekstni hisobga oliş",
            checked: true,
        },
    ];
    let app_rows = [SettingsRow {
        label: "Terminal",
        note: "com.apple.Terminal",
        checked: true,
    }];
    let privacy_rows = [SettingsRow {
        label: "Oflayn işlaydi",
        note: "Heç qanday matn yuborilmaydi",
        checked: false,
    }];

    let base = SettingsView {
        screen: 0,
        hover: -1,
        power: true,
        excluded: false,
        unavailable: false,
        version: "0.4.0",
        rows: &general_rows,
    };

    let tab0 = render_settings(&base, 1);
    let tab1 = render_settings(
        &SettingsView {
            screen: 1,
            rows: &writing_rows,
            ..base
        },
        1,
    );
    let tab2 = render_settings(
        &SettingsView {
            screen: 2,
            rows: &app_rows,
            ..base
        },
        1,
    );
    let tab3 = render_settings(
        &SettingsView {
            screen: 3,
            rows: &privacy_rows,
            ..base
        },
        1,
    );

    let expected_1x = 660 * 396 * 3;
    for frame in [&tab0, &tab1, &tab2, &tab3] {
        assert_eq!(frame.len(), expected_1x);
    }
    assert_ne!(tab0, tab1);
    assert_ne!(tab1, tab2);
    assert_ne!(tab2, tab3);
    assert_ne!(tab0, tab3);

    // 2x scaling produces 4x pixel count.
    for screen in 0..=3 {
        let hi = render_settings(&SettingsView { screen, ..base }, 2);
        assert_eq!(hi.len(), expected_1x * 4);
    }

    // Hover reacts on rows, tabs, and Ilovalar footer buttons (7..=9).
    assert_ne!(tab0, render_settings(&SettingsView { hover: 0, ..base }, 1));
    assert_ne!(
        tab0,
        render_settings(&SettingsView { hover: 11, ..base }, 1)
    );
    assert_ne!(
        tab2,
        render_settings(
            &SettingsView {
                screen: 2,
                hover: 7,
                rows: &app_rows,
                ..base
            },
            1
        )
    );

    // Power, excluded, unavailable, and row toggles each change the rendered frame.
    assert_ne!(
        tab0,
        render_settings(
            &SettingsView {
                power: false,
                ..base
            },
            1
        )
    );
    assert_ne!(
        tab0,
        render_settings(
            &SettingsView {
                excluded: true,
                ..base
            },
            1
        )
    );
    assert_ne!(
        tab0,
        render_settings(
            &SettingsView {
                unavailable: true,
                ..base
            },
            1
        )
    );

    let toggled_rows = [
        SettingsRow {
            checked: false,
            ..general_rows[0]
        },
        general_rows[1],
    ];
    assert_ne!(
        tab0,
        render_settings(
            &SettingsView {
                rows: &toggled_rows,
                ..base
            },
            1
        )
    );
}

#[test]
fn four_row_settings_does_not_overlap_footer() {
    let rows = [
        SettingsRow {
            label: "Klaviatura",
            note: "Barcha ilovalarda klaviaturani yoqiş",
            checked: true,
        },
        SettingsRow {
            label: "Eski yozuv",
            note: "Oʻ va Gʻ bilan yoziş",
            checked: false,
        },
        SettingsRow {
            label: "macOS bilan işga tuşiriş",
            note: "Hisobga kirganingizda avtomatik yoqiladi",
            checked: false,
        },
        SettingsRow {
            label: "Birinçi söz…  ›",
            note: "",
            checked: false,
        },
    ];
    let frame = render_settings(
        &SettingsView {
            screen: 0,
            hover: 3,
            power: true,
            excluded: false,
            unavailable: false,
            version: "0.4.0",
            rows: &rows,
        },
        1,
    );
    let pixel = |x: usize, y: usize| -> [u8; 3] {
        let i = (y * 660 + x) * 3;
        [frame[i], frame[i + 1], frame[i + 2]]
    };

    // 4-qator hover foni (#eff6f3) footer (y=326) dan yuqorida joylashishi kerak.
    assert_eq!(pixel(500, 280), [0xef, 0xf6, 0xf3]);
    // 4-qator va footer orasidagi bo‘shliq (y=316..325) oq (#ffffff) bo‘lishi kerak.
    for y in 316..325 {
        assert_eq!(
            pixel(500, y),
            [0xff, 0xff, 0xff],
            "4-qator y={y} da footer bilan to‘qnashmasligi kerak"
        );
    }
    // Footer foni (#f3f8f6) 4-qator bilan yopilmasligi kerak.
    assert_eq!(pixel(500, 340), [0xf3, 0xf8, 0xf6]);
}

#[test]
fn status_subtitle_color_respects_unavailable_and_excluded() {
    let rows = [SettingsRow {
        label: "Klaviatura",
        note: "Barcha ilovalarda klaviaturani yoqiş",
        checked: true,
    }];
    let base = SettingsView {
        screen: 0,
        hover: -1,
        power: true,
        excluded: false,
        unavailable: false,
        version: "0.4.0",
        rows: &rows,
    };
    let subtitle_has_green = |frame: &[u8]| {
        (36..54).any(|y| {
            (62..170).any(|x| {
                let i = (y * 660 + x) * 3;
                // Faol yashil (#086756) matn piksellarini aniqlaymiz.
                frame[i] < 0x30 && frame[i + 1] > 0x55 && frame[i + 1] < 0x85 && frame[i + 2] < 0x70
            })
        })
    };
    let active = render_settings(&base, 1);
    let excluded = render_settings(
        &SettingsView {
            excluded: true,
            ..base
        },
        1,
    );
    let unavailable = render_settings(
        &SettingsView {
            unavailable: true,
            ..base
        },
        1,
    );
    assert!(
        subtitle_has_green(&active),
        "Faol holat yashil bo'lishi kerak"
    );
    assert!(
        !subtitle_has_green(&excluded),
        "Istisno holati faol yashil rangda chizilmasligi kerak"
    );
    assert!(
        !subtitle_has_green(&unavailable),
        "Ruxsat kerak holati faol yashil rangda chizilmasligi kerak"
    );
}

#[test]
fn release_intro_clears_and_recreates_waves() {
    // Calling release_intro before any render on a fresh thread must be a safe no-op.
    release_intro();
    let before = desktop_journey(0, 2000, 1, -1, 1);
    release_intro();
    let after = desktop_journey(0, 2000, 1, -1, 1);
    assert_eq!(before.len(), 800 * 520 * 3);
    assert_eq!(before, after);
}

#[test]
fn tray_menu_frame_renders_dimensions_and_hover() {
    let base = TrayMenuView {
        hover: -1,
        power: true,
        suggest: true,
        has_dictionary: true,
        excluded: false,
        unavailable: false,
    };
    let idle = render_tray_menu(&base, 1);
    let hovered = render_tray_menu(&TrayMenuView { hover: 2, ..base }, 1);
    let no_dict = render_tray_menu(
        &TrayMenuView {
            has_dictionary: false,
            ..base
        },
        1,
    );
    let retina = render_tray_menu(&base, 2);
    assert_eq!(idle.len(), 306 * 266 * 3);
    assert_eq!(retina.len(), (306 * 2) * (266 * 2) * 3);
    for (rgb, scale) in [(&idle, 1), (&retina, 2)] {
        let pixel = |x: usize, y: usize| {
            let start = (y * 306 * scale + x) * scale * 3;
            &rgb[start..start + 3]
        };
        assert_eq!(pixel(34, 28), [8, 102, 79]);
        assert_eq!(pixel(28, 28), [255; 3]);
        assert_eq!(pixel(34, 41), [255; 3]);
    }
    assert_ne!(idle, hovered);
    assert_ne!(idle, no_dict);
}

#[test]
fn journey_os_aware_labels_hints_and_page4_pill() {
    let journey_src = include_str!("journey.slint");
    assert!(journey_src.contains("Linux bilan işga tuşiriş"));
    assert!(journey_src.contains("macOS bilan işga tuşiriş"));
    assert!(journey_src.contains("Windows bilan işga tuşiriş"));

    assert_eq!(shortcut_label_for_os(TargetOs::MacOs), "Ctrl + Option + Y");
    assert_eq!(shortcut_label_for_os(TargetOs::Windows), "Ctrl + Alt + Y");
    assert_eq!(shortcut_label_for_os(TargetOs::Linux), "Ctrl + Alt + Y");

    let page3_autostart = JourneyState {
        page: 3,
        tick: 2000,
        power: true,
        old: false,
        motion: true,
        sound: true,
        suggest: true,
        indicator: true,
        autostart: true,
        unavailable: false,
        has_dictionary: true,
        last_toggle: Some(2),
    };
    assert_eq!(
        journey_hint_for_os(&page3_autostart, TargetOs::MacOs),
        "macOS oçilganda klaviatura işga tuşadi."
    );
    assert_eq!(
        journey_hint_for_os(&page3_autostart, TargetOs::Windows),
        "Windows oçilganda klaviatura işga tuşadi."
    );
    assert_eq!(
        journey_hint_for_os(&page3_autostart, TargetOs::Linux),
        "Linux oçilganda klaviatura işga tuşadi."
    );

    let p3_mac = render_journey_for_os(&page3_autostart, TargetOs::MacOs, 1);
    let p3_win = render_journey_for_os(&page3_autostart, TargetOs::Windows, 1);
    let p3_linux = render_journey_for_os(&page3_autostart, TargetOs::Linux, 1);
    assert_eq!(p3_linux.len(), 800 * 520 * 3);
    assert_ne!(p3_linux, p3_mac);
    assert_ne!(p3_linux, p3_win);
    assert_ne!(p3_mac, p3_win);

    // 4-sahifada Linux Windows taskbar emas, toza kapsula (pill) chizishi va Ctrl+Alt+Y ko‘rsatishi kerak.
    let page4 = JourneyState {
        page: 4,
        last_toggle: None,
        ..page3_autostart
    };
    assert_eq!(
        journey_hint_for_os(&page4, TargetOs::MacOs),
        "Meni yuqoridagi menyu panelidan topasiz."
    );
    assert_eq!(
        journey_hint_for_os(&page4, TargetOs::Linux),
        "Meni tizim panelidan topasiz."
    );
    let p4_mac = render_journey_for_os(&page4, TargetOs::MacOs, 1);
    let p4_win = render_journey_for_os(&page4, TargetOs::Windows, 1);
    let p4_linux = render_journey_for_os(&page4, TargetOs::Linux, 1);
    assert_ne!(p4_linux, p4_win);
    assert_ne!(p4_linux, p4_mac);
}

#[test]
fn settings_apps_and_about_tabs_render_with_linux_version() {
    let apps_empty = [SettingsRow {
        label: "Oçiq ilova topilmadi",
        note: "Oynalarni yangilaş uçun pastdagi tugmani bosing",
        checked: false,
    }];
    let about_rows = [
        SettingsRow {
            label: "Versiya",
            note: "0.4.0 (Linux)",
            checked: false,
        },
        SettingsRow {
            label: "Litsenziya",
            note: "MIT / Apache-2.0",
            checked: false,
        },
    ];
    let apps_frame = render_settings_for_os(
        &SettingsView {
            screen: 2,
            hover: -1,
            power: true,
            excluded: false,
            unavailable: false,
            version: "0.4.0-linux",
            rows: &apps_empty,
        },
        TargetOs::Linux,
        1,
    );
    let about_frame = render_settings_for_os(
        &SettingsView {
            screen: 4,
            hover: 14,
            power: true,
            excluded: false,
            unavailable: false,
            version: "0.4.0-linux",
            rows: &about_rows,
        },
        TargetOs::Linux,
        1,
    );
    assert_eq!(apps_frame.len(), 660 * 396 * 3);
    assert_eq!(about_frame.len(), 660 * 396 * 3);
    assert_ne!(apps_frame, about_frame);

    // "Ö" nishoni (x:16..52, y:18..54) sozlamalar oynasida yashil (#086756) matn bilan chizilishi kerak.
    let badge_has_symbol = (18..54).any(|y| {
        (16..52).any(|x| {
            let i = (y * 660 + x) * 3;
            about_frame[i] < 0x35 && about_frame[i + 1] > 0x55 && about_frame[i + 1] < 0x90
        })
    });
    assert!(badge_has_symbol, "Ö nishoni chizilishi kerak");
}
