//! Slint takliflarni chizadi. Win32 faqat tayyor kadrni ko'rsatadi.
use slint::{
    platform::{
        software_renderer::{MinimalSoftwareWindow, RepaintBufferType},
        WindowAdapter, WindowEvent,
    },
    ComponentHandle, PhysicalSize, Rgb8Pixel,
};
use std::{cell::RefCell, rc::Rc};

use yk_desktop_ui::{Host, Suggestions};
struct Panel {
    window: Rc<MinimalSoftwareWindow>,
    ui: Suggestions,
    pixels: Vec<Rgb8Pixel>,
    dib: Vec<u32>,
    scale: f32,
}
impl Panel {
    fn new() -> Self {
        let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        slint::platform::set_platform(Box::new(Host(window.clone()))).unwrap();
        let ui = Suggestions::new().unwrap();
        ui.show().unwrap();
        Self {
            window,
            ui,
            pixels: vec![],
            dib: vec![],
            scale: 0.,
        }
    }
    fn draw(
        &mut self,
        size: PhysicalSize,
        scale: f32,
        words: &[String],
        selected: usize,
        enter: bool,
        strip: bool,
    ) {
        if self.scale != scale {
            self.window.dispatch_event(WindowEvent::ScaleFactorChanged {
                scale_factor: scale,
            });
            self.scale = scale;
        }
        if self.window.size() != size {
            self.window.set_size(size);
        }
        self.ui.set_screen(0);
        self.ui.set_words(slint::ModelRc::new(slint::VecModel::from(
            words
                .iter()
                .map(|w| slint::SharedString::from(w.as_str()))
                .collect::<Vec<_>>(),
        )));
        self.ui.set_selected(selected as i32);
        self.ui.set_enter(enter);
        self.ui.set_strip(strip);
        let count = size.width as usize * size.height as usize;
        self.render(size, count);
    }
    fn render(&mut self, size: PhysicalSize, count: usize) {
        self.pixels.resize(count, Rgb8Pixel::default());
        self.window.request_redraw();
        self.window.draw_if_needed(|renderer| {
            renderer.render(&mut self.pixels, size.width as usize);
        });
        self.dib.clear();
        self.dib.extend(
            self.pixels
                .iter()
                .map(|p| u32::from_le_bytes([p.b, p.g, p.r, 0])),
        );
    }
}
#[cfg(feature = "desktop")]
pub fn release_intro() {
    PANEL.with_borrow_mut(|p| {
        p.ui.set_wave_image(slint::Image::default());
        p.pixels = Vec::new();
        p.dib = Vec::new();
    });
}
#[cfg(feature = "desktop")]
pub fn controls(
    (width, height, dpi): (i32, i32, i32),
    screen: i32,
    hover: i32,
    enabled: bool,
    excluded: bool,
    rows: &[(&str, &str, bool)],
    show: impl FnOnce(&[u32]),
) {
    PANEL.with(|cell| {
        let mut panel = cell.borrow_mut();
        let size = PhysicalSize::new(width as u32, height as u32);
        let scale = dpi as f32 / 96.;
        panel
            .window
            .dispatch_event(WindowEvent::ScaleFactorChanged {
                scale_factor: scale,
            });
        panel.scale = scale;
        panel.window.set_size(size);
        let ui = &panel.ui;
        if screen >= 2 {
            let rows: Vec<_> = rows
                .iter()
                .map(|&(label, note, checked)| yk_desktop_ui::SettingsRow {
                    label,
                    note,
                    checked,
                })
                .collect();
            let view = yk_desktop_ui::SettingsView {
                screen: (screen - 2) as u8,
                hover,
                power: enabled,
                excluded,
                unavailable: false,
                version: env!("CARGO_PKG_VERSION"),
                rows: &rows,
            };
            yk_desktop_ui::configure_settings(ui, &view, yk_desktop_ui::TargetOs::Windows);
        } else {
            let strings = |v: Vec<&str>| {
                slint::ModelRc::new(slint::VecModel::from(
                    v.into_iter()
                        .map(slint::SharedString::from)
                        .collect::<Vec<_>>(),
                ))
            };
            ui.set_version(env!("CARGO_PKG_VERSION").into());
            ui.set_labels(strings(rows.iter().map(|r| r.0).collect()));
            ui.set_notes(strings(rows.iter().map(|r| r.1).collect()));
            ui.set_flags(slint::ModelRc::new(slint::VecModel::from(
                std::iter::once(enabled)
                    .chain(rows.iter().map(|r| r.2))
                    .collect::<Vec<_>>(),
            )));
            ui.set_excluded(excluded);
            ui.set_hover(hover);
            if screen < 0 && ui.get_wave_image().size().width == 0 {
                ui.set_wave_image(yk_desktop_ui::waves());
            }
            ui.set_screen(screen);
        }
        panel.render(size, (width * height) as usize);
        show(&panel.dib);
    });
}
thread_local! {static PANEL:RefCell<Panel>=RefCell::new(Panel::new());}
pub fn frame(
    (width, height, dpi): (i32, i32, i32),
    words: &[String],
    selected: usize,
    enter: bool,
    strip: bool,
    show: impl FnOnce(&[u32]),
) {
    if width <= 0 || height <= 0 {
        return;
    }
    PANEL.with(|panel| {
        let mut p = panel.borrow_mut();
        p.draw(
            PhysicalSize::new(width as u32, height as u32),
            dpi as f32 / 96.,
            words,
            selected,
            enter,
            strip,
        );
        show(&p.dib);
    });
}
#[cfg(test)]
mod tests {
    #[test]
    fn selection_moves_at_desktop_scales() {
        for dpi in [96, 120, 144, 168, 192] {
            let words: Vec<String> = ["özbek", "özbekiston", "özbekça", "özbeklar", "özbeklik"]
                .into_iter()
                .map(String::from)
                .collect();
            #[cfg(feature = "desktop")]
            for old in [false, true] {
                let (w, h) = (620 * dpi / 96, 500 * dpi / 96);
                for screen in -5..=-1 {
                    super::controls(
                        (w, h, dpi),
                        screen,
                        2000,
                        true,
                        old,
                        &[
                            ("Ctrl + Alt + Y   ·   Yoqiş va öçiriş", "10:28", true),
                            ("", "25.12.2026", true),
                            ("", "", true),
                            ("", "", true),
                            ("", "", true),
                        ],
                        |buf| {
                            let pixel =
                                |x: i32, y: i32| buf[(y * dpi / 96 * w + x * dpi / 96) as usize];
                            if screen == -5 {
                                if dpi == 144 && !old {
                                    if let Some(path) = std::env::var_os("YK_TRAY_FRAME") {
                                        std::fs::write(
                                            path,
                                            buf.iter()
                                                .flat_map(|v| v.to_le_bytes())
                                                .collect::<Vec<_>>(),
                                        )
                                        .unwrap();
                                    }
                                }
                                assert!(
                                    (200..220).any(|x| (313..335).any(|y| pixel(x, y) == 0xaaf6d8))
                                );
                            }
                            assert_ne!(pixel(10, 10), 0xffffff);
                            assert_eq!(pixel(437, 444), 0xaaf6d8);
                        },
                    );
                }
            }
            #[cfg(feature = "desktop")]
            for page in 1..=6 {
                let (w, h) = if page == 1 { (306, 266) } else { (652, 398) };
                let (w, h) = (w * dpi / 96, h * dpi / 96);
                super::controls(
                    (w, h, dpi),
                    page,
                    -1,
                    true,
                    false,
                    &[("Klaviatura", "Faol", true)],
                    |buf| {
                        assert_eq!(buf.len(), (w * h) as usize);
                        let pixel =
                            |x: i32, y: i32| buf[(y * dpi / 96 * w + x * dpi / 96) as usize];
                        if page <= 3 {
                            assert_eq!(
                                pixel(
                                    if page == 1 { 251 } else { 598 },
                                    if page == 1 { 98 } else { 111 }
                                ),
                                0x086756
                            );
                        }
                        if page > 1 {
                            assert_eq!(pixel(7, 180), 0xf3f8f6, "page={page} dpi={dpi}");
                        }
                    },
                );
            }
            for chosen in [0, 2, 4] {
                let width = 910 * dpi / 96;
                super::frame(
                    (width, 48 * dpi / 96, dpi),
                    &words,
                    chosen,
                    false,
                    true,
                    |pixels| {
                        for i in 0..5 {
                            let offset =
                                (24 * dpi / 96 * width + (12 + i * 180) * dpi / 96) as usize;
                            assert_eq!(
                                pixels[offset],
                                if i as usize == chosen {
                                    0xd5f3e7
                                } else {
                                    0xffffff
                                }
                            );
                        }
                    },
                );
            }
            let w = 282 * dpi / 96;
            let h = 86 * dpi / 96;
            for selected in [0, 1] {
                super::frame(
                    (w, h, dpi),
                    &["özbekiston".into(), "Ğişt".into()],
                    selected,
                    false,
                    false,
                    |pixels| {
                        assert_eq!(pixels.len(), (w * h) as usize);
                        for row in [0, 1] {
                            let offset = ((24 + row * 38) * dpi / 96 * w + 160 * dpi / 96) as usize;
                            assert_eq!(
                                pixels[offset],
                                if selected == row as usize {
                                    0xd5f3e7
                                } else {
                                    0xffffff
                                }
                            );
                        }
                        assert!(pixels.iter().filter(|p| **p < 0x508080).count() > 50);
                    },
                );
            }
        }
    }
}
