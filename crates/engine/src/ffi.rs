//! C++/TSF qobig'i uchun UTF-16 C-ABI ko'prigi (`yangi-klaviyatura-engine`).
//!
//! Jarayon (process) ichida model + lug'at bir marta fon oqimida yuklanadi.
//! Yuklanish tugagunicha aniq qoidalar (`o'` → `ö`, `g'` → `ğ`) bloklanmasdan
//! ishlab turadi; yuklangach to'liq model + lug'at + `sh`/`ch` → `ş`/`ç` faollashadi.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, Once, OnceLock};

use crate::normalize::is_word_char;
use crate::Engine;

static INIT_ONCE: Once = Once::new();
static LOADED_ENGINE: OnceLock<Mutex<Engine>> = OnceLock::new();

fn load_engine_from_dir(data_dir: &Path) -> Option<Engine> {
    let model_path = data_dir.join("model.bin");
    let lexicon_path = [
        "lexicon.bin",
        "lexicon.txt",
        "uzbek_words.txt",
        "lexicon-new.txt",
    ]
    .iter()
    .map(|n| data_dir.join(n))
    .find(|p| p.exists())?;
    let reject_path = data_dir.join("english_reject.txt");
    let suffix_path = ["suffixes.txt", "affixes.txt", "uz_UZ.aff"]
        .iter()
        .map(|n| data_dir.join(n))
        .find(|p| p.exists());

    let mut engine = Engine::new();
    let ok = engine.load_resources(
        &model_path,
        &lexicon_path,
        if reject_path.exists() {
            Some(reject_path.as_path())
        } else {
            None
        },
        suffix_path.as_deref(),
    );
    if ok {
        Some(engine)
    } else {
        None
    }
}

unsafe fn utf16_to_string(ptr: *const u16, len: usize) -> String {
    if ptr.is_null() || len == 0 {
        return String::new();
    }
    let slice = unsafe { std::slice::from_raw_parts(ptr, len) };
    String::from_utf16_lossy(slice)
}

unsafe fn write_utf16(s: &str, output: *mut u16, output_capacity: usize) -> usize {
    let encoded: Vec<u16> = s.encode_utf16().collect();
    if !output.is_null() && output_capacity >= encoded.len() {
        unsafe { std::ptr::copy_nonoverlapping(encoded.as_ptr(), output, encoded.len()) };
    }
    encoded.len()
}

/// Fon oqimida `data/` katalogidan model va lug'atni bir marta yuklashni boshlaydi.
#[no_mangle]
pub unsafe extern "C" fn yangi_engine_init_data_dir(dir_utf16: *const u16, dir_len: usize) {
    let dir_str = unsafe { utf16_to_string(dir_utf16, dir_len) };
    if dir_str.is_empty() {
        return;
    }
    let path = PathBuf::from(dir_str);
    INIT_ONCE.call_once(move || {
        let _ = std::thread::Builder::new()
            .name("yangi-engine-loader".to_string())
            .spawn(move || {
                if let Some(engine) = load_engine_from_dir(&path) {
                    let _ = LOADED_ENGINE.set(Mutex::new(engine));
                }
            });
    });
}

/// Sinxron yuklash (testlar uchun). Model yuklansa 1, aks holda 0 qaytaradi.
#[no_mangle]
pub unsafe extern "C" fn yangi_engine_init_data_dir_sync(
    dir_utf16: *const u16,
    dir_len: usize,
) -> u8 {
    if LOADED_ENGINE.get().is_some() {
        return 1;
    }
    let dir_str = unsafe { utf16_to_string(dir_utf16, dir_len) };
    if dir_str.is_empty() {
        return 0;
    }
    if let Some(engine) = load_engine_from_dir(Path::new(&dir_str)) {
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
#[no_mangle]
pub unsafe extern "C" fn yangi_engine_convert_live_utf16(
    input: *const u16,
    input_len: usize,
    output: *mut u16,
    output_capacity: usize,
) -> usize {
    let raw = unsafe { utf16_to_string(input, input_len) };
    let converted = yangi_klaviyatura_core::process(&raw);
    unsafe { write_utf16(&converted, output, output_capacity) }
}

/// So'z chegarasidagi natijani kontekstni o'zgartirmasdan qaytaradi.
#[no_mangle]
pub unsafe extern "C" fn yangi_engine_preview_word_utf16(
    input: *const u16,
    input_len: usize,
    output: *mut u16,
    output_capacity: usize,
) -> usize {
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
    unsafe { write_utf16(&converted, output, output_capacity) }
}

/// So'zni yakunlab, to'liq model + lug'at natijasini qaytaradi va bigram kontekstini yangilaydi.
#[no_mangle]
pub unsafe extern "C" fn yangi_engine_commit_word_utf16(
    input: *const u16,
    input_len: usize,
    output: *mut u16,
    output_capacity: usize,
) -> usize {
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
