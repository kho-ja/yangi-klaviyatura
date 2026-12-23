//! macOS `CGEventTap` klaviatura tutqichi va Unicode injeksiya.
//!
//! Ishlash uchun macOS **System Settings → Privacy & Security → Accessibility**
//! ruxsati talab qilinadi.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use yangi_klaviyatura_core::Output;
use yangi_klaviyatura_daemon_common::action::{self, Action, DaemonState, KeyEvent};

use crate::events::*;
use crate::keymap::{cg_keycode_to_vk, KVK_DELETE};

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

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    static kAXTrustedCheckOptionPrompt: CFStringRef;
    fn AXIsProcessTrusted() -> bool;
    fn AXIsProcessTrustedWithOptions(options: *const c_void) -> bool;
}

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
    static kCFBooleanTrue: *const c_void;
    fn CFDictionaryCreate(
        allocator: *const c_void,
        keys: *const *const c_void,
        values: *const *const c_void,
        num_values: isize,
        key_callbacks: *const c_void,
        value_callbacks: *const c_void,
    ) -> *const c_void;
    fn CFMachPortCreateRunLoopSource(
        allocator: *const c_void,
        port: CFMachPortRef,
        order: isize,
    ) -> CFRunLoopSourceRef;
    fn CFRunLoopGetCurrent() -> CFRunLoopRef;
    fn CFRunLoopAddSource(rl: CFRunLoopRef, source: CFRunLoopSourceRef, mode: CFStringRef);
    fn CFRunLoopRun();
    fn CFRelease(cf: *const c_void);
}

static DEBUG: AtomicBool = AtomicBool::new(false);

pub fn set_debug(enabled: bool) {
    DEBUG.store(enabled, Ordering::Relaxed);
}

struct TapContext {
    state: Mutex<DaemonState>,
    tap: CFMachPortRef,
}

/// macOS Accessibility ruxsatini so'raydi va foydalanuvchi yoqqunicha kutadi.
unsafe fn ensure_accessibility_permission() {
    if AXIsProcessTrusted() {
        return;
    }
    let key = kAXTrustedCheckOptionPrompt as *const c_void;
    let val = kCFBooleanTrue;
    let dict = CFDictionaryCreate(
        std::ptr::null(),
        &key,
        &val,
        1,
        std::ptr::null(),
        std::ptr::null(),
    );
    let trusted = if !dict.is_null() {
        let ok = AXIsProcessTrustedWithOptions(dict);
        CFRelease(dict);
        ok
    } else {
        AXIsProcessTrusted()
    };
    if trusted {
        return;
    }

    println!("[yangi-klaviyatura] macOS Accessibility ruxsati kutilmoqda...");
    println!("  Ochilgan oynadan 'Open System Settings' ni bosib ruxsat bering.");
    while !AXIsProcessTrusted() {
        std::thread::sleep(std::time::Duration::from_secs(2));
    }
    println!("[yangi-klaviyatura] Accessibility ruxsati berildi!");
}

/// `CGEventTap` ni ishga tushiradi va joriy oqimni `CFRunLoopRun` bilan bloklaydi.
pub fn run(state: DaemonState) {
    // SAFETY: CoreGraphics/CoreFoundation C-API chaqiruvlari; `ctx_ptr` butun
    // `CFRunLoopRun` davomida yaroqli bo'lib, faqat loop tugagach ozod qilinadi.
    unsafe {
        ensure_accessibility_permission();

        let mask: CGEventMask = MASK;
        let ctx = Box::new(TapContext {
            state: Mutex::new(state),
            tap: std::ptr::null_mut(),
        });
        let ctx_ptr = Box::into_raw(ctx);

        let tap = CGEventTapCreate(
            KCG_SESSION_EVENT_TAP,
            KCG_HEAD_INSERT_EVENT_TAP,
            KCG_EVENT_TAP_OPTION_DEFAULT,
            mask,
            event_callback,
            ctx_ptr as *mut c_void,
        );
        if tap.is_null() {
            let _ = Box::from_raw(ctx_ptr);
            eprintln!("[yangi-klaviyatura] CGEventTapCreate muvaffaqiyatsiz tugadi.");
            eprintln!("  Accessibility ruxsatini tekshiring (System Settings → Privacy & Security → Accessibility).");
            std::process::exit(1);
        }

        (*ctx_ptr).tap = tap;

        let source = CFMachPortCreateRunLoopSource(std::ptr::null(), tap, 0);
        if source.is_null() {
            CFRelease(tap);
            let _ = Box::from_raw(ctx_ptr);
            eprintln!("[yangi-klaviyatura] CFMachPortCreateRunLoopSource muvaffaqiyatsiz tugadi.");
            std::process::exit(1);
        }

        let run_loop = CFRunLoopGetCurrent();
        CFRunLoopAddSource(run_loop, source, kCFRunLoopCommonModes);
        CGEventTapEnable(tap, true);

        println!("[yangi-klaviyatura] macOS CGEventTap faol.");
        CFRunLoopRun();

        CFRelease(source);
        CFRelease(tap);
        let _ = Box::from_raw(ctx_ptr);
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
    // `CFRunLoopRun()` tugamaguncha ozod qilinmaydi.
    let ctx = unsafe { &*(user_info as *const TapContext) };

    // Tizim vaqtinchalik o'chirib qo'ysa — darhol qayta yoqamiz.
    if event_type == KCG_EVENT_TAP_DISABLED_BY_TIMEOUT
        || event_type == KCG_EVENT_TAP_DISABLED_BY_USER_INPUT
    {
        if !ctx.tap.is_null() {
            // SAFETY: `ctx.tap` `CGEventTapCreate` qaytargan yaroqli `CFMachPortRef`.
            unsafe { CGEventTapEnable(ctx.tap, true) };
        }
        return event;
    }

    if resets_word(event_type) {
        if let Ok(mut st) = ctx.state.lock() {
            st.engine.reset_word();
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
            if let Ok(mut st) = ctx.state.lock() {
                st.engine.reset_word();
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

    let ch = if down && !ctrl && !alt {
        read_unicode_char(event)
    } else {
        None
    };

    let vk = cg_keycode_to_vk(keycode);
    let key_event = KeyEvent {
        vk,
        down,
        injected: false,
        ctrl,
        alt,
        shift,
        ch,
    };

    let action = match ctx.state.lock() {
        Ok(mut st) => {
            let was_enabled = st.enabled;
            let act = action::decide(&key_event, &mut st);
            if st.enabled != was_enabled {
                println!(
                    "[yangi-klaviyatura] holat: {}",
                    if st.enabled { "YOQILDI" } else { "O'CHIRILDI" }
                );
            }
            act
        }
        Err(_) => return event,
    };

    if DEBUG.load(Ordering::Relaxed) && down {
        eprintln!(
            "[debug] keycode={keycode:#04x} vk={vk:#04x} ch={ch:?} ctrl={ctrl} alt={alt} shift={shift} -> {action:?}"
        );
    }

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
    let ch = s.chars().next()?;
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
