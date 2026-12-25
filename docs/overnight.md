# 25 dekabr 2026 · 09:30 JST gacha

## Ertalabki hisobot · 25 dekabr 09:10 JST

**Windows 0.1.27 sinov uçun tayyor.** Hozir 0.1.24 jarayoni işlayapti. Uni yopmadim, yangilamadim va sozlamalariga tegmadim. Vaqtinça sinov jarayoni qolmagan. Heç narsa naşr qilinmadi.

- [Windows installer](../target/desktop/Yangi-Klaviyatura-Desktop-Preview-0.1.27.exe) — 22 ta release testi ötdi. Paketni örnatmasdan qayta tekşirdim. 6 fayl mos, 71/71 misol ötdi. 256 sozlama kombinatsiyasi va 12 davra × 5 qisqa tekşiruv ötdi. 6 interaktiv sinov ötkazilmadi. Avval 0.1.24 dan yangilaş, quvvat holati, taniştiruvdagi yagona maydon va T3 Code’da kursor, taklif va Tab’ni tekşiriş kerak. Uzoq muddatli barqarorlik va jonli parol maydonlari tasdiqlanmagan.
- [Linux x86_64 arxivi](../target/linux-overnight/yangi-klaviyatura-linux-x86_64-preview.tar.gz) — QEMU’da 10/10 va haqiqiy model sinovi ötdi. Binar, skriptlar va 5 ma’lumot fayli mos. X11, Wayland, GTK, AT-SPI, systemd, udev va jismoniy klaviatura bilan töliq sinov qolgan. Ilovalar böyiça istisnolar hali yöq.
- [macOS manba arxivi](../target/yangi-klaviyatura-macos-source.tar.gz) — örnatuvçi emas. Windows’da 10 ta mantiq testi va Apple Silicon uçun Rust tekşiruvi ötdi. Manba va 5 ma’lumot fayli mos. Mac agenti mcp_servers.backlog konfiguratsiyasida töxtagan. Arxivni Mac’da oçib, yangi-macos katalogida bash build.sh orqali native sinov va paket yiğiş kerak. AppKit, Accessibility va .pkg tasdiqlanmagan.

[Uçala faylning SHA-256 qiymatlari](../target/preview-SHA256SUMS.txt) qayta soliştirildi. Quyidagi qaydlar vaqt tartibida, eski paketlar oraliq natijalardir.


Foydalanuvçi avval Windows’ni yakunlaşni, macOS va Linux talqinlarini ham ertalabga tayyorlaşni söradi. Ishni faqat reja bilan çeklamang. Har safar haqiqiy kodni tekşiring. docs/*-overnight.md va shu fayldagi natijalarni yangilang. Oldindan 77 ta özgarish bor edi, ularni asrang. Public release, push, signing va tizim ruxsatlarini özgartiriş topshirilmagan.

## Avvalgi kelishuvlar
- Windows Desktop Preview 0.1.24. Slint Software, TSF va Windows tilini örnatiş şart emas. Bitta daemon. Eski TSF alohida paket.
- Ctrl+Alt+Y quvvat, Ctrl+Alt+L eski/yangi alifbo. Mac’da Option. Holat saqlanadi. Olti tray yuzçasi ö nuqtalari, ğ yoyi, ş dumi, eski alifboda bitta tutuq. Tizim bildirişnomasi örniga qisqa ekran indikatori.
- Sozlamalarda har bir ilovani yoqiş/öçiriş, avtoişga tuşiriş, model, takliflar, indikator. Yangilanişlar avval qölda. Avtomatik yangilaş keyingi reja.
- Mahalliy mmap luğat va model, sh/ch faqat luğat qarori bilan. ozbek, O'ZBEKI, toshken, ozar. Ikkala alifboda birinçi harfdan 5 ta körinadigan taklif, ↑↓ bilan davomi, Tab qabul, Enter faqat tanlovdan söng, Esc bekor. Kursor oldida yoki xavfsiz tasma. Parol va noma’lum maydonda matnni qayta işlamang. Fokus almaşganda eski matnni almashtirmang.
- Birinçi söz v2, installer/windows/first-word-v2.prototype.html. Ovoz va animatsiya, alifbo, bitta standart input, asosiy autocomplete, sozlamalar, tray. Heç qanday alohida demo engine yöq. Windows hotkey va tray tanlovlari mos bölsin. Yangi özbek yozuvi.
- 0.1.24 örnatilgan. Quvvat öçirilgan, uni saqlang. Windows.UI.Core.CoreWindow fokusda qolib interaktiv test ötmagan. Qulflangan ekranni oçmang. Sinovlar faqat alohida sinov maydonida, çegaralangan vaqtda. docs/windows-test-plan.md, AGENTS.md va CONTRIBUTING.md ni tekşiring.
- MacBook Air bog‘langan, agent failed to load configuration: url is not supported for stdio in mcp_servers.backlog. Begona global sozlamalarni buzmaslik. Mahalliy aarch64-apple-darwin va Linux targetlari bor. Cross-check, native test va installer alohida natijalar. Windows, Linux, macOS mahalliy agentlariga alohida platforma fayllari ajratilgan.
- Har platforma uçun haqiqiy build, test, paket, cheklov va fayl manzilini yozing. Haqiqiy natijani taxmindan ajrating. Ishni ertalab 09:30 JST dan keyin avtomatik davom ettirmang.

## 23:17 JST
Mac mahalliy agent 8 test, Apple Silicon cargo check va Clippy muvaffaqiyatli deb qayd etdi. Paket sinovini staging ichidagi bajariladigan fayldan --data bermasdan işga tuşiradigan qildim. Windows hostida Test.app/Contents/MacOS orqali Resources/data avtomatik topildi, 1 152 775 söz va Ğişt özbekça tasdiqlandi. Git Bash -n ötdi. Native AppKit, .pkg va ruxsatlar hali tasdiqlanmagan.
Linux QEMU 9/9. Agent ELF SHA-256 tasdiqlandi. target/linux-overnight/yangi-klaviyatura-linux-x86_64-preview.tar.gz va .sha256 yaratildi. Arxivdagi 9 fayl qayta öqib soliştirildi. GTK sessiyasi, .deb, örnatiş va real klaviatura tekşirilmagan. Manba özgarishidan söng paketni qayta quring.
23:19 JST Windows 0.1.25 installer SHA-256 4D322A876C204E4B9CFCC2BA47682B84C5EE04E361F5656FB9B8A1AFEB160CCC qayta tekşirildi. Faol versiya 0.1.24. 19 test debug/release, 6 interaktiv qolgan. docs/windows-overnight.md ga qarang.
Linux panel.py endi 20 natijadan tanlangan 5 talik guruhni körsatadi. 210 kombinatsiya ötdi. Linux ELF panel.py ni embed qiladi, 01:45 da albatta qayta yiğib arxivni yangilang.

## 00:09 JST · Windows 0.1.26
Tuzatiş va ajratgiç bitta SendInput paketida. Yuborişdan oldin fokus va ruxsat qayta tekşiriladi. Qisman qabul qilinganda tugma takrorlanmaydi, xato holati belgilanadi. Qisman kirgan matnni avtomatik qaytarmaydi. UTF-16 juftliklari saqlanadi.
Release 21 test ötdi, 6 interaktiv sinov ötkazilmadi. Clippy va haqiqiy model bilan 3 sifat testi ötdi. scripts/verify-desktop.py target/desktop/Yangi-Klaviyatura-Desktop-Preview-0.1.26.exe target/night-unp/innounp.exe orqali örnatmasdan 6 fayl SHA-256 soliştirildi. Paketdagi exe alohida katalogda --data bermasdan 71/71 misolni öt­kazdi. Installer SHA-256 7618991639bb7e173a6d1b8f3e12ac7cef848b4c3e82f737cbf743953041c31f. Kompyuterda 0.1.24 qoldi. Haqiqiy örnatiş, fokus, tez yozuv va maxfiy maydon sinovi keyingi bosqiçga qoldi.

## 01:48 JST · Linux x86_64
Tab yoki ↑/↓ dan keyin Enter taklifni böş joy bilan qabul qiladi. Fokus tekşiruvi uzilsa, faqat mos fokus raqami kelganda tiklanadi. X11 da AT-SPI harf koordinatalari bilan joylaş, joy yetmasa tepaga ötiş qoşildi. Wayland da joyni kompozitor tanlaydi.
QEMU Linux debug va release 11/11 (release 3,68 s). Haqiqiy suggestions.bin bilan o, ozb, o'zb, o‘zb ikkala yozuvda tekşirildi. Model va 1 152 775 sözli luğat bilan Özbek ğişt şahar çoy ötdi. GTK joylaş hisobi 4 sun’iy holatda ötdi. Grafik sessiya, fizik klaviatura, systemd va .deb örnatilişi sinalmadi.
target/linux-overnight/yangi-klaviyatura-linux-x86_64-preview.tar.gz qayta yiğildi, arxiv fayllari manbalar bilan soliştirildi. SHA-256 8133d4e9a9b44ccb49f99d3329dcc668cb29dbba43a5ba892a38f2b183cae294. Naşr qilinmadi.

## 03:21 JST · macOS
20 ta taklifdan 5 tasi bir vaqtda körinadi. ↑↓ orqali keyingi sahifaga ötiş, Tab yoki tanlovdan söng Enter bilan söz va böş joy kiritiş qoşildi. Windows hostida YANGI_KLAVIYATURA_DATA=target/desktop/data bilan cargo test --locked -p yangi-klaviyatura-macos -- --include-ignored 10/10 ötdi. Haqiqiy suggestions.bin ikkala yozuvda ozb va o uçun tekşirildi. Apple Silicon cargo check --tests va Clippy ötdi.
MacBook Air T3 orqali körindi, ammo Codex ishga tuşmadi (failed to load configuration: url is not supported for stdio in mcp_servers.backlog). Global sozlamalar özgartirilmadi, Mac’ga fayl yuborilmadi. Native AppKit, ruxsatlar va .pkg tekşirilmadi.

## 05:03 JST · Platformalar integratsiyasi
Windows, macOS va Linux endi daemon-common/src/completion.rs dan foydalanadi. Taklif testi ham umumiy modulga köçdi. macOS model yoqilganda fokus özgarib, oldingi o bilan yangi a birlaşib oa bölganini testda takrorladim. reset_word joriy söz va qoidalarni tozalaydi. Fokus va taqiqlangan maydondan qaytiş testi ötdi.
Windows hostida core 9, engine 49, haqiqiy model sifati 3, daemon-common 23, Linux 9, macOS 10, Windows release 21 test ötdi. 6 interaktiv Windows testi ötkazilmadi. protected_edit_styles ötdi. Linux AT-SPI 41 sun’iy holat ötdi. Apple Silicon va Linux GNU cargo check --tests ötdi. QEMU Linux musl release 10/10, haqiqiy model bilan Özbek ğişt şahar çoy. Native Mac, grafik Linux va jonli parol maydonlari sinalmadi. Windows installer qayta yiğilmadi.
Yangilangan Linux arxivi SHA-256 eca44f8f635a5aa1d904395bf2a84402074227b4facba06bfe93330f7749b757  yangi-klaviyatura-linux-x86_64-preview.tar.gz

## 06:44 JST · Windows Desktop Preview 0.1.27
Taniştiruv ovozi, animatsiyasi va körilganlik belgisi umumiy faylda saqlanadi. Fayl yöqolsa qayta yaratiladi. 8 ta sozlamaning 256 kombinatsiyasi vaqtinça faylda tekşirildi. Release 22 test ötdi, 6 interaktiv test ötkazilmadi. Clippy toza. scripts/stress-desktop.py bilan 12 davra × 5 test 10,36 soniyada ötdi (30 soniya çegara). Slint tasvirlari 100–200% miqyosda, sozlamalar, himoyalangan maydon uslublari va takliflar tekşirildi. Bu uzoq muddatli xotira yoki jonli klaviatura sinovi emas.
target/desktop/Yangi-Klaviyatura-Desktop-Preview-0.1.27.exe SHA-256 2e96956fa2d9512715fb53eeb0b066cd53bcc8e4b2010f739935402e1ac07356. scripts/verify-desktop.py orqali paketdan 6 fayl soliştirildi va 71/71 misol ötdi. Ekran qulflangan. Jonli UX, ovoz, örnatiş va yangilaş sinalmadi. Örnatilgan nusxa va quvvat holati özgarmadi.

## 08:02 JST · Yakuniy paketlar
Windows 0.1.27 release 22 ötdi, 6 interaktiv sinov qolgan. Installer 6 fayli joriy yiğilmaga mos, alohida katalogda 71/71. Model sifati 3/3. Umumiy modul 23, Linux 9, Mac 10 test Windows hostida ötdi.
Linux musl release QEMU 10/10 va haqiqiy model ötdi. Örnatuvçi binarni atomik almaştiradi, systemd xizmatini yangilaşdan söng qayta başlaydi. Git Bash vaqtinça katalogida fayllarni ikki bor joylaş va soliştiriş ötdi. sync ruxsat xatosi sabab faqat sinov nusxasida u ötkazib yuborildi. GTK, udev, systemd va fizik qurilma amalda sinalmadi.
Mac menyusiga Çiqiş qoşildi. Ikkala launchd sozlamasi muvaffaqiyatli çiqişdan söng qayta oçmaydi. Plist sintaksisi va Apple Silicon cargo check --tests ötdi. Mac agentining avvalgi backlog konfiguratsiya xatosi yeçilmagan. Mac arxivi manba, luğat, model va bash build.sh dan iborat. AppKit va .pkg native yiğilmadi. Nashr va örnatiş qilinmadi.
target/preview-SHA256SUMS.txt faylidagi yöllar target/ ga nisbatan berilgan.

2e96956fa2d9512715fb53eeb0b066cd53bcc8e4b2010f739935402e1ac07356  desktop/Yangi-Klaviyatura-Desktop-Preview-0.1.27.exe
b7145ade1b73bbc77ea9df8a0015f1158175919c56717541f5f084b29d4f43d7  linux-overnight/yangi-klaviyatura-linux-x86_64-preview.tar.gz
7a94fd801c36f04bc860871fe746d1524048abef856105576d524a900b01456b  yangi-klaviyatura-macos-source.tar.gz
