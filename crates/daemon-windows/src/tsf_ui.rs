//! TSF tajribasi uchun mahalliy lug'at va Slint kadrini ulash.
use yangi_klaviyatura_daemon_common::completion;
#[cfg_attr(feature = "desktop", allow(dead_code))]
mod panel;
use std::{path::Path, sync::OnceLock};
static DICT: OnceLock<Option<completion::Dictionary>> = OnceLock::new();

/// C++ tomoni UTF-16 satrlari va 5 ta 96 belgili katakni ajratadi.
///
/// # Safety
/// Ko'rsatkichlar berilgan uzunliklarda yaroqli, yozish sohasi mustaqil bo'lishi kerak.
#[no_mangle]
pub unsafe extern "C" fn yk_candidates(
    path: *const u16,
    n: usize,
    raw: *const u16,
    len: usize,
    out: *mut u16,
) -> usize {
    if path.is_null() || raw.is_null() || out.is_null() || len > 80 || n > 32767 {
        return 0;
    }
    std::panic::catch_unwind(|| {
        // SAFETY: uzunliklar C++ satrlari va natija jadvalidan olindi.
        let (dir, prefix, slots) = unsafe {
            (
                std::slice::from_raw_parts(path, n),
                std::slice::from_raw_parts(raw, len),
                std::slice::from_raw_parts_mut(out, 480),
            )
        };
        let Some(d) = DICT.get_or_init(|| {
            completion::Dictionary::load(
                &Path::new(&String::from_utf16_lossy(dir)).join("lexicon.bin"),
            )
            .ok()
        }) else {
            return 0;
        };
        slots.fill(0);
        let words = d.words(&String::from_utf16_lossy(prefix), false);
        let mut count = 0;
        for word in words.iter().take(5) {
            let units: Vec<_> = word.encode_utf16().collect();
            if units.len() >= 96 {
                continue;
            }
            slots[count * 96..count * 96 + units.len()].copy_from_slice(&units);
            count += 1;
        }
        count
    })
    .unwrap_or(0)
}

/// # Safety
/// Jadval 480 ta UTF-16 birlikdan iborat. Piksel buferi w*h ta u32 sig'diradi.
#[no_mangle]
pub unsafe extern "C" fn yk_frame(
    slots: *const u16,
    n: usize,
    index: usize,
    w: i32,
    h: i32,
    dpi: i32,
    out: *mut u32,
) -> bool {
    if slots.is_null()
        || out.is_null()
        || n > 5
        || index >= n
        || !(1..=1600).contains(&w)
        || !(1..=1200).contains(&h)
        || !(48..=480).contains(&dpi)
    {
        return false;
    }
    std::panic::catch_unwind(|| {
        // SAFETY: n ko'pi bilan besh, har katak uzunligi 96.
        let words: Vec<_> = unsafe { std::slice::from_raw_parts(slots, n * 96) }
            .as_chunks::<96>()
            .0
            .iter()
            .map(|s| String::from_utf16_lossy(&s[..s.iter().position(|&c| c == 0).unwrap_or(96)]))
            .collect();
        panel::frame((w, h, dpi), &words, index, false, false, |pixels| {
            assert_eq!(pixels.len(), (w * h) as usize);
            // SAFETY: C++ tomoni alohida w*h o'lchamli DIB ajratgan.
            unsafe { std::ptr::copy_nonoverlapping(pixels.as_ptr(), out, pixels.len()) }
        });
    })
    .is_ok()
}
