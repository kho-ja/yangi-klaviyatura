# Linux’da örnatiş

Tayyor paketlar **x86-64**, **glibc 2.35** yoki undan yangi versiya hamda **systemd** uçun. Wayland va X11 qöllab-quvvatlanadi. Versiyani `getconf GNU_LIBC_VERSION` bilan tekşiring.

Quyidagi usullardan bittasini tanlang. Klaviatura tugmalarni öqiş uçun `input` guruhidan, matn kiritiş uçun `/dev/uinput` qurilmasidan foydalanadi. Faqat işonçli foydalanuvçini bu guruhga qöşing.

## Ubuntu, Debian va Mint

[Deb paketini](https://github.com/kho-ja/yangi-klaviyatura/releases/download/v0.6.0/yangi-klaviyatura_0.6.0_amd64.deb) va [SHA-256 faylini](https://github.com/kho-ja/yangi-klaviyatura/releases/download/v0.6.0/yangi-klaviyatura_0.6.0_amd64.deb.sha256.txt) bir papkaga yuklab oling. Öşa papkada terminalni oçing.

```bash
sha256sum -c yangi-klaviyatura_0.6.0_amd64.deb.sha256.txt &&
  sudo apt install ./yangi-klaviyatura_0.6.0_amd64.deb
```

## Boşqa distributivlar

GTK 3, Python, PyGObject va AT-SPI kerak. Fedora’da `sudo dnf install python3-gobject gtk3 at-spi2-core`, Arch’da `sudo pacman -S python-gobject gtk3 at-spi2-core` buyruğini bajaring.

[Arxivni](https://github.com/kho-ja/yangi-klaviyatura/releases/download/v0.6.0/yangi-klaviyatura-0.6.0-linux-x86_64.tar.gz) va [SHA-256 faylini](https://github.com/kho-ja/yangi-klaviyatura/releases/download/v0.6.0/yangi-klaviyatura-0.6.0-linux-x86_64.tar.gz.sha256.txt) bir papkaga yuklab oling. Öşa papkada quyidagi buyruqlarni bajaring.

```bash
sha256sum -c yangi-klaviyatura-0.6.0-linux-x86_64.tar.gz.sha256.txt &&
  tar xzf yangi-klaviyatura-0.6.0-linux-x86_64.tar.gz &&
  bash yangi-klaviyatura-0.6.0-linux-x86_64/install-linux.sh
```

## Skript orqali örnatiş

Qölda örnatgan bölsangiz, bu bosqiçni ötkazib yuboring. [get.sh](../scripts/get.sh) sönggi versiyani yuklaydi va örnatişdan oldin SHA-256 qiymatini tekşiradi. Skriptni oddiy foydalanuvçi sifatida işga tuşiring.

```bash
curl -fsSL https://raw.githubusercontent.com/kho-ja/yangi-klaviyatura/main/scripts/get.sh -o get.sh && bash get.sh
```

Skript APT va dpkg mavjud bölsa `.deb` paketini, aks holda arxivni tanlaydi. Arxiv uçun yuqoridagi kutubxonalarni avval örnating.

## Birinçi marta işga tuşiriş

1. `input` guruhiga qöşilganingizdan söng tizimdan çiqib, qayta kiring.
2. `systemctl --user status yangi-klaviyatura.service` natijasida `active (running)` yozuvini tekşiring. Xizmat öçirilgan bölsa, `systemctl --user enable --now yangi-klaviyatura.service` buyruğini bajaring.
3. Matn muharririda `ozbekcha` deb yozib, böş joy qoldiring. **özbekça** hosil bölişi kerak.

`Ctrl + Alt + Y` klaviaturani yoqadi yoki öçiradi. `Ctrl + Alt + L` yozuvni almaştiradi. GNOME’da [menyu belgisi](identity.md) körinmasa, **AppIndicator and KStatusNotifierItem Support** kengaytmasini yoqing.

## Manba kodidan örnatiş va sinaş

Rust kerak. Debian va Ubuntu’da `sudo apt install python3-gi python3-gi-cairo gir1.2-gtk-3.0 gir1.2-atspi-2.0 at-spi2-core` buyruğini bajaring. Söng loyiha papkasida `bash scripts/install-linux.sh` ni işga tuşiring.

```bash
cargo run --release -p yangi-klaviyatura-linux -- --selftest "G'isht o'zbekcha "
cargo run -p yangi-klaviyatura-linux -- --simulate "g ' i s h t Space"
```

[Sinov skripti](../scripts/test-linux.sh) uçun `--snapshots-only` oyna tasvirlarini tekşiradi, `--docker` esa Linux sinovlarini konteynerda bajaradi.

## Öçiriş

- **Deb paketi** uçun `sudo apt remove yangi-klaviyatura` buyruğini bajaring.
- **Arxiv** içida `bash uninstall-linux.sh`, manba kodidan örnatgan bölsangiz, loyiha papkasida `bash scripts/uninstall-linux.sh` buyruğini bajaring. [Skript](../scripts/uninstall-linux.sh) foydalanuvçi sozlamalari va luğatni ham öçiradi.
