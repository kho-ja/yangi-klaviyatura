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

/// AX kursor to‘rtburchagi yaroqli deb qabul qilinadigan minimal balandlik (nuqta).
pub const MIN_CARET_HEIGHT: f64 = 4.0;

/// Matn maydoni ramkasidan zaxira langar olish uchun maksimal balandlik (nuqta).
pub const MAX_ELEMENT_FALLBACK_HEIGHT: f64 = 300.0;

/// Zaxira matn maydoni langarining chapdan surilishi (nuqta).
const ELEMENT_FALLBACK_X_OFFSET: f64 = 12.0;

/// Zaxira matn maydoni langarining maksimal balandligi (nuqta).
const ELEMENT_FALLBACK_ANCHOR_MAX_HEIGHT: f64 = 32.0;

/// AX kursor to‘rtburchagi chekli koordinatalarga va yetarli balandlikka ega ekanini tekshiradi.
pub fn is_valid_ax_caret(rect: ScreenRect) -> bool {
    rect.x.is_finite()
        && rect.y.is_finite()
        && rect.width.is_finite()
        && rect.height.is_finite()
        && rect.height >= MIN_CARET_HEIGHT
}

/// Oldingi belgi chegarasining o‘ng chetidan 1 nuqta kenglikdagi kursor to‘rtburchagini yasaydi.
pub fn ax_caret_at_glyph_right_edge(glyph: ScreenRect) -> Option<ScreenRect> {
    if !is_valid_ax_caret(glyph) || glyph.width < 0.0 {
        return None;
    }
    let right_x = glyph.x + glyph.width;
    if !right_x.is_finite() {
        return None;
    }
    Some(ScreenRect {
        x: right_x,
        y: glyph.y,
        width: 1.0,
        height: glyph.height,
    })
}

/// Kichik matn maydoni (`AXPosition` + `AXSize`) ramkasidan zaxira kursor langarini hisoblaydi.
pub fn ax_element_box_anchor(pos: Point, width: f64, height: f64) -> Option<ScreenRect> {
    if !pos.x.is_finite()
        || !pos.y.is_finite()
        || !width.is_finite()
        || !height.is_finite()
        || width <= 0.0
        || height <= 0.0
        || height > MAX_ELEMENT_FALLBACK_HEIGHT
    {
        return None;
    }
    Some(ScreenRect {
        x: pos.x + ELEMENT_FALLBACK_X_OFFSET,
        y: pos.y,
        width: 1.0,
        height: height.min(ELEMENT_FALLBACK_ANCHOR_MAX_HEIGHT),
    })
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

/// Gorizontal taklif tasmasi (`strip`) uchun ekran kengligiga mos o‘lcham va ustunlar sonini hisoblaydi.
///
/// Kursor koordinatasi olinmagan ilovalarda pastki-markaziy tasma ekran chegarasidan chiqib
/// ketmasligi uchun maksimal 5 ustun ekran kengligiga qarab qisqartiriladi.
pub fn strip_dimensions(count: usize, screen_width: f64) -> (f64, f64, usize) {
    const STRIP_HEIGHT: f64 = 48.0;
    const MARGIN: f64 = 24.0;
    const PADDING: f64 = 10.0;
    const MIN_COL_WIDTH: f64 = 160.0;
    const IDEAL_COL_WIDTH: f64 = 180.0;

    let n = count.min(5);
    if n == 0 || !screen_width.is_finite() || screen_width <= MARGIN + PADDING {
        return (0.0, STRIP_HEIGHT, 0);
    }
    let limit = screen_width - MARGIN;
    let fit = ((limit - PADDING) / MIN_COL_WIDTH).floor().max(1.0) as usize;
    let cols = fit.min(n);
    let width = (IDEAL_COL_WIDTH * cols as f64 + PADDING).min(limit);
    (width, STRIP_HEIGHT, cols)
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

/// Objective-C qatlamidan AX kursor to‘rtburchagi yaroqliligini tekshiradi.
#[cfg(target_os = "macos")]
#[no_mangle]
pub extern "C" fn yk_ax_caret_valid(rect: ScreenRect) -> bool {
    is_valid_ax_caret(rect)
}

/// Objective-C qatlamidan oldingi belgi chegarasining o‘ng chetidan kursor to‘rtburchagini yasaydi.
///
/// # Safety
/// `out` null bo‘lmasa, yaroqli `ScreenRect` ga ishora qilishi shart.
#[cfg(target_os = "macos")]
#[no_mangle]
pub unsafe extern "C" fn yk_ax_caret_from_glyph(glyph: ScreenRect, out: *mut ScreenRect) -> bool {
    if out.is_null() {
        return false;
    }
    if let Some(rect) = ax_caret_at_glyph_right_edge(glyph) {
        // SAFETY: Chaqiruvchi `out` null emas va yaroqli `ScreenRect` ga ishora qilishini kafolatlaydi.
        unsafe { *out = rect };
        true
    } else {
        false
    }
}

/// Objective-C qatlamidan kichik matn maydoni ramkasidan zaxira kursor langarini hisoblaydi.
///
/// # Safety
/// `out` null bo‘lmasa, yaroqli `ScreenRect` ga ishora qilishi shart.
#[cfg(target_os = "macos")]
#[no_mangle]
pub unsafe extern "C" fn yk_ax_element_box_anchor(
    pos_x: f64,
    pos_y: f64,
    width: f64,
    height: f64,
    out: *mut ScreenRect,
) -> bool {
    if out.is_null() {
        return false;
    }
    if let Some(rect) = ax_element_box_anchor(Point { x: pos_x, y: pos_y }, width, height) {
        // SAFETY: Chaqiruvchi `out` null emas va yaroqli `ScreenRect` ga ishora qilishini kafolatlaydi.
        unsafe { *out = rect };
        true
    } else {
        false
    }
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

/// Objective-C qatlamidan gorizontal taklif tasmasi (`strip`) o‘lchamlarini hisoblaydi.
///
/// # Safety
/// `out_width`, `out_height` va `out_cols` null bo‘lmasa, yaroqli xotiraga ishora qilishi shart.
#[cfg(target_os = "macos")]
#[no_mangle]
pub unsafe extern "C" fn yk_strip_dimensions(
    count: usize,
    screen_width: f64,
    out_width: *mut f64,
    out_height: *mut f64,
    out_cols: *mut usize,
) {
    let (w, h, cols) = strip_dimensions(count, screen_width);
    if !out_width.is_null() {
        // SAFETY: Chaqiruvchi null bo‘lmagan `out_width` yaroqli `f64` ekanini kafolatlaydi.
        unsafe { *out_width = w };
    }
    if !out_height.is_null() {
        // SAFETY: Chaqiruvchi null bo‘lmagan `out_height` yaroqli `f64` ekanini kafolatlaydi.
        unsafe { *out_height = h };
    }
    if !out_cols.is_null() {
        // SAFETY: Chaqiruvchi null bo‘lmagan `out_cols` yaroqli `usize` ekanini kafolatlaydi.
        unsafe { *out_cols = cols };
    }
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
    let caret = if caret.is_null() {
        None
    } else {
        // SAFETY: Chaqiruvchi null bo‘lmagan `caret` yaroqli `ScreenRect` ekanini kafolatlaydi.
        Some(unsafe { *caret })
    };
    let screens = if screens.is_null() || screen_count == 0 {
        &[]
    } else {
        // SAFETY: Chaqiruvchi `screen_count` uzunlikdagi yaroqli `ScreenRect` massivini beradi.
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

    #[test]
    fn ax_caret_validation_rejects_collapsed_and_non_finite_rects() {
        assert!(is_valid_ax_caret(ScreenRect {
            x: 10.0,
            y: 20.0,
            width: 0.0,
            height: 4.0,
        }));
        assert!(!is_valid_ax_caret(ScreenRect {
            x: 0.0,
            y: 956.0,
            width: 0.0,
            height: 0.0,
        }));
        assert!(!is_valid_ax_caret(ScreenRect {
            x: 10.0,
            y: 20.0,
            width: 1.0,
            height: 3.9,
        }));
        assert!(!is_valid_ax_caret(ScreenRect {
            x: f64::NAN,
            y: 20.0,
            width: 1.0,
            height: 16.0,
        }));
    }

    #[test]
    fn glyph_right_edge_places_caret_after_preceding_character() {
        let glyph = ScreenRect {
            x: 120.0,
            y: 340.0,
            width: 8.5,
            height: 18.0,
        };
        assert_eq!(
            ax_caret_at_glyph_right_edge(glyph),
            Some(ScreenRect {
                x: 128.5,
                y: 340.0,
                width: 1.0,
                height: 18.0,
            })
        );
        assert_eq!(
            ax_caret_at_glyph_right_edge(ScreenRect {
                x: 120.0,
                y: 340.0,
                width: 8.5,
                height: 2.0,
            }),
            None
        );
        assert_eq!(
            ax_caret_at_glyph_right_edge(ScreenRect {
                x: 120.0,
                y: 340.0,
                width: -1.0,
                height: 18.0,
            }),
            None
        );
    }

    #[test]
    fn element_box_anchor_accepts_compact_inputs_and_rejects_large_panes() {
        assert_eq!(
            ax_element_box_anchor(Point { x: 100.0, y: 820.0 }, 500.0, 24.0),
            Some(ScreenRect {
                x: 112.0,
                y: 820.0,
                width: 1.0,
                height: 24.0,
            })
        );
        assert_eq!(
            ax_element_box_anchor(Point { x: 100.0, y: 700.0 }, 500.0, 120.0),
            Some(ScreenRect {
                x: 112.0,
                y: 700.0,
                width: 1.0,
                height: 32.0,
            })
        );
        assert_eq!(
            ax_element_box_anchor(Point { x: 100.0, y: 700.0 }, 500.0, 300.0),
            Some(ScreenRect {
                x: 112.0,
                y: 700.0,
                width: 1.0,
                height: 32.0,
            })
        );
        assert_eq!(
            ax_element_box_anchor(Point { x: 100.0, y: 100.0 }, 800.0, 301.0),
            None
        );
        assert_eq!(
            ax_element_box_anchor(Point { x: 100.0, y: 100.0 }, 0.0, 40.0),
            None
        );
        assert_eq!(
            ax_element_box_anchor(Point { x: 100.0, y: 100.0 }, 200.0, 0.0),
            None
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn c_abi_caret_helpers_match_rust_logic() {
        let valid = ScreenRect {
            x: 10.0,
            y: 20.0,
            width: 8.0,
            height: 18.0,
        };
        assert!(yk_ax_caret_valid(valid));

        let mut out = ScreenRect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        };
        // SAFETY: `out` joriy stekda yaroqli.
        assert!(unsafe { yk_ax_caret_from_glyph(valid, &mut out) });
        assert_eq!(
            out,
            ScreenRect {
                x: 18.0,
                y: 20.0,
                width: 1.0,
                height: 18.0,
            }
        );

        // SAFETY: `out` joriy stekda yaroqli.
        assert!(unsafe { yk_ax_element_box_anchor(100.0, 500.0, 400.0, 60.0, &mut out) });
        assert_eq!(
            out,
            ScreenRect {
                x: 112.0,
                y: 500.0,
                width: 1.0,
                height: 32.0,
            }
        );
    }

    #[test]
    fn strip_dimensions_fits_columns_and_clamps_to_screen() {
        assert_eq!(strip_dimensions(5, 1440.0), (910.0, 48.0, 5));
        assert_eq!(strip_dimensions(3, 1440.0), (550.0, 48.0, 3));
        // Tor ekranda ustunlar soni 160pt minimal kenglik bo‘yicha qisqaradi.
        assert_eq!(strip_dimensions(5, 540.0), (516.0, 48.0, 3));
        assert_eq!(strip_dimensions(0, 1440.0), (0.0, 48.0, 0));
    }
}
