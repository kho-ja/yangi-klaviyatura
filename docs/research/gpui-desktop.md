# Sozlamalar va tanishtiruv uchun GPUI

[Desktop arxitekturasi](../../.issues/12.md) bo‘yicha avval Windows’da Slint bilan bitta sozlamalar oynasini sinab ko‘rishni tavsiya qilaman. Oyna alohida jarayonda talab bo‘yicha ochilsin. Unga faqat sozlamalar uzatilsin. Oyna yopilganda jarayon tugasin. Tray, taklif oynasi va TSF bu tanlovdan mustaqil qolsin.

## Zed va Discord misollari

[Zed jamoasi](https://zed.dev/blog/gpui-own-repository) GPUI’ni muharrir bilan birga ishlab chiqqan va keyin alohida repozitoriyga ajratgan. [Discord jamoasi](https://discord.com/blog/how-discord-seamlessly-upgraded-millions-of-users-to-64-bit-architecture) esa desktop ilovasining 64 bitga o‘tishini bayon qilgan maqolada Electron’dan foydalanganini yozadi. Discord misoli GPUI unumdorligini baholashga asos bermaydi.

## Tanlovga ta’sir qiladigan farqlar

- **Slint.** [Winit oynalari va AccessKit](https://docs.slint.dev/latest/docs/rust/i_slint_backend_winit/) bilan oddiy shaklni sinash mumkin. [Slint litsenziyalari](https://slint.dev/blog/making-slint-desktop-ready) orasidan Royalty-Free tanlansa, masalan, «Dastur haqida» oynasida Slint ishlatilganini ko‘rsatish kerak. Oddiy sozlamalar uchun avval shu variantda klaviatura bilan boshqarishni tekshirgan bo‘lardim.
- **GPUI.** [Rust’da bevosita GPU orqali chizadi](https://gpui.rs/). [Windows, macOS va Linux’ni qo‘llaydi, litsenziyasi Apache-2.0](https://github.com/zed-industries/gpui#pre-10-status). Hali 1.0 ga yetmagan, API mosligi va Rust’ning minimal versiyasi kafolatlanmagan. Maxsus boshqaruv elementlari kerak bo‘lsa, versiyani mahkamlab sinashga arziydi. [AccessKit orqali Windows UI Automation, macOS va Linux AT-SPI bilan ishlaydi](https://gpui.rs/docs/app/accessibility/). Har bir maxsus elementning vazifasi, nomi, holati va amalini dasturchi belgilaydi.
- **Tauri 2.** [Rust paketi](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri/Cargo.toml) [Apache-2.0 yoki MIT](https://github.com/tauri-apps/tauri/blob/dev/Cargo.toml) litsenziyasini oladi. [Tizimdagi WebView](https://v2.tauri.app/reference/webview-versions/) Windows’da WebView2, macOS’da WKWebView, Linux’da WebKitGTK. Tayyor HTML interfeysini qayta ishlatish kerak bo‘lsa, shu variantni sinardim. Windows’da WebView2 yo‘q kompyuter uchun [oflayn o‘rnatishni](https://v2.tauri.app/distribute/windows-installer/#offline-installer) ham tekshirish kerak.

## Qarordan oldingi sinov

Uch variant uchun ham loyiha doirasida o‘lchov yo‘q. Bir xil kompyuterda bir xil Shift-qoida oynasining release talqinlarini solishtiraylik. Internet uzilgan holda o‘rnatish, paket hajmi, birinchi ochilishdan tugma bosish mumkin bo‘lguncha vaqt, barcha bog‘liq jarayonlarning jami xotirasi va yopilgach qolgan jarayonlarni qayd etaylik.

[Ekran o‘quvchisi bilan sinov](https://gpui.rs/docs/app/accessibility/) avval Windows’da Narrator, keyin macOS’da VoiceOver va Linux’da Orca bilan o‘tkazilsin. Tab bilan Shift-qoidaga o‘tib, uning nomi va holatini eshitish, Space bilan o‘zgartirish, saqlash va qayta ochib tekshirish mumkin bo‘lsin.
