//! Platformadan mustaqil daemon yadrosi (Windows, macOS, Linux uchun umumiy).
//!
//! - [`action`]: klaviatura hodisasi → harakat (`PassThrough` / `Ignore` / `Execute`).
//! - [`settings`]: foydalanuvchi sozlamalari (`auto_capitalize`, `Shift+<harf>`).
//! - [`cli`]: `--pasport`, `--data`, `--selftest`, model va lug'atni yuklash.

pub mod action;
pub mod cli;
pub mod completion;
pub mod settings;

#[cfg(any(unix, test))]
pub mod instance;
