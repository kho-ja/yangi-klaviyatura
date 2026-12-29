# Linux o'rnatish (`evdev` + `uinput`, Wayland va X11)

Linux daemon to'g'ridan-to'g'ri kernel `evdev` + `uinput` darajasida ishlaydi — shuning uchun **Wayland** (GNOME, KDE, Sway, Hyprland) va **X11** da bir xil ishlaydi.

Tayyor `.deb` va `.tar.gz` paketlari uchun x86-64 protsessor va glibc 2.35 yoki undan yangi versiya kerak. Versiyani `getconf GNU_LIBC_VERSION` orqali tekshiring.

## Tezkor o'rnatish

### 1. Bir qatorli o'rnatuvchi (`get.sh`)

```bash
curl -fsSL https://raw.githubusercontent.com/kho-ja/yangi-klaviyatura/main/scripts/get.sh | bash
```

Debian/Ubuntu tizimlarida avtomatik `.deb` paketini, boshqa x86_64 distributivlarda esa `.tar.gz` arxivini yuklab o'rnatadi.

### 2. `.deb` paketi orqali (Debian / Ubuntu)

```bash
sudo apt install ./yangi-klaviyatura_0.6.0_amd64.deb
```

`.deb` paketi `/usr/bin/yangi-klaviyatura-linux`, `/usr/share/yangi-klaviyatura/data/` (`model.bin` yoki `model.ykmm`, `suggestions.bin`, `lexicon.bin`), `/usr/share/yangi-klaviyatura/assets/` (tray ikonkalari va `intro.wav`/`tap.wav`), `/usr/share/applications/yangi-klaviyatura.desktop`, `udev` qoidasi va `systemd --user` xizmatini o'rnatadi.

Agar `input` guruhiga endi qo‘shilgan bo‘lsangiz, tizimdan chiqing va qayta kiring. Xizmat holatini `systemctl --user status yangi-klaviyatura.service` bilan tekshiring.

### 3. Arxivdan o‘rnatish (x86_64)

[GitHub Releases](https://github.com/kho-ja/yangi-klaviyatura/releases/latest) sahifasidan arxivni yuklab oling. Fayl turgan papkada quyidagi buyruqlarni bajaring.

```bash
tar xzf yangi-klaviyatura-0.6.0-linux-x86_64.tar.gz
bash yangi-klaviyatura-0.6.0-linux-x86_64/install-linux.sh
```

### 4. Manba koddan o‘rnatish

```bash
bash scripts/install-linux.sh
```

Skript:
1. `yangi-klaviyatura-linux` ni release rejimda yig'adi va `~/.local/bin/` ga atomik tarzda o'rnatadi;
2. `YANGI_KLAVIYATURA_DATA` (yoki `target/release/data/`) dan model va lug'atni olib, kerak bo'lsa `model.ykmm` va `suggestions.bin` fayllarini yig'ib `~/.local/share/yangi-klaviyatura/data/` ga joylashtiradi;
3. Tray ikonkalari va tovush fayllarini (`intro.wav`, `tap.wav`) `~/.local/share/yangi-klaviyatura/assets/` ga, ishga tushirish yorlig'ini `~/.local/share/applications/yangi-klaviyatura.desktop` ga o'rnatadi;
4. `--selftest` orqali model va konvertatsiyani tekshiradi;
5. `/etc/udev/rules.d/99-yangi-klaviyatura.rules` qoidasini o'rnatadi, foydalanuvchini `input` guruhiga qo'shadi (bir martalik `sudo`) va `systemd --user` xizmatini (`yangi-klaviyatura.service`) yoqadi.

> **Eslatma:** Agar foydalanuvchi `input` guruhiga yangi qo'shilgan bo'lsa, guruh kuchga kirishi uchun bir marta tizimdan chiqib qayta kiring (log out / log in).

## Talablar (Prerequisites)

- **GTK3 va AT-SPI** (tray kartasi, sozlamalar, tanishtiruv, takliflar oynasi va parol maydoni himoyasi uchun):
  - Debian / Ubuntu: `sudo apt install python3-gi python3-gi-cairo gir1.2-gtk-3.0 gir1.2-atspi-2.0 at-spi2-core`
  - Fedora: `sudo dnf install python3-gobject gtk3 at-spi2-core`
  - Arch: `sudo pacman -S python-gobject gtk3 at-spi2-core`
- **Ovoz (ixtiyoriy, tanishtiruv va tugma tovushlari uchun):** `pipewire-bin` (`pw-play`), `pulseaudio-utils` (`paplay`) yoki `alsa-utils` (`aplay`).
- **GNOME foydalanuvchilari uchun eslatma:** GNOME Shell standart holatda tizim tray ikonkasini ko'rsatmaydi. Tray ikonkasini ko'rish uchun **AppIndicator and KStatusNotifierItem Support** kengaytmasini yoqing (`sudo apt install gnome-shell-extension-appindicator`).

## Tugmalar va imkoniyatlar

- **Yoqish / o'chirish:** `Ctrl + Alt + Y`
- **Yangi alifbo / eski yozuvni almashtirish:** `Ctrl + Alt + L`
- **Avtomatik konvertatsiya:** `o'` → `ö`, `g'` → `ğ`, `sh` → `ş`, `ch` → `ç` (model va lug‘at so‘z chegarasida tutuq belgisiz yozilgan so‘zlarni ham tekshiradi)
- **So'z takliflari:** `↑` / `↓` (tanlash), `Tab` (1-taklifni qabul qilish), `Enter` (tanlangan taklifni qabul qilish), `Esc` (yopish), sichqoncha bilan bosib tanlash. Kursor koordinatasi mavjud bo'lmagan ilovalarda pastki-markaziy gorizontal qator (`strip`) ko'rsatiladi.
- **Ortga qaytarish (Undo):** `Backspace`
- **Tray kartasi (popover):** Tray ikonkasini bosganda ochiladigan 6 holatli ikonka va menyu kartasi (`Klaviatura`, `Söz takliflari`, `Sozlamalar`, `Çiqiş`).
- **5 bo'limli Sozlamalar oynasi:** `Umumiy`, `Yoziş`, `Ilovalar` (ilova bo'yicha istisnolar), `Maxfiylik`, `Haqida` (`Taniştiruvni qayta oçiş ›`).
- **Tanishtiruv (Welcome):** Birinchi ishga tushganda avtomatik ochiladi, `Haqida` bo'limidan istalgan payt qayta ochish mumkin.
- **Ekran indikatori (Mode OSD):** Rejim o'zgarganda 800 ms davomida ko'rinadigan yumaloq holat belgisi.
- **Sozlamalar fayli:** `~/.config/yangi-klaviyatura/settings.txt`
- **Ma'lumot fayllari:** `model.bin` yoki `model.ykmm` (mmap model) va `suggestions.bin` (tezkor takliflar indeksi) `~/.local/share/yangi-klaviyatura/data/` (yoki `/usr/share/yangi-klaviyatura/data/`) ichida saqlanadi.
- **Xizmat holati:** `systemctl --user status yangi-klaviyatura.service`

## Sinash va tekshirish (macOS va Linux)

Barcha testlarni bitta buyruq bilan ishga tushirish:

```bash
./scripts/test-linux.sh
```

Foydali bayroqlar:
- `./scripts/test-linux.sh --snapshots-only` — barcha Linux UI oynalarining (tray, 5 ta sozlama bo'limi, 5 ta tanishtiruv sahifasi, vertikal va gorizontal takliflar) PNG tasvirlarini `target/linux-ui-snapshots/` papkasiga tez yaratadi va tekshiradi.
- `./scripts/test-linux.sh --docker` — Ubuntu/Rust Docker konteynerida `target_os = "linux"` (`evdev`/`uinput`/`panel.rs`) kompilyatsiyasi, to'liq `cargo test` va `xvfb-run` ostida haqiqiy GTK3 `panel.py` smoke-testini bajaradi.

Alohida CLI tekshiruvlari (`udev` talab qilmaydi):

```bash
cargo run --release -p yangi-klaviyatura-linux -- --selftest "G'isht o'zbekcha "
cargo run -p yangi-klaviyatura-linux -- --simulate "g ' i s h t Space"
```

## O'chirish

```bash
bash scripts/uninstall-linux.sh
```
