//! Matn kursorini UI Automation orqali alohida oqimda topamiz.
//! Matn olinmaydi. Faqat fokus va kursor koordinatalari tekshiriladi.
use std::{
    sync::Mutex,
    time::{Duration, Instant},
};
use windows::core::Interface;
use windows::Win32::System::Ole::*;
use windows::Win32::{
    Foundation::HWND,
    System::{Com::*, Variant::VARIANT},
    UI::{Accessibility::*, HiDpi::*, WindowsAndMessaging::*},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    Point(i32, i32),
    Strip,
}
static EDIT: Mutex<Option<(usize, Placement, Instant)>> = Mutex::new(None);
#[cfg(test)]
pub fn current() -> Option<(HWND, i32, i32)> {
    let (h, Placement::Point(x, y)) = placement()? else {
        return None;
    };
    Some((h, x, y))
}
pub fn placement() -> Option<(HWND, Placement)> {
    let (id, place, when) = (*EDIT.lock().ok()?)?;
    // SAFETY: faqat oldingi oynaning identifikatorini tekshiramiz.
    let h = unsafe { GetForegroundWindow() };
    (id == h.0 as usize && when.elapsed() < Duration::from_millis(200)).then_some((h, place))
}
#[cfg(test)]
unsafe fn is_t3(h: HWND) -> bool {
    use windows::Win32::System::Threading::*;
    let mut pid = 0;
    GetWindowThreadProcessId(h, Some(&mut pid));
    let Ok(proc) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
        return false;
    };
    let mut buf = [0u16; 1024];
    let mut len = buf.len() as u32;
    let ok = QueryFullProcessImageNameW(
        proc,
        PROCESS_NAME_FORMAT(0),
        windows::core::PWSTR(buf.as_mut_ptr()),
        &mut len,
    )
    .is_ok();
    let _ = windows::Win32::Foundation::CloseHandle(proc);
    ok && matches!(
        String::from_utf16_lossy(&buf[..len as usize])
            .rsplit('\\')
            .next(),
        Some("T3 Code (Nightly).exe" | "T3 Code.exe")
    )
}
// UIA so'rovi hookni kutdirmaydi. Fokus almashsa eski ruxsat bekor bo'ladi.
static SAFE: Mutex<Option<(usize, usize, Instant)>> = Mutex::new(None);
static CHECK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn check_focus() {
    if let Ok(mut safe) = SAFE.lock() {
        *safe = None;
    }
    CHECK.store(true, Relaxed);
    sample_once();
}
fn writable_style(style: i32) -> bool {
    style != 0 && style & (ES_PASSWORD | ES_READONLY) == 0
}

#[test]
fn protected_edit_styles() {
    assert!(writable_style(WS_CHILD.0 as i32));
    assert!(!writable_style(0));
    assert!(!writable_style(ES_PASSWORD | ES_AUTOHSCROLL));
    assert!(!writable_style(ES_READONLY));
}

pub fn permitted() -> bool {
    // SAFETY: faqat fokus va standart EDIT uslubini öqiymiz.
    unsafe {
        let mut g = GUITHREADINFO {
            cbSize: size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        if GetGUIThreadInfo(0, &mut g).is_err()
            || g.hwndFocus.0.is_null()
            || g.hwndActive != GetForegroundWindow()
        {
            return false;
        }
        // Fokus hodisasi kechiksa ham boshqa maydonga avvalgi so‘z o'tmasin.
        thread_local! {
            static LAST_FOCUS: std::cell::Cell<HWND> = std::cell::Cell::default();
        }
        if LAST_FOCUS.replace(g.hwndFocus) != g.hwndFocus {
            FOCUS_CHANGED.set(true);
        }
        let mut class = [0u16; 96];
        let n = GetClassNameW(g.hwndFocus, &mut class);
        let name = String::from_utf16_lossy(&class[..n as usize]).to_ascii_lowercase();
        if name == "edit" || name.starts_with("richedit") {
            return writable_style(GetWindowLongW(g.hwndFocus, GWL_STYLE));
        }
        let cached = SAFE
            .lock()
            .ok()
            .and_then(|v| *v)
            .filter(|(h, f, _)| *h == g.hwndActive.0 as usize && *f == g.hwndFocus.0 as usize);
        if cached.is_none_or(|(_, _, t)| t.elapsed() > Duration::from_millis(500)) {
            CHECK.store(true, Relaxed);
            sample_once();
        }
        cached.is_some_and(|(_, _, t)| t.elapsed() < Duration::from_secs(2))
    }
}
static WORKER: std::sync::OnceLock<std::thread::Thread> = std::sync::OnceLock::new();
static REVISION: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static SESSION: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static ONCE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Indikator uchun bir marta tekshiramiz, taklif seansini boshlamaymiz.
pub fn sample_once() {
    ONCE.store(true, Relaxed);
    request();
}
static WATCHING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
use std::sync::atomic::Ordering::Relaxed;
thread_local! {
    static FOCUS_CHANGED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn pointer_changed() {
    FOCUS_CHANGED.set(true);
    idle();
    check_focus();
}
pub fn take_focus_change() -> bool {
    FOCUS_CHANGED.replace(false)
}
pub fn idle() {
    WATCHING.store(false, Relaxed);
    SESSION.fetch_add(1, Relaxed);
    invalidate();
}
fn invalidate() {
    if let Ok(mut entry) = EDIT.lock() {
        REVISION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        *entry = None;
    }
}
pub fn typed() {
    WATCHING.store(true, Relaxed);
    invalidate();
    request();
}
pub fn request() {
    if let Some(t) = WORKER.get() {
        t.unpark();
    }
}
/// Xabar sikli tugashi bilan kuzatuvchilar ham shu oqimda yechiladi.
pub struct Events(Vec<HWINEVENTHOOK>);
impl Drop for Events {
    fn drop(&mut self) {
        for handle in self.0.drain(..) {
            // SAFETY: bu oqimda o'rnatilgan haqiqiy kuzatuvchi.
            unsafe {
                let _ = UnhookWinEvent(handle);
            }
        }
    }
}
pub fn listen() -> Events {
    let mut hooks = Events(Vec::new());
    for event in [
        EVENT_SYSTEM_FOREGROUND,
        EVENT_OBJECT_FOCUS,
        EVENT_OBJECT_LOCATIONCHANGE,
        EVENT_OBJECT_TEXTSELECTIONCHANGED,
    ] {
        // SAFETY: callback statik, boshqa jarayonga kod yuklanmaydi.
        let handle = unsafe {
            SetWinEventHook(
                event,
                event,
                None,
                Some(on_event),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            )
        };
        if !handle.is_invalid() {
            hooks.0.push(handle);
        }
    }
    hooks
}
fn relevant(event: u32, object: i32) -> bool {
    matches!(
        event,
        EVENT_SYSTEM_FOREGROUND | EVENT_OBJECT_FOCUS | EVENT_OBJECT_TEXTSELECTIONCHANGED
    ) || (event == EVENT_OBJECT_LOCATIONCHANGE && object == OBJID_CARET.0)
}
unsafe extern "system" fn on_event(
    _: HWINEVENTHOOK,
    event: u32,
    h: HWND,
    object: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    if !relevant(event, object) {
        return;
    }
    let fg = GetForegroundWindow();
    if event != EVENT_SYSTEM_FOREGROUND
        && (h.0.is_null() || (h != fg && GetAncestor(h, GA_ROOT) != fg))
    {
        return;
    }
    if matches!(event, EVENT_SYSTEM_FOREGROUND | EVENT_OBJECT_FOCUS) {
        // Qayta kirish xavfi sababli oynani callback ichida o'zgartirmaymiz.
        #[cfg(feature = "desktop")]
        if event == EVENT_SYSTEM_FOREGROUND {
            crate::hook::changed_window();
        }
        FOCUS_CHANGED.set(true);
        check_focus();
        idle();
    } else if WATCHING.load(Relaxed) {
        request();
    }
}
#[test]
fn event_filter() {
    assert!(relevant(EVENT_OBJECT_LOCATIONCHANGE, OBJID_CARET.0));
    assert!(!relevant(EVENT_OBJECT_LOCATIONCHANGE, OBJID_WINDOW.0));
    assert!(relevant(EVENT_OBJECT_TEXTSELECTIONCHANGED, OBJID_CLIENT.0));
    assert!(relevant(EVENT_OBJECT_FOCUS, OBJID_CLIENT.0));
    assert!(!relevant(EVENT_OBJECT_NAMECHANGE, OBJID_CLIENT.0));
}
/// UIA qaytargan ekran koordinatalari. Massivni har safar bo'shatamiz.
unsafe fn rect(range: &IUIAutomationTextRange) -> Option<[f64; 4]> {
    let a = range.GetBoundingRectangles().ok()?;
    if a.is_null() {
        return None;
    }
    let result = (|| {
        if SafeArrayGetDim(a) != 1 || SafeArrayGetElemsize(a) != 8 {
            return None;
        }
        let start = SafeArrayGetLBound(a, 1).ok()?;
        if SafeArrayGetUBound(a, 1).ok()?.checked_sub(start)? != 3 {
            return None;
        }
        let mut values = [0f64; 4];
        for (i, v) in values.iter_mut().enumerate() {
            SafeArrayGetElement(a, &(start + i as i32), std::ptr::from_mut(v).cast()).ok()?;
        }
        (values[3] > 0.).then_some(values)
    })();
    let _ = SafeArrayDestroy(a);
    result
}
/// Tanlangan matn bo'lsa almashtirmaymiz. Bo'sh tanlov yoki faol kursor kerak.
unsafe fn insertion(e: &IUIAutomationElement) -> Option<IUIAutomationTextRange> {
    let selected =
        if let Ok(text) = e.GetCachedPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId) {
            let list = text.GetSelection().ok()?;
            match list.Length().ok()? {
                0 => None,
                1 => Some(list.GetElement(0).ok()?),
                _ => return None,
            }
        } else {
            None
        };
    let caret = e
        .GetCachedPatternAs::<IUIAutomationTextPattern2>(UIA_TextPattern2Id)
        .ok()
        .and_then(|p| {
            let mut active = Default::default();
            p.GetCaretRange(&mut active)
                .ok()
                .map(|r| (active.as_bool(), r))
        });
    if matches!(caret, Some((false, _))) {
        return None;
    }
    let range = selected.or_else(|| caret.map(|(_, r)| r))?;
    (range
        .CompareEndpoints(
            TextPatternRangeEndpoint_Start,
            &range,
            TextPatternRangeEndpoint_End,
        )
        .ok()?
        == 0)
        .then_some(range)
}
unsafe fn range_position(range: &IUIAutomationTextRange) -> Option<(i32, i32)> {
    let r = range.Clone().ok()?;
    if r.CompareEndpoints(
        TextPatternRangeEndpoint_Start,
        &r,
        TextPatternRangeEndpoint_End,
    )
    .ok()?
        != 0
    {
        return None;
    }
    if let Some([x, y, _, _]) = rect(&r) {
        return Some((x.round() as i32, y.round() as i32));
    }
    if r.MoveEndpointByUnit(TextPatternRangeEndpoint_End, TextUnit_Character, 1)
        .ok()?
        == 1
    {
        if let Some([x, y, _, _]) = rect(&r) {
            return Some((x.round() as i32, y.round() as i32));
        }
    }
    let r = range.Clone().ok()?;
    if r.MoveEndpointByUnit(TextPatternRangeEndpoint_Start, TextUnit_Character, -1)
        .ok()?
        != -1
    {
        return None;
    }
    let [x, y, width, _] = rect(&r)?;
    Some(((x + width).round() as i32, y.round() as i32))
}
unsafe fn accessible_caret(h: HWND) -> Option<(i32, i32)> {
    let mut ptr = std::ptr::null_mut();
    AccessibleObjectFromWindow(h, OBJID_CARET.0 as u32, &IAccessible::IID, &mut ptr).ok()?;
    if ptr.is_null() {
        return None;
    }
    let obj = IAccessible::from_raw(ptr);
    let (mut x, mut y, mut width, mut height) = (0, 0, 0, 0);
    obj.accLocation(
        &mut x,
        &mut y,
        &mut width,
        &mut height,
        &VARIANT::from(0i32),
    )
    .ok()?;
    (height > 0).then_some((x, y))
}
/// Tahrirlashga aniq taqiq boshqa signallardan ustun.
fn editable(value: Option<bool>, range: Option<bool>, text_hint: bool) -> bool {
    match (value, range) {
        (Some(false), _) | (_, Some(false)) => false,
        (Some(true), _) | (_, Some(true)) => true,
        _ => text_hint,
    }
}
unsafe fn range_writable(range: &IUIAutomationTextRange) -> Option<bool> {
    let attr = range.GetAttributeValue(UIA_IsReadOnlyAttributeId).ok()?;
    // Faqat aniq VT_BOOL qiymati ishonchli. Aralash yoki noma'lum holat rad etiladi.
    let data = &*attr.Anonymous.Anonymous;
    if data.vt != windows::Win32::System::Variant::VT_BOOL {
        return None;
    }
    Some(data.Anonymous.boolVal.0 == 0)
}
#[derive(Default)]
struct StripSession {
    // COM obyektlari faqat kuzatuvchi oqimda qoladi.
    last: Option<(IUIAutomationElement, IUIAutomationTextRange, usize)>,
}
unsafe fn locate(
    u: &IUIAutomation,
    h: HWND,
    strip: &mut StripSession,
    revision: usize,
) -> windows::core::Result<Option<Placement>> {
    let mut info = GUITHREADINFO {
        cbSize: size_of::<GUITHREADINFO>() as u32,
        ..Default::default()
    };
    GetGUIThreadInfo(0, &mut info)?;
    if info.hwndActive != h {
        return Ok(None);
    }
    if !info.hwndCaret.0.is_null()
        && info.hwndCaret == info.hwndFocus
        && info.rcCaret.bottom > info.rcCaret.top
    {
        let mut buf = [0u16; 128];
        let n = GetClassNameW(info.hwndFocus, &mut buf);
        if String::from_utf16_lossy(&buf[..n as usize])
            .to_lowercase()
            .contains("edit")
        {
            return Ok(None);
        }
    }
    // Bitta so'rovda fokus, himoya va koordinatalarni birga olamiz.
    let cache = u.CreateCacheRequest()?;
    for property in [
        UIA_ControlTypePropertyId,
        UIA_IsPasswordPropertyId,
        UIA_IsEnabledPropertyId,
        UIA_IsOffscreenPropertyId,
        UIA_HasKeyboardFocusPropertyId,
        UIA_AriaRolePropertyId,
        UIA_BoundingRectanglePropertyId,
        UIA_ValueIsReadOnlyPropertyId,
    ] {
        cache.AddProperty(property)?;
    }
    cache.AddPattern(UIA_ValuePatternId)?;
    cache.AddPattern(UIA_TextPatternId)?;
    cache.AddPattern(UIA_TextPattern2Id)?;
    let direct = u.GetFocusedElementBuildCache(&cache)?;
    if direct.CachedIsPassword()?.as_bool() {
        return Ok(None);
    }
    let e = if direct
        .GetCachedPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId)
        .is_ok()
        || direct
            .GetCachedPatternAs::<IUIAutomationTextPattern2>(UIA_TextPattern2Id)
            .is_ok()
    {
        direct
    } else {
        let root = u.ElementFromHandle(h)?;
        let focused =
            u.CreatePropertyCondition(UIA_HasKeyboardFocusPropertyId, &VARIANT::from(true))?;
        let text =
            u.CreatePropertyCondition(UIA_IsTextPatternAvailablePropertyId, &VARIANT::from(true))?;
        let text2 =
            u.CreatePropertyCondition(UIA_IsTextPattern2AvailablePropertyId, &VARIANT::from(true))?;
        let fields = u.CreateOrCondition(&text, &text2)?;
        let filter = u.CreateAndCondition(&focused, &fields)?;
        root.FindFirstBuildCache(TreeScope_Descendants, &filter, &cache)?
    };
    if !e.CachedHasKeyboardFocus()?.as_bool()
        || e.CachedIsPassword()?.as_bool()
        || e.CachedIsOffscreen()?.as_bool()
        || !e.CachedIsEnabled()?.as_bool()
    {
        return Ok(None);
    }

    let value = e
        .GetCachedPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
        .ok();
    let writable = value
        .as_ref()
        .map(|v| v.CachedIsReadOnly().map(|r| !r.as_bool()))
        .transpose()?;
    let role = e.CachedAriaRole().unwrap_or_default().to_string();
    let Some(range) = insertion(&e) else {
        return Ok(None);
    };
    let range_access = range_writable(&range);
    let text_hint = e.CachedControlType()? == UIA_EditControlTypeId
        || matches!(role.as_str(), "textbox" | "searchbox");
    if !editable(writable, range_access, text_hint) {
        return Ok(None);
    }
    let rect = e.CachedBoundingRectangle()?;
    let inside = |(x, y): &(i32, i32)| {
        *x >= rect.left && *x <= rect.right && *y >= rect.top && *y < rect.bottom
    };
    let g = info;
    let point = range_position(&range);
    let point = point
        .filter(inside)
        .or_else(|| accessible_caret(h).filter(inside))
        .or_else(|| {
            if !g.hwndFocus.0.is_null() && g.hwndFocus != h {
                accessible_caret(g.hwndFocus).filter(inside)
            } else {
                None
            }
        });
    // Sinovda faqat geometriya yetishmasligini taqlid qilamiz.
    #[cfg(test)]
    let point = point.filter(|_| std::env::var_os("YK_TEST_NO_RECT").is_none());
    if strip.last.is_none() {
        if let Some((x, y)) = point {
            return Ok(Some(Placement::Point(x, y)));
        }
    }
    if range_access.or(writable) != Some(true) {
        return Ok(None);
    }
    if let Some((field, prior, version)) = &strip.last {
        if !u.CompareElements(field, &e)?.as_bool()
            || (*version == revision && !prior.Compare(&range)?.as_bool())
        {
            return Ok(None);
        }
    }
    strip.last = Some((e, range, revision));
    Ok(Some(Placement::Strip))
}
pub fn start() {
    static START: std::sync::Once = std::sync::Once::new();
    START.call_once(worker);
}
// UIA va MSAA fizik pikselni turlicha yaxlitlashi mumkin.
fn stabilize(old: Option<(HWND, i32, i32)>, next: (HWND, i32, i32)) -> (HWND, i32, i32) {
    old.filter(|&(h, x, y)| h == next.0 && x.abs_diff(next.1) <= 1 && y.abs_diff(next.2) <= 1)
        .unwrap_or(next)
}
#[test]
fn rounding_does_not_mask_typing() {
    let h = HWND::default();
    let old = Some((h, -1103, 393));
    assert_eq!(stabilize(old, (h, -1102, 392)), (h, -1103, 393));
    assert_eq!(stabilize(old, (h, -1095, 393)), (h, -1095, 393));
}
/// Fokusdagi UIA elementi parol emasligi, yoqilganligi va tahrirlanadigan matn
/// maydoni ekanligini bitta kesh so'rovida tekshiradi.
///
/// Read-only va matn bo'lmagan boshqaruv elementlarida (tugma, menyu, o'qish
/// rejimidagi hujjat) konvertatsiya ishlamasligi kerak.
unsafe fn focus_editable(u: &IUIAutomation) -> windows::core::Result<bool> {
    let cache = u.CreateCacheRequest()?;
    for property in [
        UIA_ControlTypePropertyId,
        UIA_IsPasswordPropertyId,
        UIA_IsEnabledPropertyId,
        UIA_HasKeyboardFocusPropertyId,
        UIA_AriaRolePropertyId,
        UIA_ValueIsReadOnlyPropertyId,
    ] {
        cache.AddProperty(property)?;
    }
    cache.AddPattern(UIA_ValuePatternId)?;
    cache.AddPattern(UIA_TextPatternId)?;
    cache.AddPattern(UIA_TextPattern2Id)?;

    let field = u.GetFocusedElementBuildCache(&cache)?;
    if field.CachedIsPassword()?.as_bool()
        || !field.CachedHasKeyboardFocus()?.as_bool()
        || !field.CachedIsEnabled()?.as_bool()
    {
        return Ok(false);
    }

    let writable = field
        .GetCachedPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
        .ok()
        .map(|v| v.CachedIsReadOnly().map(|r| !r.as_bool()))
        .transpose()?;

    // Tanlangan matn ustidan yozish ham tahrirlash hisoblanadi, shuning uchun
    // bo'sh tanlovni shart qilmasdan faqat joriy diapazonning read-only holatini tekshiramiz.
    let range = field
        .GetCachedPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId)
        .ok()
        .and_then(|text| {
            let list = text.GetSelection().ok()?;
            (list.Length().ok()? > 0)
                .then(|| list.GetElement(0).ok())
                .flatten()
        })
        .or_else(|| {
            field
                .GetCachedPatternAs::<IUIAutomationTextPattern2>(UIA_TextPattern2Id)
                .ok()
                .and_then(|p| {
                    let mut active = Default::default();
                    p.GetCaretRange(&mut active)
                        .ok()
                        .filter(|_| active.as_bool())
                })
        });
    let range_access = match range.as_ref() {
        Some(r) => range_writable(r),
        None => None,
    };

    let role = field.CachedAriaRole().unwrap_or_default().to_string();
    let text_hint = field.CachedControlType()? == UIA_EditControlTypeId
        || matches!(role.as_str(), "textbox" | "searchbox" | "combobox");

    Ok(editable(writable, range_access, text_hint))
}

fn worker() {
    std::thread::spawn(|| {
        // SAFETY: COM interfeyslari shu oqimdan tashqariga chiqarilmaydi.
        unsafe {
            // Kursor va taklif oynasi bir xil fizik ekran koordinatalarida ishlaydi.
            let _ = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
                return;
            }
            let Ok(u) =
                CoCreateInstance::<_, IUIAutomation>(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
            else {
                return;
            };
            let _ = WORKER.set(std::thread::current());
            let mut previous = None;
            let mut strip = StripSession::default();
            let mut session = 0;
            loop {
                let mut renew = false;
                while !ONCE.swap(false, Relaxed) && !WATCHING.load(Relaxed) {
                    previous = None;
                    strip.last = None;
                    if SAFE.lock().is_ok_and(|v| v.is_some()) {
                        std::thread::park_timeout(Duration::from_millis(1200));
                        renew = true;
                        CHECK.store(true, Relaxed);
                        break;
                    }
                    std::thread::park();
                }
                let revision = REVISION.load(std::sync::atomic::Ordering::Relaxed);
                let h = GetForegroundWindow();
                let active = SESSION.load(Relaxed);
                if active != session {
                    strip.last = None;
                    session = active;
                }
                if CHECK.swap(false, Relaxed) {
                    let mut g = GUITHREADINFO {
                        cbSize: size_of::<GUITHREADINFO>() as u32,
                        ..Default::default()
                    };
                    let focus_ok = GetGUIThreadInfo(0, &mut g).is_ok() && g.hwndActive == h;
                    let safe = focus_ok && focus_editable(&u).unwrap_or(false);
                    if let Ok(mut guard) = SAFE.lock() {
                        if !CHECK.load(Relaxed) && GetForegroundWindow() == h {
                            *guard = safe.then_some((
                                h.0 as usize,
                                g.hwndFocus.0 as usize,
                                Instant::now(),
                            ));
                        }
                    }
                }
                if renew {
                    continue;
                }
                let pos = locate(&u, h, &mut strip, revision)
                    .ok()
                    .flatten()
                    .filter(|_| GetForegroundWindow() == h);
                if let Ok(mut e) = EDIT.lock() {
                    if revision != REVISION.load(std::sync::atomic::Ordering::Relaxed) {
                        continue;
                    }
                    previous = match pos {
                        Some(Placement::Point(x, y)) => Some(stabilize(previous, (h, x, y))),
                        _ => None,
                    };
                    let place = previous.map(|(_, x, y)| Placement::Point(x, y)).or(pos);
                    *e = place.map(|p| (h.0 as usize, p, Instant::now()));
                }
                // Hodisa bermaydigan maydonlar uchun faqat taklif ochiq paytda tekshiramiz.
                if WATCHING.load(Relaxed) {
                    std::thread::park_timeout(Duration::from_millis(100));
                }
                // Hook dasturga tugmani uzatgach, muharrir kursorni yangilashini kutamiz.
                std::thread::sleep(Duration::from_millis(12));
            }
        }
    });
}

#[test]
#[ignore = "T3 Code yozuv maydoni fokusda bo'lishi kerak"]
fn t3_composer() {
    start();
    typed();
    for _ in 0..30 {
        std::thread::sleep(Duration::from_millis(100));
        if current().is_some() {
            return;
        }
    }
    panic!("T3 composer not found");
}

#[test]
#[ignore = "T3 Code yozuv maydoni fokusda bo'lishi kerak"]
fn composer_coordinates() {
    // SAFETY: sinov oqimida COM va DPI holatini tekshirib, so'ng tiklaymiz.
    unsafe {
        let old = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_UNAWARE);
        CoInitializeEx(None, COINIT_MULTITHREADED).ok().unwrap();
        let u: IUIAutomation =
            CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).unwrap();
        let h = GetForegroundWindow();
        assert!(is_t3(h));
        let virtualized = locate(&u, h, &mut StripSession::default(), 0).unwrap();
        let _ = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let Placement::Point(x, y) = locate(&u, h, &mut StripSession::default(), 0)
            .unwrap()
            .unwrap()
        else {
            panic!("kursor topilmadi")
        };
        let physical = (x, y);
        println!(
            "dpi {} virtual {:?} physical {:?}",
            GetDpiForWindow(h),
            virtualized,
            physical
        );
        start();
        typed();
        for _ in 0..30 {
            if current() == Some((h, physical.0, physical.1)) {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        assert_eq!(current(), Some((h, physical.0, physical.1)));
        drop(u);
        CoUninitialize();
        let _ = SetThreadDpiAwarenessContext(old);
    }
}

#[test]
fn editable_fields() {
    assert!(editable(Some(true), None, false));
    assert!(editable(None, Some(true), false));
    assert!(editable(None, None, true));
    assert!(!editable(None, None, false));
    for hint in [true, false] {
        assert!(!editable(Some(false), Some(true), hint));
        assert!(!editable(Some(true), Some(false), hint));
        assert!(!editable(None, Some(false), hint));
    }
}

#[test]
fn windows_registers_observers() {
    let events = listen();
    assert_eq!(events.0.len(), 4);
}
#[test]
fn focus_change_is_consumed_once() {
    // SAFETY: sun'iy hodisa xabar oqimida fokusni bekor qiladi.
    unsafe {
        on_event(
            HWINEVENTHOOK::default(),
            EVENT_SYSTEM_FOREGROUND,
            HWND::default(),
            0,
            0,
            0,
            0,
        );
    }
    assert!(take_focus_change());
    assert!(!take_focus_change());
}
