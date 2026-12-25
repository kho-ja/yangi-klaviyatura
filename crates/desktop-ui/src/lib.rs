//! Umumiy Slint oynalari va dasturiy chizish.
use slint::{
    platform::{
        software_renderer::{MinimalSoftwareWindow, RepaintBufferType},
        Platform, WindowAdapter, WindowEvent,
    },
    ComponentHandle, PhysicalSize, Rgb8Pixel,
};
use std::rc::Rc;

slint::slint! {
#[edition = "1.19"]
import { Journey } from "journey.slint";
export component Suggestions inherits Window {
    background:#ffffff;
    in property<string> family:"Segoe UI"; default-font-family:root.family;
    in property<bool> unavailable;
    in property<bool> desktop;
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
    in property<image> wave-image;
    if screen<0:Journey {unavailable:root.unavailable;desktop:root.desktop;shortcut:root.shortcut;waves:root.wave-image;width:root.width;height:root.height;page:-root.screen - 1;tick:root.hover;old:root.excluded;flags:root.flags;hint:root.labels[0];clock-text:root.notes[0];date-text:root.notes[1];}
    if screen > 0 : Rectangle {
        width:root.width;height:root.height;
        background: #ffffff; border-radius:root.screen==1 ? 12px : 0px; border-color:#dce5e1; border-width:1px;
        property<bool> menu:root.screen==1;
        property<length> left:menu ? 0px : 186px;
        if !menu:Rectangle {x:0px;y:0px;height:root.height;width:186px; background:#f3f8f6;}
        Rectangle {
            x:16px;y:18px;width:36px;height:36px;border-radius:11px;background:#dbefe7;
            if root.desktop: Text {text:"Ö";color:#086756;font-size:21px;font-weight:600;horizontal-alignment:center;vertical-alignment:center;}
        }
        Text {x:62px;y:15px;text:parent.menu ? "Yangi Klaviyatura" : "Klaviatura";font-size:15px;font-weight:600;color:#172e2a;}
        Text {x:62px;y:36px;text:root.unavailable ? "Ruxsat kerak" : root.flags[0] ? root.excluded ? "Istisno" : "Faol" : "Öçirilgan";font-size:13px;color:root.flags[0] ? #086756 : #667976;}
        if !menu: Text {x:212px;y:22px;text:root.tabs[root.screen - 2];font-size:23px;font-weight:600;color:#172e2a;}
        if !menu: Rectangle {x:186px;width:1px;height:root.height;background:#dce5e1;}
        for tab[j] in root.tabs: Rectangle {
            visible:root.screen>1;
            x:12px;y:83px + j*46px;width:162px;height:40px;border-radius:9px;
            background:root.hover==j+10 ? #c9e7dd : root.screen==j+2 ? #dbefe7 : transparent;
            Text {x:14px;text:tab;font-size:14px;font-weight:root.screen==j+2 ? 600 : 400;color:root.screen==j+2 ? #086756 : #425b56;vertical-alignment:center;}
        }
        if !menu:Text{x:24px;y:359px;text:"Desktop   ·   "+root.version;font-size:12px;color:#637b75;}
        Rectangle {x:parent.left + 16px;y:70px;width:parent.width - parent.left - 32px;height:1px;background:#dce5e1;}
        for label[i] in root.labels: Rectangle {
            x:parent.left+8px;y:76px+i*(parent.menu ? 45px : 72px);
            width:parent.width - parent.left - 16px;height:parent.menu ? 44px : 70px;
            background:root.hover==i ? #eff6f3 : transparent;border-radius:9px;
            Text {x:14px;y:root.screen==1 ? 11px : 12px;width:parent.width - 80px;overflow:elide;text:label;color:root.screen==1 && i==3 ? #9c3d38 : #172e2a;font-size:15px;font-weight:root.screen==1 ? 400 : 600;}
            if root.screen>1:Text{x:14px;y:36px;text:root.notes[i];font-size:13px;color:#596b69;}
            if root.screen<=4 && root.notes[i]!="" && label!="Oçiq ilova topilmadi":Rectangle{
                x:parent.width - 57px;y:(parent.height - 22px)/2;width:42px;height:22px;border-radius:11px;
                background:root.flags[i+1] ? #086756 : #859793;
                Rectangle{x:root.flags[i+1] ? 23px : 3px;y:3px;width:16px;height:16px;border-radius:8px;background:white;}
            }
            if root.screen==1 && i==2:Text{x:parent.width - 32px;y:5px;text:"›";font-size:22px;color:#52746f;}
        }
        if menu:Rectangle{x:16px;y:165px;height:1px;width:parent.width - 32px;background:#dce5e1;}
        if root.screen==4:Rectangle{
            x:208px;y:326px;width:422px;height:48px;border-radius:10px;background:#f3f8f6;
            for title[k] in ["↻   Röyxatni yangilaş","‹  Oldingi","Keyingi  ›"]:Rectangle{
                x:k==0 ? 0px : k==1 ? 210px : 313px;width:k==0 ? 210px : 103px;height:48px;
                border-radius:10px;background:root.hover==7+k ? #dbefe7 : transparent;
                Text{text:title;font-size:14px;color:#086756;horizontal-alignment:center;vertical-alignment:center;}
            }
        }
        if !menu && root.screen!=4:Rectangle{x:208px;y:326px;width:parent.width - 230px;height:48px;border-radius:10px;background:#f3f8f6;
            Text{x:13px;vertical-alignment:center;text:"Yoqiş va öçiriş";font-size:13px;color:#425b56;}
            Text{x:parent.width - 122px;vertical-alignment:center;text:root.shortcut;font-size:14px;font-weight:600;color:#086756;}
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

/// Bitlar tartibi: quvvat, eski yozuv, takliflar, til modeli.
pub fn settings_frame(bits: u8, scale: u8, version: &str) -> Vec<u8> {
    render(660, 396, scale, |ui| {
        ui.set_desktop(true);
        ui.set_screen(2);
        ui.set_unavailable(bits & 32 != 0);
        ui.set_version(version.into());
        if cfg!(target_os = "macos") {
            ui.set_shortcut("⌃ Option Y".into());
        }
        ui.set_tabs(strings(&["Asosiy", "Yozuv"]));
        let writing = bits & 16 != 0;
        ui.set_screen(if writing { 3 } else { 2 });
        let (labels, notes, offset) = if writing {
            (
                ["Söz takliflari", "Til modeli"],
                [
                    "Yozayotganda luğatdan söz taklif qiliş",
                    "Söz tanlaşda kontekstni hisobga oliş",
                ],
                2,
            )
        } else {
            (
                ["Klaviatura", "Eski yozuv"],
                [
                    "Barcha ilovalarda klaviaturani yoqiş",
                    "Oʻ va Gʻ bilan yoziş",
                ],
                0,
            )
        };
        ui.set_labels(strings(&labels));
        ui.set_notes(strings(&notes));
        ui.set_flags(slint::ModelRc::new(slint::VecModel::from(vec![
            bits & 1 != 0,
            bits & (1 << offset) != 0,
            bits & (2 << offset) != 0,
        ])));
    })
}

/// Takliflar oynasida bir vaqtda beshtagacha so‘z ko‘rsatiladi.
pub fn popup_frame(words: &[&str], selected: Option<usize>, scale: u8) -> Vec<u8> {
    let rows = words.len().min(5);
    render(282, 10 + 38 * rows as u32, scale, |ui| {
        ui.set_screen(0);
        ui.set_selected(selected.filter(|i| *i < rows).map_or(-1, |i| i as i32));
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

/// Sinov maydonining matni va kursorini tizimning o‘zi chizadi.
pub fn journey_frame(
    page: u8,
    tick: u32,
    flags: [bool; 6],
    old: bool,
    hint: &str,
    scale: u8,
) -> Vec<u8> {
    render(800, 520, scale, |ui| {
        ui.set_unavailable(flags[2] && cfg!(target_os = "macos"));
        ui.set_desktop(!cfg!(target_os = "windows"));
        if cfg!(target_os = "macos") {
            ui.set_shortcut("Ctrl + Option + Y".into());
        }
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

/// Tizim oynasi bilan bir xil sozlamalardan foydalanadi.
pub fn desktop_journey(page: u8, tick: u32, bits: u8, scale: u8) -> Vec<u8> {
    let power = bits & 1 != 0;
    let mac = cfg!(target_os = "macos");
    let hint = match page {
        0 => "Özbekça qanday yozasiz?",
        1 if mac => "Ctrl + Option + L bilan ham almaştirasiz.",
        1 => "Ctrl + Alt + L bilan ham almaştirasiz.",
        2 if bits & 32 != 0 => "Sinov uçun Accessibility ruxsatini bering.",
        2 => "↑ ↓   Tanlaş     Tab   Qabul qiliş     Esc   Yopiş",
        3 => "Tanlovlaringiz avtomatik saqlanadi.",
        _ if mac => "Meni yuqoridagi menyu panelidan topasiz.",
        _ => "Meni tizim panelidan topasiz.",
    };
    journey_frame(
        page,
        tick,
        [
            power,
            bits & 64 == 0,
            bits & 32 != 0,
            bits & 4 != 0,
            bits & 8 != 0,
            power,
        ],
        bits & 2 != 0,
        hint,
        scale,
    )
}

fn render(width: u32, height: u32, scale: u8, configure: impl FnOnce(&Suggestions)) -> Vec<u8> {
    thread_local! {
        static VIEW: (Rc<MinimalSoftwareWindow>, Suggestions) = {
            let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
            slint::platform::set_platform(Box::new(Host(window.clone()))).unwrap();
            let ui = Suggestions::new().unwrap();
            ui.show().unwrap();
            (window, ui)
        };
    }
    VIEW.with(|(window, ui)| {
        let scale = u32::from(scale.clamp(1, 4));
        let size = PhysicalSize::new(width * scale, height * scale);
        window.dispatch_event(WindowEvent::ScaleFactorChanged {
            scale_factor: scale as f32,
        });
        window.set_size(size);
        ui.set_family(Default::default());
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
    let popup = popup_frame(&["özbek", "özbekiston"], Some(0), 1);
    assert_eq!(popup.len(), 282 * 86 * 3);
    assert!(popup != popup_frame(&["özbek", "özbekiston"], Some(1), 1));
    for page in 0..5 {
        assert_eq!(
            journey_frame(page, 2000, [true; 6], false, "", 1).len(),
            800 * 520 * 3
        );
    }
    assert_ne!(
        desktop_journey(1, 2000, 1, 1),
        desktop_journey(1, 2000, 3, 1)
    );
    assert_ne!(
        desktop_journey(3, 2000, 1, 1),
        desktop_journey(3, 2000, 5, 1)
    );
    assert_ne!(settings_frame(33, 1, "test"), settings_frame(1, 1, "test"));
    let first = settings_frame(1, 1, "test");
    assert_eq!(first.len(), 660 * 396 * 3);
    assert_ne!(first, settings_frame(3, 1, "test"));
    assert_ne!(first, settings_frame(17, 1, "test"));
    assert_eq!(settings_frame(15, 2, "test").len(), first.len() * 4);
}
