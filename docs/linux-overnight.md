# Linux Desktop sinovi · 2026-12-24

Windows Desktop 0.1.24 xatti-harakatlari mezon sifatida olindi. Linux krati versiyasi 0.2.0 bo'lib qoldi. Grafik sessiyadagi sinov hali o'tkazilmadi.

## Amalga oshirilgan ishlar

- Mavjud evdev/uinput yo'li Ctrl+Alt+Y bilan quvvatni, Ctrl+Alt+L bilan yozuvni mustaqil almashtiradi. Chap Alt ishlatiladi. AltGr, Shift, Super va takroriy bosishlar bu buyruqlarni chaqirmaydi. Grab muvaffaqiyatsiz bo'lgan qurilma ikkinchi marta uzatilmaydi.
- Eski yozuvda oddiy belgilar o'zgarishsiz o'tadi. Yangi yozuvda umumiy daemon va engine ishlaydi. Ikkala rejim ham daemon-common/src/completion.rs modulidan foydalanadi. Mmap lug'ati suggestions.bin ni, u yo'q bo'lsa lexicon.bin ni ishlatadi. Model uchun umumiy Linux yuklovchisi model.bin ni o'qiydi.
- GTK 3 oynasi beshtagacha taklifni ko'rsatadi. Oyna ko'rsatilganini tasdiqlagach ↑ va ↓ tanlaydi, Tab yoki tanlovdan keyingi Enter so'zni almashtirib, bo'sh joy qo'shadi, Esc yopadi. Shift+Tab ilovaga o'tadi. Tray va «Birinçi söz» oynasi quvvat, yozuv, taklif va modelni boshqaradi. Tanlovlar va tanishuv yakuni XDG_CONFIG_HOME/yangi-klaviyatura/desktop-linux.conf da saqlanadi. Standart katalog ~/.config.
- AT-SPI faqat fokusdagi, ko'rinadigan va tahrirlanadigan TEXT, ENTRY yoki PARAGRAPH obyektlariga ruxsat beradi. Parol roli va noma'lum maydonlar bundan tashqarida. Fokus almashsa yoki 350 ms davomida tasdiq kelmasa, so'z tozalanadi. GTK jarayoni xususiy Unix soketida holat va tayyor takliflarni oladi. Maydon matni o'qilmaydi. Linux debug rejimida tugmalar yozib borilmaydi.
- /usr/bin/python3, python3-gi, gir1.2-gtk-3.0, gir1.2-atspi-2.0 va at-spi2-core kerak. Debian paketlash skripti build_suggestions ni ishga tushiradi. Tar o'rnatuvchisi GTK bog'liqliklarini tekshiradi va ma'lumot fayllarini vaqtinchalik katalogdan atomik almashtiradi. User service graphical-session.target bilan bog'landi.

## Tekshirilgan natijalar

Windows hostida WSL distributivi va ishlaydigan Docker CLI topilmadi. Alohida target/linux-overnight katalogi ishlatildi. Cargo.lock qo'lda o'zgartirilmadi.

- cargo check --locked -p yangi-klaviyatura-linux --target x86_64-unknown-linux-gnu --tests o'tdi.
- cargo clippy --locked --no-deps -p yangi-klaviyatura-linux --target x86_64-unknown-linux-gnu --tests -- -D warnings o'tdi.
- cargo test --locked -p yangi-klaviyatura-linux Windows'da 8/8 o'tdi.
- Birinchi musl link urinishida cc topilmadi. rustup orqali x86_64-unknown-linux-musl qo'shildi. Quyidagi sozlamalar bilan release va test ELF fayllari yig'ildi.

```sh
export CARGO_TARGET_DIR=target/linux-overnight
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_RUSTFLAGS='-C link-self-contained=yes'
cargo build --locked --release -p yangi-klaviyatura-linux --target x86_64-unknown-linux-musl
cargo test --locked -p yangi-klaviyatura-linux --target x86_64-unknown-linux-musl --no-run
```

- QEMU 11.2.0 arxivining SHA-512 qiymati mahalliy Scoop manifestiga mos keldi. QEMU TCG, Alpine v3.22 x86_64 netboot vmlinuz-virt, 512 MiB RAM va vaqtinchalik initramfs ishlatildi. Tarmoq, host disklari va jismoniy klaviatura ulanmagan. Linux ichida test ELF --test-threads=1 bilan **9/9 o'tdi**, chiqish kodi 0. Qo'shimcha Linux testi evdev kombinatsiyalari va takrorni tekshirdi.
- Linux release ELF --data /data --selftest "O'zbek g'isht shahar choy " bilan **Özbek ğişt şahar çoy** natijasini berdi. Model yuklandi, lexicon.bin 1 152 775 so'z va 0 suffix ko'rsatdi. Chiqish kodi 0. Release SHA-256 9be462ad39290080147521a23b6c160d0625a0e9d4dfc523ca71344e24b2b823.
- panel.py Python AST tekshiruvidan o'tdi. install-linux.sh va package-linux-deb.sh uchun bash -n o'tdi. git diff --check tegishli fayllarda xato topmadi.

## Qolgan ishlar

- QEMU mehmonida grafik sessiya bo'lmagan. GTK, AT-SPI hodisalari, tray, birinchi ishga tushish, qayta ishga tushganda sozlamalarni tiklash, systemd, .deb o'rnatish va jismoniy evdev/uinput zanjiri amalda tekshirilmadi. Hech qanday foydalanuvchi kiritishi yuborilmadi. Paket nashr qilinmadi.
- AT-SPI hodisalari kechikishi yoki ilova parol rolini noto'g'ri berishi mumkin. Fokus o'zgarmagan holda sichqoncha bilan kursor ko'chirilishi kuzatilmaydi. Xavfsizlik uchun bularni X11 va Wayland'da alohida sinash zarur. AT-SPI bermaydigan ilovalarda belgilar konvertatsiyasiz o'tadi. Global evdev ruxsati hali ham keng.
- GTK StatusIcon ayrim Wayland muhitlarida ko'rinmasligi mumkin. X11 da AT-SPI orqali kursor yoniga joylashga urinadi. Koordinata olinmasa yoki Wayland bo'lsa, markazga joylash so'raladi. Ilovalar bilan aniq joylashuv hali sinalmagan. Ilovaga xos istisnolar, Slint animatsiyalari va tovush yo'q. Jismoniy US tartibi va Ctrl+Shift+U qo'llovi zarur. Qurilma qayta ulanishi va bir nechta klaviatura bilan ishlash sinovdan o'tmagan.

