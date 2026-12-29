//! Fokusni olmaydigan taklif oynasi. Matn faqat joriy so'z uchun saqlanadi.
use crate::caret::Placement;
use crate::completion::{Dictionary, Selection, SuggestionAction, SuggestionKey, PAGE_SIZE};
use crate::inject;
use std::{
    cell::{Cell, RefCell},
    path::Path,
};
use windows::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{HiDpi::*, WindowsAndMessaging::*},
    },
};
use yangi_klaviyatura_core::Output;
const ROW: i32 = 38;
fn px(n: i32) -> i32 {
    (n * DPI.get() + 48) / 96
}
const WIDTH: i32 = 282;
#[derive(Default)]
struct List {
    prefix: String,
    words: Vec<String>,
    selection: Selection,
    anchor: Option<(HWND, Placement)>,
    strip: bool,
    columns: usize,
    pending: Option<std::time::Instant>,
    before_edit: Option<(HWND, i32, i32)>,
}
impl List {
    fn capacity(&self) -> usize {
        if self.strip {
            self.columns
        } else {
            PAGE_SIZE
        }
    }

    fn visible(&self) -> std::ops::Range<usize> {
        self.selection.visible(self.words.len(), self.capacity())
    }

    fn key(&mut self, key: SuggestionKey) -> SuggestionAction {
        let action = self.selection.key(key, &self.words, &self.prefix);
        if let SuggestionAction::Navigate(selection) = action {
            self.selection = selection;
        }
        action
    }
}
thread_local! {
 static DPI:Cell<i32>=const{Cell::new(96)};
 static LIST:RefCell<List>=RefCell::new(List::default());
 static DICT:std::cell::OnceCell<Dictionary>=const{std::cell::OnceCell::new()};
 static WIN:Cell<HWND>=Cell::new(HWND::default());
 static ENABLED:Cell<bool>=const{Cell::new(false)};
 static OLD:Cell<bool>=const{Cell::new(false)};
 static TARGET:Cell<HWND>=Cell::new(HWND::default());
 static RAW:RefCell<String>=const{RefCell::new(String::new())};
}
#[cfg(feature = "desktop")]
pub fn restore(suggest: bool, old: bool) {
    ENABLED.set(suggest && available());
    OLD.set(old);
}
pub fn enabled() -> bool {
    ENABLED.get()
}
pub fn old() -> bool {
    OLD.get()
}
pub fn toggle(mode: bool) {
    cancel();
    if mode {
        OLD.set(!old())
    } else {
        ENABLED.set(!enabled() && available())
    }
}
pub fn available() -> bool {
    !WIN.get().0.is_null()
}
pub fn init(path: &Path) {
    let Ok(dict) = Dictionary::load(path) else {
        return;
    };
    // SAFETY: tray va taklif oynalari yaratilishidan oldin oqim masshtabini tanlaymiz.
    unsafe {
        let _ = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    crate::caret::start();
    DICT.with(|d| {
        let _ = d.set(dict);
    });
    // SAFETY: sinf nomi statik, oyna hook oqimida yaratiladi.
    unsafe {
        let Ok(module) = GetModuleHandleW(None) else {
            return;
        };
        let name = w!("YangiKlaviyaturaSuggestions");
        let class = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: module.into(),
            lpszClassName: name,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        let _ = RegisterClassW(&class);
        if let Ok(h) = CreateWindowExW(
            WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            name,
            w!("Söz takliflari"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(module.into()),
            None,
        ) {
            WIN.set(h);
            ENABLED.set(true);
        }
    }
}
fn target() -> Option<(HWND, Placement)> {
    // Oddiy EDIT maydonida UIA javobi kelganda ham bir xil kursorni kuzatamiz.
    native_caret(true)
        .map(|(h, x, y)| (h, Placement::Point(x, y)))
        .or_else(crate::caret::placement)
        .or_else(|| native_caret(false).map(|(h, x, y)| (h, Placement::Point(x, y))))
}
pub fn caret() -> Option<(HWND, i32, i32)> {
    let (h, Placement::Point(x, y)) = target()? else {
        return None;
    };
    Some((h, x, y))
}
fn native_caret(standard_only: bool) -> Option<(HWND, i32, i32)> {
    // Hook va oyna taymeri turli DPI kontekstida ishlashi mumkin.
    // SAFETY: avvalgi DPI kontekstini shu oqimda qayta tiklaymiz.
    unsafe {
        let previous = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let result = native_caret_pixels(standard_only);
        if !previous.0.is_null() {
            let _ = SetThreadDpiAwarenessContext(previous);
        }
        result
    }
}
fn native_caret_pixels(standard_only: bool) -> Option<(HWND, i32, i32)> {
    // SAFETY: Windows faqat fokus va kursor geometriyasini qaytaradi.
    unsafe {
        let mut g = GUITHREADINFO {
            cbSize: size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        GetGUIThreadInfo(0, &mut g).ok()?;
        if g.hwndCaret.0.is_null()
            || g.hwndFocus != g.hwndCaret
            || g.rcCaret.bottom <= g.rcCaret.top
        {
            return None;
        }
        let mut name = [0u16; 128];
        let len = GetClassNameW(g.hwndFocus, &mut name);
        let class = String::from_utf16_lossy(&name[..len as usize]).to_lowercase();
        if standard_only && class != "edit" {
            return None;
        }
        if !class.contains("edit") || GetWindowLongW(g.hwndFocus, GWL_STYLE) & (0x20 | 0x800) != 0 {
            return None;
        }
        let mut pt = POINT {
            x: g.rcCaret.left,
            y: g.rcCaret.bottom,
        };
        ClientToScreen(g.hwndCaret, &mut pt).ok().ok()?;
        Some((g.hwndFocus, pt.x, pt.y))
    }
}
fn hide() {
    crate::caret::idle();
    if available() {
        // SAFETY: faqat o'zimizning fokus olmaydigan oynani berkitamiz.
        unsafe {
            let _ = KillTimer(Some(WIN.get()), 1);
            let _ = ShowWindow(WIN.get(), SW_HIDE);
        }
    }
    LIST.with(|l| *l.borrow_mut() = List::default());
}
pub fn contains_point(p: windows::Win32::Foundation::POINT) -> bool {
    let h = WIN.get();
    let mut r = windows::Win32::Foundation::RECT::default();
    // SAFETY: oynamiz chegaralarini mahalliy RECT ga öqiymiz.
    unsafe {
        !h.0.is_null()
            && IsWindowVisible(h).as_bool()
            && GetWindowRect(h, &mut r).is_ok()
            && (r.left..r.right).contains(&p.x)
            && (r.top..r.bottom).contains(&p.y)
    }
}
pub fn cancel() {
    hide();
    RAW.with(|r| r.borrow_mut().clear());
}
fn reset() {
    super::hook::reset_input();
    cancel();
}
pub fn before(vk: u32, modified: bool) -> bool {
    // Fokus o'zgarmaganda vaqtincha yo'qolgan kursor so'zni buzmasin.
    // SAFETY: faqat faol oynaning identifikatori olinadi.
    let focus = unsafe { GetForegroundWindow() };
    if crate::caret::take_focus_change() | (TARGET.replace(focus) != focus) {
        reset();
    }
    if modified {
        reset();
        return false;
    }
    if matches!(vk, 16 | 160 | 161) {
        return false;
    }
    if !matches!(vk, 9 | 13 | 27 | 33..=40 | 46) && enabled() {
        let pos = native_caret(true);
        LIST.with_borrow_mut(|l| l.before_edit = pos);
    }
    if matches!(vk, 9 | 38 | 40 | 13)
        && LIST.with_borrow(|l| l.anchor.is_none() && l.pending.is_some())
        && crate::caret::permitted()
    {
        refresh(false);
    }
    let Some(anchor) = LIST.with(|l| l.borrow().anchor) else {
        if matches!(vk, 9 | 13) {
            // Enter/Tab so'z chegarasi sifatida `action::decide` ga yetishi kerak:
            // yadro so'z buferini tozalamasdan faqat taklif oynasini yopamiz.
            cancel();
        } else if matches!(vk, 27 | 33..=40 | 46) {
            reset();
        }
        return false;
    };
    if matches!(vk, 33..=37 | 39 | 46) {
        reset();
        return false;
    }
    let key = match vk {
        38 => SuggestionKey::Up,
        40 => SuggestionKey::Down,
        9 => SuggestionKey::Tab,
        13 => SuggestionKey::Enter,
        27 => SuggestionKey::Escape,
        _ => return false,
    };
    if Some(anchor) != target() {
        if matches!(vk, 9 | 13) {
            cancel();
        } else {
            reset();
        }
        return false;
    }
    match LIST.with_borrow_mut(|l| l.key(key)) {
        SuggestionAction::Navigate(_) => {
            redraw();
            true
        }
        SuggestionAction::PassThrough => {
            // Enter so'z chegarasi sifatida yadroga yetishi uchun buferni saqlaymiz.
            cancel();
            false
        }
        SuggestionAction::Accept(output) => accept(output),
        SuggestionAction::Dismiss => {
            reset();
            true
        }
    }
}
fn accept_visible(index: usize) {
    let output = LIST.with_borrow(|l| {
        l.selection
            .accept_visible(&l.words, l.capacity(), index, &l.prefix)
    });
    if let Some(output) = output {
        accept(output);
    }
}
fn accept(output: Output) -> bool {
    if !crate::caret::permitted() {
        reset();
        return false;
    }
    if crate::caret::take_focus_change() {
        reset();
        return false;
    }
    let Some(anchor) = LIST.with_borrow(|l| l.anchor) else {
        return false;
    };
    if Some(anchor) != target() {
        reset();
        return false;
    }
    reset();
    let result = inject::send(&[output]);
    if crate::indicator::set_failed(result != inject::Delivery::Complete) {
        #[cfg(feature = "desktop")]
        crate::hook::refresh_icon();
    }
    result != inject::Delivery::Rejected
}
pub fn typed(vk: u32, ch: Option<char>, prefix: &str) {
    if !available() {
        return;
    }
    if matches!(vk, 16 | 160 | 161) {
        return;
    }
    if !enabled() || TARGET.get().0.is_null() {
        cancel();
        return;
    }
    let prefix = if old() {
        RAW.with(|r| {
            let mut s = r.borrow_mut();
            if vk == 8 {
                s.pop();
            } else if let Some(c) = ch.filter(|c| c.is_alphabetic() || "'’‘ʻʼ".contains(*c)) {
                if s.len() < 80 {
                    s.push(c)
                } else {
                    s.clear()
                }
            } else {
                s.clear()
            }
            s.clone()
        })
    } else {
        prefix.to_owned()
    };
    if prefix.is_empty()
        || !(vk == 8 || ch.is_some_and(|c| c.is_alphabetic() || "'’‘ʻʼ".contains(c)))
    {
        hide();
        return;
    }
    LIST.with(|l| {
        let mut l = l.borrow_mut();
        l.prefix = prefix;
        l.anchor = None;
        l.pending = Some(std::time::Instant::now());
        l.selection = Selection::default();
    });
    crate::caret::typed();
    // SAFETY: taymer dasturga harfni qabul qilish uchun vaqt beradi.
    unsafe {
        SetTimer(Some(WIN.get()), 1, 12, None);
    }
}
fn redraw() {
    // SAFETY: oyna shu oqimga tegishli.
    unsafe {
        let _ = InvalidateRect(Some(WIN.get()), None, false);
    }
}
/// Taklif oynasi monitor ichida, kursorning yuqorisida yoki pastida qoladi.
fn popup_y(y: i32, height: i32, top: i32, bottom: i32, uia: bool, line: i32) -> i32 {
    let above = y - height - if uia { 6 } else { line };
    let below = y + if uia { line } else { 5 };
    let best = if (uia && above >= top) || below + height > bottom {
        above
    } else {
        below
    };
    best.clamp(top, (bottom - height).max(top))
}
#[test]
fn scaled_edges() {
    for dpi in [96, 120, 144, 168, 192] {
        let height = 200 * dpi / 96;
        let line = 24 * dpi / 96;
        for top in [-1080, 0] {
            let bottom = top + 1080;
            for uia in [true, false] {
                assert_eq!(
                    popup_y(top, height, top, bottom, uia, line),
                    top + if uia { line } else { 5 }
                );
                let y = popup_y(bottom - 1, height, top, bottom, uia, line);
                assert!(y >= top && y + height < bottom);
            }
        }
    }
}
fn refresh(from_timer: bool) {
    if !crate::caret::permitted() || crate::caret::take_focus_change() {
        reset();
        return;
    }
    if LIST.with(|l| l.borrow().prefix.is_empty()) {
        return;
    }
    let recent = LIST.with(|l| {
        l.borrow()
            .pending
            .is_some_and(|t| t.elapsed().as_millis() < 180)
    });
    let Some(anchor) = target() else {
        if recent {
            crate::caret::request();
            return;
        }
        hide();
        return;
    };
    // SAFETY: oynani almashtirishni tekshiramiz.
    if unsafe { GetForegroundWindow() } != TARGET.get() {
        reset();
        return;
    }
    // WM_CHAR navbatda turganda taymer eski kursorni ko'rishi mumkin.
    if let Some((field, x, y)) = LIST.with_borrow(|l| l.before_edit) {
        if field != anchor.0 {
            reset();
            return;
        }
        if from_timer && recent && anchor.1 == Placement::Point(x, y) {
            return;
        }
        LIST.with_borrow_mut(|l| l.before_edit = None);
    }
    if let Some(prev) = LIST.with(|l| l.borrow().anchor) {
        if prev == anchor {
            if recent && crate::caret::placement().is_some() {
                crate::caret::request();
            } else {
                // SAFETY: faqat taklif oynasining taymeri o'zgartiriladi.
                unsafe {
                    SetTimer(Some(WIN.get()), 1, 100, None);
                }
            }
            return;
        }
        if !recent || prev.0 != anchor.0 || crate::caret::placement().is_none() {
            hide();
            return;
        }
    }
    let n = LIST.with(|l| {
        let mut l = l.borrow_mut();
        l.words = DICT.with(|d| {
            d.get()
                .map_or_else(Vec::new, |dict| dict.words(&l.prefix, old()))
        });
        l.words.len().min(PAGE_SIZE) as i32
    });
    if n == 0 {
        hide();
        return;
    }
    // SAFETY: monitor chegaralarini tekshirib, fokusni saqlagan holda ko'rsatamiz.
    unsafe {
        DPI.set(GetDpiForWindow(anchor.0).max(96) as i32);
        let strip = anchor.1 == Placement::Strip;
        let pt = match anchor.1 {
            Placement::Point(x, y) => POINT { x, y },
            Placement::Strip => POINT::default(),
        };
        let screen = if strip {
            MonitorFromWindow(anchor.0, MONITOR_DEFAULTTONEAREST)
        } else {
            MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST)
        };
        let mut monitor = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(screen, &mut monitor).as_bool() {
            hide();
            return;
        }
        let r = monitor.rcWork;
        let (width, height, x, y) = if strip {
            let limit = r.right - r.left - px(24);
            let columns = ((limit - px(10)) / px(160)).clamp(1, n);
            LIST.with(|l| l.borrow_mut().columns = columns as usize);
            let width = px(180 * columns + 10).min(limit);
            let height = px(ROW + 10);
            if width < px(125) || height > r.bottom - r.top {
                hide();
                return;
            }
            (
                width,
                height,
                r.left + (r.right - r.left - width) / 2,
                (r.bottom - height - px(20)).max(r.top),
            )
        } else {
            let width = px(WIDTH);
            let height = px(ROW * n + 10);
            let x = pt.x.min(r.right - width).max(r.left);
            let y = popup_y(
                pt.y,
                height,
                r.top,
                r.bottom,
                crate::caret::placement().is_some(),
                px(24),
            );
            (width, height, x, y)
        };
        LIST.with(|l| l.borrow_mut().strip = strip);
        let mut prev = RECT::default();
        let same = IsWindowVisible(WIN.get()).as_bool()
            && GetWindowRect(WIN.get(), &mut prev).is_ok()
            && prev.left == x
            && prev.top == y.max(r.top)
            && prev.right - prev.left == width
            && prev.bottom - prev.top == height;
        if !same
            && SetWindowPos(
                WIN.get(),
                Some(HWND_TOPMOST),
                x,
                y.max(r.top),
                width,
                height,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            )
            .is_err()
        {
            hide();
            return;
        }
        if prev.right - prev.left != width || prev.bottom - prev.top != height {
            let region = CreateRoundRectRgn(0, 0, width + 1, height + 1, px(24), px(24));
            if !region.0.is_null() && SetWindowRgn(WIN.get(), Some(region), true) == 0 {
                let _ = DeleteObject(region.into());
            }
        }
        LIST.with(|l| l.borrow_mut().anchor = Some(anchor));
        redraw();
        SetTimer(
            Some(WIN.get()),
            1,
            if recent && crate::caret::placement().is_some() {
                crate::caret::request();
                40
            } else {
                100
            },
            None,
        );
    }
}
fn strip_index(x: i32, width: i32, pad: i32, n: usize) -> Option<usize> {
    if x < pad || x >= width - pad || n == 0 {
        return None;
    }
    Some((x - pad) as usize * n / (width - 2 * pad) as usize)
}
#[test]
fn navigation_clears_old_prefix_without_popup() {
    for vk in [9, 13, 27, 33, 34, 35, 36, 37, 38, 39, 40, 46] {
        RAW.with_borrow_mut(|s| s.push_str("ozb"));
        assert!(!before(vk, false));
        assert!(RAW.with_borrow(String::is_empty));
    }
}

#[test]
fn scrolling_rows() {
    let mut list = List {
        words: vec![String::new(); 12],
        ..Default::default()
    };
    assert_eq!(list.visible(), 0..5);
    for _ in 0..5 {
        list.key(SuggestionKey::Down);
    }
    assert_eq!(list.visible(), 1..6);
    for _ in 0..6 {
        list.key(SuggestionKey::Down);
    }
    assert_eq!(list.visible(), 7..12);
    assert_eq!(list.visible().nth(5), None);
}
#[test]
fn strip_clicks() {
    let mut list = List {
        strip: true,
        columns: 3,
        words: vec!["a".into(); 5],
        ..Default::default()
    };
    assert_eq!(list.visible(), 0..3);
    list.key(SuggestionKey::Up);
    assert_eq!(list.visible(), 2..5);
    for n in 1..=5 {
        for i in 0..n {
            assert_eq!(
                strip_index(5 + 81 + 162 * i as i32, 10 + 162 * n as i32, 5, n),
                Some(i)
            );
        }
    }
    assert_eq!(strip_index(4, 820, 5, 5), None);
    assert_eq!(strip_index(815, 820, 5, 5), None);
}
unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_TIMER => {
            refresh(true);
            return LRESULT(0);
        }
        WM_LBUTTONUP => {
            let y = ((lp.0 >> 16) as i16 as i32) * 96 / DPI.get() - 5;
            if (0..ROW).contains(&y) && LIST.with(|l| l.borrow().strip) {
                let mut rect = RECT::default();
                if GetClientRect(h, &mut rect).is_ok() {
                    let x = lp.0 as i16 as i32;
                    let visible = LIST.with(|l| l.borrow().visible());
                    if let Some(index) = strip_index(x, rect.right, px(5), visible.len()) {
                        accept_visible(index);
                    }
                }
            } else if y >= 0 && !LIST.with(|l| l.borrow().strip) {
                accept_visible((y / ROW) as usize);
            }
            return LRESULT(0);
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let screen = BeginPaint(h, &mut ps);
            let mut bounds = RECT::default();
            let _ = GetClientRect(h, &mut bounds);
            let (width, height) = (bounds.right, bounds.bottom);
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: width,
                    biHeight: -height,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            LIST.with(|l| {
                let list = l.borrow();
                let (page, selected) = list.selection.page(&list.words, list.capacity());
                crate::panel::frame(
                    (width, height, DPI.get()),
                    page,
                    selected.unwrap_or(0),
                    selected.is_some(),
                    list.strip,
                    |pixels| {
                        // SAFETY: har piksel 32 bit, qator uzunligi biWidth bilan bir xil.
                        SetDIBitsToDevice(
                            screen,
                            0,
                            0,
                            width as u32,
                            height as u32,
                            0,
                            0,
                            0,
                            height as u32,
                            pixels.as_ptr().cast(),
                            &info,
                            DIB_RGB_COLORS,
                        );
                    },
                );
            });
            let _ = EndPaint(h, &ps);
            return LRESULT(0);
        }
        _ => {}
    }
    DefWindowProcW(h, msg, wp, lp)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Windows desktop va release luğati kerak"]
    fn native_edit() {
        use windows::Win32::UI::Input::KeyboardAndMouse::{GetFocus, SetFocus};
        init(
            &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../target/release/data/lexicon.bin"),
        );
        assert!(available());
        ENABLED.set(true);
        OLD.set(false);
        // SAFETY: faqat sinov uchun yaratilgan EDIT oynasi ishlatiladi.
        unsafe {
            let edit = CreateWindowExW(
                Default::default(),
                w!("EDIT"),
                w!(""),
                WS_VISIBLE | WS_POPUP | WS_BORDER,
                140,
                140,
                350,
                42,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            let _ = SetForegroundWindow(edit);
            let _ = SetFocus(Some(edit));
            assert_eq!(GetFocus(), edit);
            let style = GetWindowLongW(edit, GWL_STYLE);
            SetWindowLongW(edit, GWL_STYLE, style | 0x20);
            assert!(!crate::caret::permitted());
            SetWindowLongW(edit, GWL_STYLE, style);
            assert!(crate::caret::permitted());
            assert!(!before(0x41, false));
            SendMessageW(edit, WM_CHAR, Some(WPARAM(97)), Some(LPARAM(1)));
            typed(65, Some('a'), "a");
            assert!(before(40, false));
            assert!(before(38, false));
            assert_eq!(GetFocus(), edit);
            assert!(IsWindowVisible(WIN.get()).as_bool());
            assert_eq!(LIST.with_borrow(|l| l.visible().len()), 5);
            assert!(LIST.with_borrow(|l| l.words.len()) > 5);
            for _ in 0..5 {
                assert!(before(40, false));
            }
            assert_eq!(LIST.with_borrow(List::visible), 1..6);
            for _ in 0..5 {
                assert!(before(38, false));
            }
            assert!(before(40, false));
            assert_eq!(LIST.with(|l| l.borrow().selection.index()), 1);
            assert!(before(38, false));
            assert!(before(27, false));
            assert!(!before(9, false));
            assert!(!before(13, false));
            assert!(!IsWindowVisible(WIN.get()).as_bool());
            for key in [9, 13, 0] {
                SetWindowTextW(edit, w!("")).unwrap();
                assert!(!before(65, false));
                SendMessageW(edit, WM_CHAR, Some(WPARAM(97)), Some(LPARAM(1)));
                typed(65, Some('a'), "a");
                refresh(false);
                let expected = LIST.with(|l| format!("{} ", l.borrow().words[0]));
                assert_eq!(GetFocus(), edit);
                if key == 0 {
                    SendMessageW(WIN.get(), WM_LBUTTONUP, None, Some(LPARAM(20 << 16)));
                } else {
                    if key == 13 {
                        assert!(before(40, false));
                        assert!(before(38, false));
                    }
                    assert!(before(key, false));
                }
                let mut buffer = [0u16; 128];
                let mut actual = String::new();
                for _ in 0..150 {
                    let mut msg = MSG::default();
                    while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                        let _ = TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                    let n = GetWindowTextW(edit, &mut buffer) as usize;
                    actual = String::from_utf16_lossy(&buffer[..n]);
                    if actual == expected {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                assert_eq!(actual, expected, "key {key}");
            }
            SetWindowTextW(edit, w!("")).unwrap();
            let mut last = None;
            let mut prefix = String::new();
            for c in "ozbek".chars() {
                before(c as u32, false);
                SendMessageW(edit, WM_CHAR, Some(WPARAM(c as usize)), Some(LPARAM(1)));
                prefix.push(c);
                typed(c as u32, Some(c), &prefix);
                refresh(false);
                let _ = UpdateWindow(WIN.get());
                let mut rect = RECT::default();
                GetWindowRect(WIN.get(), &mut rect).unwrap();
                assert_eq!(rect.right - rect.left, px(WIDTH));
                assert_eq!(rect.left, caret().unwrap().1);
                if let Some(x) = last {
                    assert!(rect.left > x);
                }
                last = Some(rect.left);
            }
            assert!(before(9, false));
            let mut text = [0u16; 64];
            for _ in 0..100 {
                let mut msg = MSG::default();
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                let n = GetWindowTextW(edit, &mut text) as usize;
                if String::from_utf16_lossy(&text[..n]) == "özbek " {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            let n = GetWindowTextW(edit, &mut text) as usize;
            assert_eq!(String::from_utf16_lossy(&text[..n]), "özbek ");
            DestroyWindow(edit).unwrap();
            DestroyWindow(WIN.get()).unwrap();
        }
    }
}

#[test]
#[ignore = "T3 Code yozuv maydoni fokusda bo'lishi kerak"]
fn actual_composer_popup() {
    init(
        &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/release/data/lexicon.bin"),
    );
    ENABLED.set(true);
    OLD.set(false);
    crate::caret::typed();
    for _ in 0..30 {
        if crate::caret::placement().is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let anchor = crate::caret::current().expect("T3 focus");
    DICT.with(|d| {
        let d = d.get().unwrap();
        for p in ["ozb", "o’zb", "özb"] {
            assert_eq!(d.words(p, false)[0], "özbekiston");
        }
        assert_eq!(d.words("ozbek", false)[0], "özbek");
        assert_eq!(d.words("ozbekiston", false)[0], "özbekiston");
    });
    let mut engine = yangi_klaviyatura_engine::Engine::new();
    for c in "o'zbekiston".chars() {
        before(c as u32, false);
        engine.push(c);
        typed(c as u32, Some(c), engine.completion_prefix());
        for _ in 0..18 {
            if crate::caret::placement().is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        refresh(false);
        if engine.completion_prefix() == "özb" {
            LIST.with(|l| assert_eq!(l.borrow().words.first().unwrap(), "özbekiston"));
            // SAFETY: faqat sinov oynasining ko'rinishi tekshiriladi.
            assert!(unsafe { IsWindowVisible(WIN.get()).as_bool() });
            assert_eq!(caret(), Some(anchor));
            let mut bounds = RECT::default();
            // SAFETY: faqat sinov oynasining ekrandagi joyi olinadi.
            unsafe {
                GetWindowRect(WIN.get(), &mut bounds).unwrap();
            }
            assert!(bounds.left <= anchor.1 && bounds.right >= anchor.1);
            assert!(bounds.bottom == anchor.2 - 6 || bounds.top == anchor.2 + px(24));
        }
    }
    assert_eq!(engine.completion_prefix(), "özbekiston");
    assert!(!before(13, false));
    cancel();
    // SAFETY: faqat sinov oynasi yopiladi.
    unsafe {
        DestroyWindow(WIN.get()).unwrap();
    }
}

#[test]
#[ignore = "Fokusdagi sinov muharririda haqiqiy taymer bilan tekshiriladi"]
fn timed_suggestions() {
    init(
        &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/release/data/lexicon.bin"),
    );
    ENABLED.set(true);
    OLD.set(false);
    let _events = crate::caret::listen();
    let mut prefix = String::new();
    for c in "ozbek".chars() {
        let vk = c.to_ascii_uppercase() as u32;
        before(vk, false);
        prefix.push(c);
        typed(vk, Some(c), &prefix);
        let start = std::time::Instant::now();
        let wait = if c == 'k' { 650 } else { 85 };
        // SAFETY: faqat sinov oqimidagi xabarlar va o'z oynamizni tekshiramiz.
        unsafe {
            let mut msg = MSG::default();
            while start.elapsed().as_millis() < wait {
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            println!(
                "{} visible={} anchor={} pending={}",
                prefix.len(),
                IsWindowVisible(WIN.get()).as_bool(),
                LIST.with(|l| l.borrow().anchor.is_some()),
                LIST.with(|l| l.borrow().pending.is_some())
            );
        }
    }
    LIST.with(|l| assert_eq!(l.borrow().words.first().map(String::as_str), Some("özbek")));
    if std::env::var_os("YK_TEST_NO_RECT").is_some() {
        assert!(LIST.with(|l| l.borrow().strip));
        assert!(before(40, false));
        assert_eq!(LIST.with(|l| l.borrow().selection.index()), 1);
        // SAFETY: faqat sinov oynasi va tegishli monitor chegaralari olinadi.
        unsafe {
            let mut bounds = RECT::default();
            GetWindowRect(WIN.get(), &mut bounds).unwrap();
            let mut monitor = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            assert!(GetMonitorInfoW(
                MonitorFromWindow(TARGET.get(), MONITOR_DEFAULTTONEAREST),
                &mut monitor
            )
            .as_bool());
            let r = monitor.rcWork;
            assert!((bounds.left + bounds.right - r.left - r.right).abs() <= 1);
            assert_eq!(bounds.bottom, r.bottom - px(20));
            assert!(IsWindowVisible(WIN.get()).as_bool());
        }
    }
    cancel();
}

#[cfg(all(test, feature = "desktop"))]
pub fn selection_for_test() -> Option<(usize, String)> {
    LIST.with_borrow(|list| {
        Some((
            list.selection.index(),
            list.words.get(list.selection.index())?.clone(),
        ))
    })
}
