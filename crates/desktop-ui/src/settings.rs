//! Slint va tizim oynalari bitta mantiqiy piksel koordinatalaridan foydalanadi.
use super::SettingsRect;

pub const SETTINGS_WIDTH: i32 = 660;
pub const SETTINGS_HEIGHT: i32 = 396;
pub const SETTINGS_TABS: [&str; 5] = ["Umumiy", "Yoziş", "Ilovalar", "Maxfiylik", "Haqida"];

/// Slint va tizim oynasi bir xil amalni topishi uchun ID lar o‘zgarmas bo‘lishi kerak.
/// Qatorlar 0–3, ilovalar tugmalari 7–9, yon bo‘limlar 10–14.
pub fn settings_rect(tab: u8, id: i32) -> SettingsRect {
    let (x, y, w, h) = match id {
        0..=3 => {
            let pitch = if tab <= 1 { 60 } else { 72 };
            (194, 76 + pitch * id, SETTINGS_WIDTH - 202, pitch - 2)
        }
        7 => (208, 326, 210, 48),
        8 => (418, 326, 103, 48),
        9 => (521, 326, 103, 48),
        10..=14 => (12, 83 + (id - 10) * 46, 162, 40),
        _ => (0, 0, 0, 0),
    };
    SettingsRect { x, y, w, h }
}

/// Sichqoncha va klaviatura faqat ayni paytda ishlaydigan tugmalarni tanlaydi.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SettingsInput {
    pub tab: u8,
    pub apps: usize,
    pub dictionary: bool,
    pub model: bool,
}

impl SettingsInput {
    pub fn targets(self) -> impl Iterator<Item = i32> {
        (10..=14).chain((0..=9).filter(move |&id| match self.tab {
            0 => id < 4,
            1 => (id == 0 && self.dictionary) || (id == 1 && self.model) || id == 2,
            2 => (id as usize) < self.apps.min(3) || id >= 7,
            4 => id == 2,
            _ => false,
        }))
    }

    pub fn hit(self, x: i32, y: i32) -> i32 {
        self.targets()
            .find(|&id| {
                let r = settings_rect(self.tab, id);
                (r.x..r.x + r.w).contains(&x) && (r.y..r.y + r.h).contains(&y)
            })
            .unwrap_or(-1)
    }
}

#[test]
fn settings_edges_and_focus_agree() {
    let input = SettingsInput {
        tab: 0,
        apps: 2,
        dictionary: false,
        model: true,
    };
    for (tab, rows) in [
        (0, vec![0, 1, 2, 3]),
        (1, vec![1, 2]),
        (2, vec![0, 1, 7, 8, 9]),
        (3, vec![]),
        (4, vec![2]),
    ] {
        let input = SettingsInput { tab, ..input };
        assert_eq!(input.targets().skip(5).collect::<Vec<_>>(), rows);
        for id in input.targets() {
            let r = settings_rect(tab, id);
            assert_eq!(input.hit(r.x, r.y), id);
            assert_eq!(input.hit(r.x + r.w - 1, r.y + r.h - 1), id);
            assert_ne!(input.hit(r.x + r.w, r.y), id);
            assert_eq!(input.hit(r.x, r.y + r.h), -1);
        }
    }
    assert_eq!(input.hit(651, 133), 0);
    assert_eq!(input.hit(300, 134), -1);
    assert_eq!(input.hit(300, 135), -1);
    assert_eq!(
        SettingsInput {
            tab: 2,
            apps: 0,
            ..input
        }
        .hit(300, 100),
        -1
    );
}
