//! Ko‘p monitorli macOS muhitida takliflar oynasini joylashtirish geometriyasi.
//!
//! Koordinatalar AppKit pastki-chap boshlanish tizimida (`NSRect` / `NSScreen.visibleFrame`)
//! hisoblanadi, AX esa yuqori-chap boshlanishdan foydalangani uchun alohida ag‘darish funksiyasi berilgan.

/// AppKit koordinata tizimidagi to‘rtburchak (pastki-chap burchak boshlanishi).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScreenRect {
    /// Chap chetining X koordinatasi.
    pub x: f64,
    /// Pastki chetining Y koordinatasi.
    pub y: f64,
    /// Kengligi.
    pub width: f64,
    /// Balandligi.
    pub height: f64,
}

/// AppKit koordinata tizimidagi nuqta (pastki-chap burchak boshlanishi).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    /// X koordinatasi.
    pub x: f64,
    /// Y koordinatasi.
    pub y: f64,
}

/// AX (yuqori-chap boshlanish) kursor to‘rtburchagini AppKit (pastki-chap boshlanish) tizimiga o‘giradi.
pub fn ax_caret_to_appkit(
    ax_x: f64,
    ax_y: f64,
    ax_w: f64,
    ax_h: f64,
    primary_screen_max_y: f64,
) -> ScreenRect {
    ScreenRect {
        x: ax_x,
        y: primary_screen_max_y - (ax_y + ax_h),
        width: ax_w,
        height: ax_h,
    }
}

fn contains_point(screen: ScreenRect, px: f64, py: f64) -> bool {
    px >= screen.x
        && px <= screen.x + screen.width
        && py >= screen.y
        && py <= screen.y + screen.height
}

fn clamp_to_screen(x: f64, y: f64, screen: ScreenRect, popup_w: f64, popup_h: f64) -> Point {
    let max_x = (screen.x + screen.width - popup_w).max(screen.x);
    let max_y = (screen.y + screen.height - popup_h).max(screen.y);
    let clamped_x = if x.is_finite() {
        x.clamp(screen.x, max_x)
    } else {
        screen.x
    };
    let clamped_y = if y.is_finite() {
        y.clamp(screen.y, max_y)
    } else {
        screen.y
    };
    Point {
        x: clamped_x,
        y: clamped_y,
    }
}

/// Takliflar oynasining pastki-chap burchagini kursor va barcha ekranlar chegarasiga qarab hisoblaydi.
pub fn place_popup(
    caret: Option<ScreenRect>,
    screens: &[ScreenRect],
    active_screen: ScreenRect,
    popup_w: f64,
    popup_h: f64,
) -> Point {
    const GAP: f64 = 5.0;
    const FALLBACK_BOTTOM_MARGIN: f64 = 48.0;

    if let Some(c) = caret.filter(|c| {
        c.height > 0.0
            && c.x.is_finite()
            && c.y.is_finite()
            && c.width.is_finite()
            && c.height.is_finite()
    }) {
        let cx = c.x + c.width / 2.0;
        let cy = c.y + c.height / 2.0;
        let screen = screens
            .iter()
            .copied()
            .find(|&s| contains_point(s, cx, cy))
            .unwrap_or(active_screen);

        let mut y = c.y - popup_h - GAP;
        if y < screen.y {
            y = c.y + c.height + GAP;
        }
        return clamp_to_screen(c.x, y, screen, popup_w, popup_h);
    }

    let x = active_screen.x + (active_screen.width - popup_w) / 2.0;
    let y = active_screen.y + FALLBACK_BOTTOM_MARGIN;
    clamp_to_screen(x, y, active_screen, popup_w, popup_h)
}

/// Objective-C qatlamidan AX kursor koordinatasini AppKit tizimiga o‘giradi.
#[cfg(target_os = "macos")]
#[no_mangle]
pub extern "C" fn yk_ax_caret_to_appkit(
    ax_x: f64,
    ax_y: f64,
    ax_w: f64,
    ax_h: f64,
    primary_screen_max_y: f64,
) -> ScreenRect {
    ax_caret_to_appkit(ax_x, ax_y, ax_w, ax_h, primary_screen_max_y)
}

/// Objective-C qatlamidan takliflar oynasi o‘rnini hisoblaydi.
///
/// # Safety
/// `caret` null bo‘lishi mumkin; null bo‘lmasa, yaroqli `ScreenRect` ga ishora qilishi shart.
/// `screen_count > 0` bo‘lsa, `screens` kamida `screen_count` ta `ScreenRect` elementiga ishora qilishi shart.
#[cfg(target_os = "macos")]
#[no_mangle]
pub unsafe extern "C" fn yk_place_popup(
    caret: *const ScreenRect,
    screens: *const ScreenRect,
    screen_count: usize,
    active_screen: ScreenRect,
    popup_w: f64,
    popup_h: f64,
) -> Point {
    // SAFETY: Chaqiruvchi null bo‘lmagan `caret` yaroqli `ScreenRect` ekanini kafolatlaydi.
    let caret = if caret.is_null() {
        None
    } else {
        Some(unsafe { *caret })
    };
    // SAFETY: Chaqiruvchi `screen_count` uzunlikdagi yaroqli `ScreenRect` massivini beradi.
    let screens = if screens.is_null() || screen_count == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(screens, screen_count) }
    };
    place_popup(caret, screens, active_screen, popup_w, popup_h)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PRIMARY: ScreenRect = ScreenRect {
        x: 0.0,
        y: 25.0,
        width: 1440.0,
        height: 850.0,
    };
    const LEFT: ScreenRect = ScreenRect {
        x: -1920.0,
        y: 0.0,
        width: 1920.0,
        height: 1055.0,
    };
    const RIGHT: ScreenRect = ScreenRect {
        x: 1440.0,
        y: 0.0,
        width: 1920.0,
        height: 1055.0,
    };
    const ABOVE: ScreenRect = ScreenRect {
        x: 0.0,
        y: 900.0,
        width: 1920.0,
        height: 1055.0,
    };

    #[test]
    fn ax_caret_flips_y_relative_to_primary_screen_height() {
        let r = ax_caret_to_appkit(120.0, 50.0, 2.0, 20.0, 900.0);
        assert_eq!(
            r,
            ScreenRect {
                x: 120.0,
                y: 830.0,
                width: 2.0,
                height: 20.0,
            }
        );

        let above = ax_caret_to_appkit(300.0, -200.0, 2.0, 20.0, 900.0);
        assert_eq!(
            above,
            ScreenRect {
                x: 300.0,
                y: 1080.0,
                width: 2.0,
                height: 20.0,
            }
        );
    }

    #[test]
    fn places_popup_below_caret_on_primary_display() {
        let caret = ScreenRect {
            x: 400.0,
            y: 500.0,
            width: 2.0,
            height: 20.0,
        };
        let p = place_popup(Some(caret), &[PRIMARY], PRIMARY, 282.0, 200.0);
        assert_eq!(p, Point { x: 400.0, y: 295.0 });
    }

    #[test]
    fn flips_above_caret_near_bottom_edge() {
        let caret = ScreenRect {
            x: 400.0,
            y: 100.0,
            width: 2.0,
            height: 20.0,
        };
        let p = place_popup(Some(caret), &[PRIMARY], PRIMARY, 282.0, 200.0);
        assert_eq!(p, Point { x: 400.0, y: 125.0 });
    }

    #[test]
    fn clamps_to_right_and_left_edges_of_caret_screen() {
        let right_edge_caret = ScreenRect {
            x: 1350.0,
            y: 500.0,
            width: 2.0,
            height: 20.0,
        };
        let p = place_popup(Some(right_edge_caret), &[PRIMARY], PRIMARY, 282.0, 200.0);
        assert_eq!(
            p,
            Point {
                x: 1158.0,
                y: 295.0
            }
        );

        let left_edge_caret = ScreenRect {
            x: -10.0,
            y: 500.0,
            width: 2.0,
            height: 20.0,
        };
        let p = place_popup(Some(left_edge_caret), &[PRIMARY], PRIMARY, 282.0, 200.0);
        assert_eq!(p, Point { x: 0.0, y: 295.0 });
    }

    #[test]
    fn picks_secondary_display_left_right_and_above() {
        let screens = [PRIMARY, LEFT, RIGHT, ABOVE];

        let left_caret = ScreenRect {
            x: -500.0,
            y: 400.0,
            width: 2.0,
            height: 20.0,
        };
        assert_eq!(
            place_popup(Some(left_caret), &screens, PRIMARY, 282.0, 200.0),
            Point {
                x: -500.0,
                y: 195.0
            }
        );

        let right_caret = ScreenRect {
            x: 3200.0,
            y: 50.0,
            width: 2.0,
            height: 20.0,
        };
        assert_eq!(
            place_popup(Some(right_caret), &screens, PRIMARY, 282.0, 200.0),
            Point { x: 3078.0, y: 75.0 }
        );

        let above_caret = ScreenRect {
            x: 200.0,
            y: 1200.0,
            width: 2.0,
            height: 20.0,
        };
        assert_eq!(
            place_popup(Some(above_caret), &screens, PRIMARY, 282.0, 200.0),
            Point { x: 200.0, y: 995.0 }
        );
    }

    #[test]
    fn falls_back_to_bottom_center_of_active_screen_without_valid_caret() {
        let expected = Point {
            x: PRIMARY.x + (PRIMARY.width - 282.0) / 2.0,
            y: PRIMARY.y + 48.0,
        };
        assert_eq!(
            place_popup(None, &[PRIMARY, RIGHT], PRIMARY, 282.0, 200.0),
            expected
        );

        let zero_height = ScreenRect {
            x: 200.0,
            y: 200.0,
            width: 2.0,
            height: 0.0,
        };
        assert_eq!(
            place_popup(Some(zero_height), &[PRIMARY, RIGHT], PRIMARY, 282.0, 200.0),
            expected
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn c_abi_places_popup_with_and_without_caret() {
        let screens = [PRIMARY, RIGHT];
        let caret = yk_ax_caret_to_appkit(400.0, 380.0, 2.0, 20.0, 900.0);
        // SAFETY: `caret` va `screens` joriy stekda yaroqli.
        let placed = unsafe {
            yk_place_popup(
                &caret,
                screens.as_ptr(),
                screens.len(),
                PRIMARY,
                282.0,
                200.0,
            )
        };
        assert_eq!(placed, Point { x: 400.0, y: 295.0 });

        // SAFETY: `caret` null, `screens` yaroqli.
        let fallback = unsafe {
            yk_place_popup(
                std::ptr::null(),
                screens.as_ptr(),
                screens.len(),
                PRIMARY,
                282.0,
                200.0,
            )
        };
        assert_eq!(
            fallback,
            Point {
                x: PRIMARY.x + (PRIMARY.width - 282.0) / 2.0,
                y: PRIMARY.y + 48.0,
            }
        );
    }
}
