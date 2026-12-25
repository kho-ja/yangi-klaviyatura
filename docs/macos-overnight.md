# macOS Desktop sinovi

Mahalliy nusxa CGEventTap va AppKit bilan ishlaydi. Tizimga til qo‘shilmaydi. Accessibility ruxsati kerak. Birinchi ishga tushishda bitta standart NSTextField ochiladi. Menyudan «Sinab köriş…» orqali yana ochish mumkin.

- Ctrl+Option+Y vositani yoqadi yoki o‘chiradi. Ctrl+Option+L eski yozuv va yangi alifboni almashtiradi. Menyudagi yuzcha holatni bildiradi.
- Menyuda model, takliflar va faol ilova uchun istisno bor. Tanlovlar va ilovalarning bundle ID ro‘yxati uz.yangi-klaviyatura domenida saqlanadi.
- Birinchi harfdan boshlab mahalliy lug‘atdan beshtagacha taklif chiqadi. ↑ va ↓ tanlaydi, Tab birinchi yoki tanlangan so‘zni oladi. Enter faqat tanlangandan keyin qabul qiladi. Esc ro‘yxatni yopadi.
- Secure Event Input, AXSecureTextField, noma’lum maydon va istisnolarda belgi o‘qilmaydi. AXTextField, AXTextArea va AXComboBox bilan cheklangan. Maxsus muharrirlar boshqa rol bersa, konvertatsiya ham ishlamaydi. Kursor koordinatasi bo‘lmasa panel ekran pastida chiqadi.
- Takliflar uchun uchala platforma daemon-common/src/completion.rs modulini ishlatadi.

## Windows hostidagi natija

- cargo check --locked -p yangi-klaviyatura-macos --target aarch64-apple-darwin muvaffaqiyatli.
- cargo clippy --locked -p yangi-klaviyatura-macos --target aarch64-apple-darwin --no-deps -- -D warnings muvaffaqiyatli.
- cargo test --locked -p yangi-klaviyatura-macos jami 8 ta sinovdan 8 tasi o‘tdi, 0 xato, 0 o‘tkazib yuborilgan.
- --data target/desktop/data --selftest "G'isht o'zbekcha " sinovida model yuklandi, 1 152 775 so‘z, 0 suffiks, natija «Ğişt özbekça». Windows hostida umumiy CLI ham .ykmm ni taniydi. Mac to‘plamidan avtomatik topish hali tekshirilmagan.
- bash -n scripts/package-macos-pkg.sh va git diff --check muvaffaqiyatli.

## Mac kompyuterida qolgan ish

Windows hostida build.rs Objective-C kompilyatsiyasini o‘tkazib yuboradi. AppKit bog‘lanishi, ruxsatlar, klaviatura hodisalari va .pkg hali Mac qurilmasida tekshirilmagan. Masofaviy Mac uchun MCP ulanishi kerak.

1. Xcode Command Line Tools bilan cargo build --locked --release -p yangi-klaviyatura-macos va cargo test --locked -p yangi-klaviyatura-macos buyrug‘ini bajaring.
2. target/release/data ichida model.bin, lexicon.bin, english_reject.txt va uz_UZ.aff bo‘lsin. bash scripts/package-macos-pkg.sh VERSION aarch64 buyrug‘ida VERSION o‘rniga reliz raqamini qo‘ying. Paket model.ykmm va suggestions.bin ni quradi, konvertatsiyani tekshiradi. Eski tar.gz yo‘li o‘zgarmagan.
3. Yangi sessiyada birinchi oynani, TextEdit va Safari matn maydonlarini tekshiring. Tez yozish, kursor almashishi, ikkita monitor, parol maydoni, istisno va qayta ishga tushishda sozlamalarni sinang. AX so‘rovlari asosiy oqimda bajariladi, kechikishni o‘lchash kerak.
4. Paket imzolanmagan, notarizatsiya va nashr bajarilmagan.

## 03:21 JST · macOS
20 ta taklifdan 5 tasi bir vaqtda körinadi. ↑↓ orqali keyingi sahifaga ötiş, Tab yoki tanlovdan söng Enter bilan söz va böş joy kiritiş qoşildi. Windows hostida YANGI_KLAVIYATURA_DATA=target/desktop/data bilan cargo test --locked -p yangi-klaviyatura-macos -- --include-ignored 10/10 ötdi. Haqiqiy suggestions.bin ikkala yozuvda ozb va o uçun tekşirildi. Apple Silicon cargo check --tests va Clippy ötdi.
MacBook Air T3 orqali körindi, ammo Codex ishga tuşmadi (failed to load configuration: url is not supported for stdio in mcp_servers.backlog). Global sozlamalar özgartirilmadi, Mac’ga fayl yuborilmadi. Native AppKit, ruxsatlar va .pkg tekşirilmadi.
