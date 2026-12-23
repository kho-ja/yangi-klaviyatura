//! Yakka nusxa nazorati: faqat bitta daemon ishlashi kerak.
//!
//! Ikki daemon bir vaqtda ishlasa, ular bir-birining `SendInput` bilan
//! yuborgan belgilarini ko'rmaydi (filter `LLKHF_INJECTED` belgilarini
//! chetlab o'tadi) — shuning uchun ikkinchi daemonning engine holati
//! ekrandan ajraladi va u noto'g'ri matn yozadi (ortiqcha belgilar,
//! o'chib ketgan harflar).
//!
//! Nomlangan mutex buni oldini oladi.

use windows::core::PCWSTR;
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows::Win32::System::Threading::CreateMutexW;

const MUTEX_NAME: &str = "Local\\YangiKlaviyaturaDaemon";

/// `true` — bu nusxa egasi; `false` — boshqa nusxa allaqachon ishlayapti.
pub fn acquire_single_instance() -> bool {
    // SAFETY: Win32 `CreateMutexW` NUL-yakunlangan UTF-16 nom bilan chaqiriladi.
    unsafe {
        let name: Vec<u16> = MUTEX_NAME.encode_utf16().chain(std::iter::once(0)).collect();
        let handle = CreateMutexW(None, true, PCWSTR(name.as_ptr()));
        match handle {
            Ok(_) => {
                let already = GetLastError() == ERROR_ALREADY_EXISTS;
                if already {
                    eprintln!("[yangi-klaviyatura] boshqa nusxa allaqachon ishlayapti.");
                }
                !already
            }
            Err(e) => {
                // Mutexni yaratib bo'lmadi — tekshiruvni o'tkazib yuboramiz,
                // lekin jim qoldirmaymiz (muammo bo'lishi mumkin).
                eprintln!("[yangi-klaviyatura] yakka nusxa nazoratini o'rnatib bo'lmadi: {e:?}");
                true
            }
        }
    }
}
