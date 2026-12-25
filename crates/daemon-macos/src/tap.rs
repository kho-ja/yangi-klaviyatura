//! macOS `CGEventTap` klaviatura tutqichi va Unicode injeksiya.
//!
//! Ishlash uchun macOS **System Settings → Privacy & Security → Accessibility**
//! ruxsati talab qilinadi.

use crate::desktop::Desktop;
use std::ffi::{c_void, CString};
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};
use std::sync::Mutex;

use yangi_klaviyatura_core::Output;
use yangi_klaviyatura_daemon_common::action::{Action, KeyEvent};
use yangi_klaviyatura_daemon_common::settings;

use crate::events::*;
use crate::keymap::{cg_keycode_to_vk, shortcut_toggle_index, KVK_DELETE};

/// O'zimiz yuborgan hodisalarni tanib olish uchun `CGEventSourceUserData` belgisi ("YKLV").
const INJECTED_TAG: i64 = 0x594B_4C56;

const KCG_SESSION_EVENT_TAP: u32 = 1;
const KCG_HEAD_INSERT_EVENT_TAP: u32 = 0;
const KCG_EVENT_TAP_OPTION_DEFAULT: u32 = 0;

const KCG_EVENT_TAP_DISABLED_BY_TIMEOUT: u32 = 0xFFFF_FFFE;
const KCG_EVENT_TAP_DISABLED_BY_USER_INPUT: u32 = 0xFFFF_FFFF;

const KCG_KEYBOARD_EVENT_KEYCODE: u32 = 9;
const KCG_EVENT_SOURCE_USER_DATA: u32 = 42;

const KCG_EVENT_FLAG_MASK_SHIFT: u64 = 0x0002_0000;
const KCG_EVENT_FLAG_MASK_CONTROL: u64 = 0x0004_0000;
const KCG_EVENT_FLAG_MASK_ALTERNATE: u64 = 0x0008_0000;
const KCG_EVENT_FLAG_MASK_COMMAND: u64 = 0x0010_0000;

type CFMachPortRef = *mut c_void;
type CFRunLoopSourceRef = *mut c_void;
type CFRunLoopRef = *mut c_void;
type CFStringRef = *const c_void;
type CGEventRef = *mut c_void;
type CGEventTapProxy = *mut c_void;
type CGEventMask = u64;
type CGEventFlags = u64;

type CGEventTapCallBack = extern "C" fn(
    proxy: CGEventTapProxy,
    event_type: u32,
    event: CGEventRef,
    user_info: *mut c_void,
) -> CGEventRef;

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        events_of_interest: CGEventMask,
        callback: CGEventTapCallBack,
        user_info: *mut c_void,
    ) -> CFMachPortRef;
    fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
    fn CGEventGetIntegerValueField(event: CGEventRef, field: u32) -> i64;
    fn CGEventSetIntegerValueField(event: CGEventRef, field: u32, value: i64);
    fn CGEventGetFlags(event: CGEventRef) -> CGEventFlags;
    fn CGEventSetFlags(event: CGEventRef, flags: CGEventFlags);
    fn CGEventKeyboardGetUnicodeString(
        event: CGEventRef,
        max_string_length: usize,
        actual_string_length: *mut usize,
        unicode_string: *mut u16,
    );
    fn CGEventKeyboardSetUnicodeString(
        event: CGEventRef,
        string_length: usize,
        unicode_string: *const u16,
    );
    fn CGEventCreateKeyboardEvent(
        source: *mut c_void,
        virtual_key: u16,
        key_down: bool,
    ) -> CGEventRef;
    fn CGEventPost(tap: u32, event: CGEventRef);
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCFRunLoopCommonModes: CFStringRef;
    fn CFMachPortInvalidate(port: CFMachPortRef);
    fn CFMachPortCreateRunLoopSource(
        allocator: *const c_void,
        port: CFMachPortRef,
        order: isize,
    ) -> CFRunLoopSourceRef;
    fn CFRunLoopGetCurrent() -> CFRunLoopRef;
    fn CFRunLoopAddSource(rl: CFRunLoopRef, source: CFRunLoopSourceRef, mode: CFStringRef);

    fn CFRelease(cf: *const c_void);
}

extern "C" {
    fn yk_run(ctx: *mut c_void, start: unsafe extern "C" fn(*mut c_void) -> bool);
    fn yk_popup_visible() -> bool;
    fn yk_mouse_in_popup() -> bool;
    fn yk_ready() -> bool;
    fn yk_scope() -> u64;
    fn yk_generation() -> u64;
    fn yk_invalidate_scope();
    fn yk_toggle(index: i32);
    fn yk_show_suggestions(
        words: *const *const std::ffi::c_char,
        count: usize,
        selected: i32,
    );
}

static ACTIVE_CTX: AtomicPtr<TapContext> = AtomicPtr::new(std::ptr::null_mut());
static AUTO_CAPITALIZE: AtomicBool = AtomicBool::new(false);

fn show_suggestions(words: &[String], selected: Option<usize>) {
    if words.is_empty() {
        // SAFETY: Bo‘sh ro‘yxat bilan yopish chaqiruvi.
        unsafe { yk_show_suggestions(std::ptr::null(), 0, -1) };
        return;
    }
    let cstrings: Vec<CString> = words
        .iter()
        .take(5)
        .filter_map(|w| CString::new(w.as_str()).ok())
        .collect();
    let ptrs: Vec<*const std::ffi::c_char> = cstrings.iter().map(|s| s.as_ptr()).collect();
    let sel = selected.map_or(-1, |i| i as i32);
    // SAFETY: `ptrs` va `cstrings` chaqiruv davomida tirik; AppKit nusxani darhol oladi.
    unsafe { yk_show_suggestions(ptrs.as_ptr(), ptrs.len(), sel) };
}

fn hide_suggestions() {
    show_suggestions(&[], None);
}

/// Takliflar oynasida sichqoncha bilan bosilgan `index` (0..5) qatorni qabul qiladi.
#[no_mangle]
pub extern "C" fn yk_accept_suggestion(index: i32) {
    let Ok(idx) = usize::try_from(index) else {
        return;
    };
    let ptr = ACTIVE_CTX.load(Ordering::Acquire);
    if ptr.is_null() {
        return;
    }
    // SAFETY: `ACTIVE_CTX` `run()` ichida o‘rnatiladi va `yk_run` tugagach tozalanadi;
    // ushbu callback faqat AppKit asosiy oqimida `yk_run` davomida chaqiriladi.
    let ctx = unsafe { &*ptr };
    let outputs = {
        let Ok(mut st) = ctx.state.try_lock() else {
            return;
        };
        let out = st.accept_visible(idx);
        hide_suggestions();
        out
    };
    if let Some(outputs) = outputs {
        inject_outputs(&outputs);
    }
}

/// Joriy `auto_capitalize` holatini AppKit sozlamalar oynasiga qaytaradi.
#[no_mangle]
pub extern "C" fn yk_get_auto_capitalize() -> bool {
    AUTO_CAPITALIZE.load(Ordering::Relaxed)
}

/// `auto_capitalize` holatini jonli yadroda va `settings.txt` faylida yangilaydi.
#[no_mangle]
pub extern "C" fn yk_set_auto_capitalize(enabled: bool) {
    AUTO_CAPITALIZE.store(enabled, Ordering::Relaxed);
    let ptr = ACTIVE_CTX.load(Ordering::Acquire);
    if !ptr.is_null() {
        // SAFETY: `ACTIVE_CTX` `yk_run` davomida yaroqli.
        let ctx = unsafe { &*ptr };
        if let Ok(mut st) = ctx.state.try_lock() {
            st.set_auto_capitalize(enabled);
        }
    }
    if let Err(err) = settings::persist_auto_capitalize(&settings::settings_path(), enabled) {
        eprintln!("auto_capitalize saqlanmadi: {err}");
    }
}

/// Faol Shift-qoidalarining qisqa matnini (masalan, `Shift+X → ş, Shift+V → ç`)
/// NUL bilan tugaydigan UTF-8 satr sifatida AppKit buferiga yozadi.
///
/// # Safety
/// `out` kamida `len` bayt yoziladigan xotira bo‘lishi shart.
#[no_mangle]
pub unsafe extern "C" fn yk_fallback_keys_summary(
    out: *mut std::ffi::c_char,
    len: usize,
) -> usize {
    if out.is_null() || len == 0 {
        return 0;
    }
    let summary = settings::format_fallback_keys(&settings::Settings::load().fallback_keys);
    let mut end = summary.len().min(len - 1);
    while end > 0 && !summary.is_char_boundary(end) {
        end -= 1;
    }
    // SAFETY: `out` kamida `len` baytga ega va `end < len`, shuning uchun NUL bayt sig‘adi.
    unsafe {
        std::ptr::copy_nonoverlapping(summary.as_ptr(), out.cast::<u8>(), end);
        *out.add(end) = 0;
    }
    end
}

struct TapContext {
    state: Mutex<Desktop>,
    tap: CFMachPortRef,
}

pub fn run(state: Desktop) {
    AUTO_CAPITALIZE.store(settings::Settings::load().auto_capitalize, Ordering::Relaxed);
    // SAFETY: CoreGraphics/CoreFoundation C-API chaqiruvlari; `ctx_ptr` butun
    // `yk_run` davomida yaroqli bo'lib, faqat loop tugagach ozod qilinadi.
    unsafe {
        let ctx = Box::new(TapContext {
            state: Mutex::new(state),
            tap: std::ptr::null_mut(),
        });
        let ctx_ptr = Box::into_raw(ctx);
        ACTIVE_CTX.store(ctx_ptr, Ordering::Release);

        yk_run(ctx_ptr.cast(), start_tap);
        ACTIVE_CTX.store(std::ptr::null_mut(), Ordering::Release);
        let ctx = Box::from_raw(ctx_ptr);
        if !ctx.tap.is_null() {
            CFMachPortInvalidate(ctx.tap);
            CFRelease(ctx.tap);
        }
    }
}

// Called on the AppKit main loop only after Accessibility authorization.
unsafe extern "C" fn start_tap(data: *mut c_void) -> bool {
    unsafe {
        let tap = CGEventTapCreate(
            KCG_SESSION_EVENT_TAP,
            KCG_HEAD_INSERT_EVENT_TAP,
            KCG_EVENT_TAP_OPTION_DEFAULT,
            MASK,
            event_callback,
            data,
        );
        if tap.is_null() {
            return false;
        }
        let source = CFMachPortCreateRunLoopSource(std::ptr::null(), tap, 0);
        if source.is_null() {
            CFRelease(tap);
            return false;
        }
        (*data.cast::<TapContext>()).tap = tap;
        let run_loop = CFRunLoopGetCurrent();
        CFRunLoopAddSource(run_loop, source, kCFRunLoopCommonModes);
        CGEventTapEnable(tap, true);

        println!("[yangi-klaviyatura] macOS CGEventTap faol.");
        CFRelease(source);
        true
    }
}

extern "C" fn event_callback(
    _proxy: CGEventTapProxy,
    event_type: u32,
    event: CGEventRef,
    user_info: *mut c_void,
) -> CGEventRef {
    if user_info.is_null() {
        return event;
    }
    // SAFETY: `user_info` `run()` ichida `Box::into_raw(ctx)` bilan yaratilgan va
    // `yk_run()` tugamaguncha ozod qilinmaydi.
    let ctx = unsafe { &*(user_info as *const TapContext) };

    // Tizim vaqtinchalik o'chirib qo'ysa — darhol qayta yoqamiz.
    if event_type == KCG_EVENT_TAP_DISABLED_BY_TIMEOUT
        || event_type == KCG_EVENT_TAP_DISABLED_BY_USER_INPUT
    {
        if let Ok(mut st) = ctx.state.try_lock() {
            st.reset();
            hide_suggestions();
        }
        if !ctx.tap.is_null() {
            // SAFETY: `ctx.tap` `CGEventTapCreate` qaytargan yaroqli `CFMachPortRef`.
            unsafe { CGEventTapEnable(ctx.tap, true) };
        }
        return event;
    }

    // The AppKit timer clears readiness when permission is revoked.
    // SAFETY: `yk_ready` faqat asosiy oqimdagi tayyorlik bayrog‘ini o‘qiydi.
    if !unsafe { yk_ready() } {
        return event;
    }

    if resets_word(event_type) {
        // SAFETY: Taklif oynasi ustiga bosilganda `YKPopupView::mouseDown:` qabul qilishi uchun
        // holatni tozalamaymiz va oynani yashirmaymiz.
        if unsafe { yk_mouse_in_popup() } {
            return event;
        }
        // SAFETY: Sichqoncha bosilishi fokusni o‘zgartirishi mumkin, AX keshini darhol tozalaymiz.
        unsafe { yk_invalidate_scope() };
        if let Ok(mut st) = ctx.state.try_lock() {
            st.reset();
            hide_suggestions();
        }
        return event;
    }
    if event_type != KCG_EVENT_KEY_DOWN && event_type != KCG_EVENT_KEY_UP {
        return event;
    }

    // SAFETY: `event` macOS `CGEventTapCallBack` tomonidan berilgan yaroqli `CGEventRef`.
    let user_data = unsafe { CGEventGetIntegerValueField(event, KCG_EVENT_SOURCE_USER_DATA) };
    if user_data == INJECTED_TAG {
        return event;
    }

    // SAFETY: `event` yaroqli `CGEventRef`.
    let flags = unsafe { CGEventGetFlags(event) };
    // Command (⌘) bosilgan — macOS tizim shortcutlari (⌘C, ⌘V, ⌘Tab...) hech qachon tegilmaydi.
    if (flags & KCG_EVENT_FLAG_MASK_COMMAND) != 0 {
        if event_type == KCG_EVENT_KEY_DOWN {
            // SAFETY: Command yorliqlari (⌘Tab, ⌘L...) fokusni o‘zgartirishi mumkin.
            unsafe { yk_invalidate_scope() };
            if let Ok(mut st) = ctx.state.try_lock() {
                st.reset();
                hide_suggestions();
            }
        }
        return event;
    }

    // SAFETY: `event` yaroqli klaviatura `CGEventRef`.
    let keycode = unsafe { CGEventGetIntegerValueField(event, KCG_KEYBOARD_EVENT_KEYCODE) } as u16;
    let down = event_type == KCG_EVENT_KEY_DOWN;
    let ctrl = (flags & KCG_EVENT_FLAG_MASK_CONTROL) != 0;
    let alt = (flags & KCG_EVENT_FLAG_MASK_ALTERNATE) != 0;
    let shift = (flags & KCG_EVENT_FLAG_MASK_SHIFT) != 0;

    if !down {
        return event;
    }
    let Ok(mut st) = ctx.state.try_lock() else {
        return event;
    };
    if ctrl && alt && !shift {
        if let Some(toggle_idx) = shortcut_toggle_index(keycode, read_unicode_char(event)) {
            st.reset();
            // SAFETY: 8 — kCGKeyboardEventAutorepeat, menyu indeksi 0 yoki 1.
            unsafe {
                if CGEventGetIntegerValueField(event, 8) == 0 {
                    yk_toggle(toggle_idx);
                }
            }
            return std::ptr::null_mut();
        }
    }
    // SAFETY: Tap va AppKit bitta asosiy oqimda ishlaydi.
    let scope = unsafe { yk_scope() };
    if scope == 0 || ctrl || alt {
        st.reset();
        hide_suggestions();
        return event;
    }
    // SAFETY: AppKit holati faqat asosiy oqimda tekşiriladi.
    if matches!(keycode, 36 | 48 | 53 | 76 | 125 | 126) && !unsafe { yk_popup_visible() } {
        st.dismiss_suggestions();
    }
    let key_event = KeyEvent {
        vk: cg_keycode_to_vk(keycode),
        down,
        injected: false,
        ctrl,
        alt,
        shift,
        ch: read_unicode_char(event),
    };
    let action = st.key(scope, &key_event, keycode);
    if matches!(&action, Action::Execute(outputs) if !outputs.is_empty()) {
        // SAFETY: Yengil avlod hisoblagichini tekshirish orqali qo‘shimcha AX IPC qilmasdan
        // fokus o‘zgarmaganini tasdiqlaymiz.
        if unsafe { yk_generation() } != (scope >> 8) {
            st.reset();
            hide_suggestions();
            return event;
        }
    }
    let (page, selected) = st.visible_page();
    show_suggestions(page, selected);
    drop(st);
    match action {
        Action::PassThrough | Action::Ignore => event,
        Action::Execute(outputs) => {
            inject_outputs(&outputs);
            std::ptr::null_mut() // asl tugmani yutamiz
        }
    }
}

fn read_unicode_char(event: CGEventRef) -> Option<char> {
    let mut buf = [0u16; 8];
    let mut len: usize = 0;
    // SAFETY: `buf` 8 ta `u16` sig'imiga ega, `len` esa yaroqli `&mut usize`.
    unsafe {
        CGEventKeyboardGetUnicodeString(event, buf.len(), &mut len, buf.as_mut_ptr());
    }
    if len == 0 {
        return None;
    }
    let slice = &buf[..len.min(buf.len())];
    let s = String::from_utf16_lossy(slice);
    let mut chars = s.chars();
    let ch = chars.next()?;
    if chars.next().is_some() || ch == char::REPLACEMENT_CHARACTER {
        return None;
    }
    // Control belgilarni (\x08, \x1B, \x7F) oddiy harf deb qabul qilmaymiz;
    // Enter (\r / \n) va Tab (\t) so'z chegarasi sifatida o'tadi.
    if ch.is_control() && !matches!(ch, '\r' | '\n' | '\t') {
        None
    } else {
        Some(ch)
    }
}

fn inject_outputs(outputs: &[Output]) {
    inject(outputs, |step| match step {
        Injection::Delete => send_key(KVK_DELETE),
        Injection::Pause(delay) => std::thread::sleep(delay),
        Injection::Text(text) => send_unicode_string(text),
    });
}

fn send_key(virtual_key: u16) {
    // SAFETY: CoreGraphics klaviatura hodisasi yaratish, post qilish va darhol `CFRelease`.
    unsafe {
        for down in [true, false] {
            let ev = CGEventCreateKeyboardEvent(std::ptr::null_mut(), virtual_key, down);
            if !ev.is_null() {
                CGEventSetFlags(ev, 0);
                CGEventSetIntegerValueField(ev, KCG_EVENT_SOURCE_USER_DATA, INJECTED_TAG);
                CGEventPost(KCG_ANNOTATED_SESSION_EVENT_TAP, ev);
                CFRelease(ev);
            }
        }
    }
}

fn send_unicode_string(text: &str) {
    let utf16: Vec<u16> = text.encode_utf16().collect();
    // macOS CGEventKeyboardSetUnicodeString bitta hodisada 20 tagacha UTF-16 kodini qabul qiladi.
    for chunk in utf16.chunks(20) {
        // SAFETY: `chunk` yaroqli UTF-16 slice (uzunligi <= 20); har bir `ev` darhol `CFRelease` qilinadi.
        unsafe {
            for down in [true, false] {
                let ev = CGEventCreateKeyboardEvent(std::ptr::null_mut(), 0, down);
                if !ev.is_null() {
                    CGEventSetFlags(ev, 0);
                    CGEventSetIntegerValueField(ev, KCG_EVENT_SOURCE_USER_DATA, INJECTED_TAG);
                    CGEventKeyboardSetUnicodeString(ev, chunk.len(), chunk.as_ptr());
                    CGEventPost(KCG_ANNOTATED_SESSION_EVENT_TAP, ev);
                    CFRelease(ev);
                }
            }
        }
    }
}
