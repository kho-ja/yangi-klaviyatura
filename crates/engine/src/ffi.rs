//! C++/TSF qobig'i uchun UTF-16 C-ABI ko'prigi (`yangi-klaviyatura-engine`).
//!
//! Jarayon (process) ichida model + lug'at bir marta fon oqimida yuklanadi.
//! Yuklanish tugagunicha aniq qoidalar (`o'` → `ö`, `g'` → `ğ`) bloklanmasdan
//! ishlab turadi; yuklangach to'liq model + lug'at + `sh`/`ch` → `ş`/`ç` faollashadi.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, Once, OnceLock};

use crate::normalize::is_word_char;
use crate::resources::{find_model_path, ResourcePaths};
use crate::Engine;

static INIT_ONCE: Once = Once::new();
static LOADED_ENGINE: OnceLock<Mutex<Engine>> = OnceLock::new();

unsafe fn utf16_to_string(ptr: *const u16, len: usize) -> String {
    if ptr.is_null() || len == 0 {
        return String::new();
    }
    // SAFETY: chaqiruvchi `ptr` kamida `len` ta o'qiladigan `u16` ga ishora qilishini kafolatlaydi.
    let slice = unsafe { std::slice::from_raw_parts(ptr, len) };
    String::from_utf16_lossy(slice)
}

unsafe fn write_utf16(s: &str, output: *mut u16, output_capacity: usize) -> usize {
    let encoded: Vec<u16> = s.encode_utf16().collect();
    if !output.is_null() && output_capacity >= encoded.len() {
        // SAFETY: `output_capacity >= encoded.len()` va chaqiruvchi yoziladigan buffer bergan.
        unsafe { std::ptr::copy_nonoverlapping(encoded.as_ptr(), output, encoded.len()) };
    }
    encoded.len()
}

/// TSF katalogni tanlayotganda model formatini Rust bilan bir xil aniqlashi kerak.
///
/// # Safety
///
/// `dir_len > 0` bo'lsa, `dir_utf16` kamida `dir_len` ta o'qiladigan `u16` ga ishora qilishi shart.
#[no_mangle]
pub unsafe extern "C" fn yangi_engine_has_model(dir_utf16: *const u16, dir_len: usize) -> u8 {
    // SAFETY: chaqiruvchi yuqoridagi UTF-16 bufer shartini bajaradi.
    let dir = unsafe { utf16_to_string(dir_utf16, dir_len) };
    u8::from(!dir.is_empty() && find_model_path(Path::new(&dir)).is_some())
}

/// Fon oqimida `data/` katalogidan model va lug'atni bir marta yuklashni boshlaydi.
///
/// # Safety
///
/// `dir_len > 0` bo'lsa, `dir_utf16` kamida `dir_len` ta o'qiladigan `u16` ga ishora qilishi shart.
#[no_mangle]
pub unsafe extern "C" fn yangi_engine_init_data_dir(dir_utf16: *const u16, dir_len: usize) {
    // SAFETY: funksiya `# Safety` shartiga ko'ra `dir_utf16`/`dir_len` yaroqli.
    let dir_str = unsafe { utf16_to_string(dir_utf16, dir_len) };
    if dir_str.is_empty() {
        return;
    }
    let path = PathBuf::from(dir_str);
    INIT_ONCE.call_once(move || {
        let _ = std::thread::Builder::new()
            .name("yangi-engine-loader".to_string())
            .spawn(move || {
                if let Some(engine) = ResourcePaths::discover(&path).load() {
                    let _ = LOADED_ENGINE.set(Mutex::new(engine));
                }
            });
    });
}

/// Sinxron yuklash (testlar uchun). Model yuklansa 1, aks holda 0 qaytaradi.
///
/// # Safety
///
/// `dir_len > 0` bo'lsa, `dir_utf16` kamida `dir_len` ta o'qiladigan `u16` ga ishora qilishi shart.
#[no_mangle]
pub unsafe extern "C" fn yangi_engine_init_data_dir_sync(
    dir_utf16: *const u16,
    dir_len: usize,
) -> u8 {
    if LOADED_ENGINE.get().is_some() {
        return 1;
    }
    // SAFETY: funksiya `# Safety` shartiga ko'ra `dir_utf16`/`dir_len` yaroqli.
    let dir_str = unsafe { utf16_to_string(dir_utf16, dir_len) };
    if dir_str.is_empty() {
        return 0;
    }
    if let Some(engine) = ResourcePaths::discover(Path::new(&dir_str)).load() {
        let _ = LOADED_ENGINE.set(Mutex::new(engine));
        1
    } else {
        0
    }
}

/// Belgi so'z ichiga kiradimi (`a-z`, `ö`, `ş`, `ç`, `ğ`, apostroflar).
#[no_mangle]
pub extern "C" fn yangi_engine_is_word_char(ch: u16) -> u8 {
    match char::from_u32(ch as u32) {
        Some(c) if is_word_char(c) => 1,
        _ => 0,
    }
}

/// Yozish jarayonidagi darhol aniq qoidalar (`o'` → `ö`, `g'` → `ğ`).
///
/// # Safety
///
/// - `input_len > 0` bo'lsa, `input` kamida `input_len` ta o'qiladigan `u16` ga ishora qilishi shart.
/// - `output` null bo'lmasa, kamida `output_capacity` ta yoziladigan `u16` sig'imiga ega bo'lishi shart.
#[no_mangle]
pub unsafe extern "C" fn yangi_engine_convert_live_utf16(
    input: *const u16,
    input_len: usize,
    output: *mut u16,
    output_capacity: usize,
) -> usize {
    // SAFETY: funksiya `# Safety` shartiga ko'ra `input`/`input_len` yaroqli.
    let raw = unsafe { utf16_to_string(input, input_len) };
    let converted = yangi_klaviyatura_core::process(&raw);
    // SAFETY: funksiya `# Safety` shartiga ko'ra `output`/`output_capacity` yaroqli.
    unsafe { write_utf16(&converted, output, output_capacity) }
}

/// So'z chegarasidagi natijani kontekstni o'zgartirmasdan qaytaradi.
///
/// # Safety
///
/// - `input_len > 0` bo'lsa, `input` kamida `input_len` ta o'qiladigan `u16` ga ishora qilishi shart.
/// - `output` null bo'lmasa, kamida `output_capacity` ta yoziladigan `u16` sig'imiga ega bo'lishi shart.
#[no_mangle]
pub unsafe extern "C" fn yangi_engine_preview_word_utf16(
    input: *const u16,
    input_len: usize,
    output: *mut u16,
    output_capacity: usize,
) -> usize {
    // SAFETY: funksiya `# Safety` shartiga ko'ra `input`/`input_len` yaroqli.
    let raw = unsafe { utf16_to_string(input, input_len) };
    let converted = if let Some(lock) = LOADED_ENGINE.get() {
        if let Ok(eng) = lock.lock() {
            eng.preview_word(&raw)
        } else {
            yangi_klaviyatura_core::process(&raw)
        }
    } else {
        yangi_klaviyatura_core::process(&raw)
    };
    // SAFETY: funksiya `# Safety` shartiga ko'ra `output`/`output_capacity` yaroqli.
    unsafe { write_utf16(&converted, output, output_capacity) }
}

/// So'zni yakunlab, to'liq model + lug'at natijasini qaytaradi va bigram kontekstini yangilaydi.
///
/// # Safety
///
/// - `input_len > 0` bo'lsa, `input` kamida `input_len` ta o'qiladigan `u16` ga ishora qilishi shart.
/// - `output` null bo'lmasa, kamida `output_capacity` ta yoziladigan `u16` sig'imiga ega bo'lishi shart.
#[no_mangle]
pub unsafe extern "C" fn yangi_engine_commit_word_utf16(
    input: *const u16,
    input_len: usize,
    output: *mut u16,
    output_capacity: usize,
) -> usize {
    // SAFETY: funksiya `# Safety` shartiga ko'ra `input`/`input_len` yaroqli.
    let raw = unsafe { utf16_to_string(input, input_len) };
    let converted = if let Some(lock) = LOADED_ENGINE.get() {
        if let Ok(mut eng) = lock.lock() {
            eng.commit_word(&raw)
        } else {
            yangi_klaviyatura_core::process(&raw)
        }
    } else {
        yangi_klaviyatura_core::process(&raw)
    };
    // SAFETY: funksiya `# Safety` shartiga ko'ra `output`/`output_capacity` yaroqli.
    unsafe { write_utf16(&converted, output, output_capacity) }
}

/// Bigram kontekstini tozalaydi.
#[no_mangle]
pub extern "C" fn yangi_engine_reset_context() {
    if let Some(lock) = LOADED_ENGINE.get() {
        if let Ok(mut eng) = lock.lock() {
            eng.reset_context();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tsf_checks_mapped_model_without_loading_it() {
        let dir = std::env::temp_dir().join(format!("yk-tsf-ö-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let path: Vec<_> = dir.to_string_lossy().encode_utf16().collect();
        // SAFETY: `path` har bir chaqiruv davomida o'qish uchun yaroqli.
        let has_model = || unsafe { yangi_engine_has_model(path.as_ptr(), path.len()) };
        assert_eq!(has_model(), 0);
        std::fs::write(dir.join("model.ykmm"), b"stub").unwrap();
        assert_eq!(has_model(), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
