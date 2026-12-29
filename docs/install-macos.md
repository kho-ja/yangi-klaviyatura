# macOS’da örnatiş

**Apple Silicon** uçun [v0.6.0 paketini](https://github.com/kho-ja/yangi-klaviyatura/releases/download/v0.6.0/Yangi-Ozbek-Klaviaturasi-0.6.0-macos-aarch64.pkg) va [SHA-256 faylini](https://github.com/kho-ja/yangi-klaviyatura/releases/download/v0.6.0/Yangi-Ozbek-Klaviaturasi-0.6.0-macos-aarch64.pkg.sha256.txt) bir papkaga yuklab oling. Intel Mac uçun quyidagi manba kodidan örnatiş usulini tanlang.

1. Terminalda fayllar saqlangan papkani oçing va `shasum -a 256 -c Yangi-Ozbek-Klaviaturasi-0.6.0-macos-aarch64.pkg.sha256.txt` buyruğini bajaring. Natija `OK` bölmasa, paketni oçmang.
2. `.pkg` faylini ikki marta bosing. Paket Apple notarizatsiyasidan ötmagan. Agar macOS uni tössa, faqat manbaga işonsangiz **System Settings → Privacy & Security → Open Anyway** ni tanlang.
3. **Continue → Install** ni bosing. Ilova `/Applications` papkasiga örnatiladi.

## Klaviaturaga ruxsat beriş

**System Settings → Privacy & Security → Accessibility** bölimida **Yangi O'zbek Klaviaturasi** ni yoqing. Röyxatda körinmasa, **+** ni bosib, ilovani **Applications** papkasidan tanlang. macOS **Input Monitoring** ruxsatini ham sörasa, uni şu ilova uçun yoqing.

Ilova ruxsatni avtomatik tekşiradi. [Menyu belgisi](identity.md) hali ham ruxsat sörasa, Finder’da işlayotgan nusxani tekşiring. `/Applications` va `~/Applications` içida bir xil nomli ikki nusxa bölişi mumkin. Faqat bittasini işga tuşiring.

TextEdit’da `ozbekcha` deb yozib, böş joy qoldiring. **özbekça** hosil bölişi kerak. `Ctrl + Option + Y` klaviaturani yoqadi yoki öçiradi. `Ctrl + Option + L` yozuvni almaştiradi.

## Skript orqali örnatiş

Qölda örnatgan bölsangiz, bu bosqiçni ötkazib yuboring. [get.sh](../scripts/get.sh) sönggi versiyani yuklaydi va örnatişdan oldin SHA-256 qiymatini tekşiradi. Skriptni oddiy foydalanuvçi sifatida işga tuşiring.

```bash
curl -fsSL https://raw.githubusercontent.com/kho-ja/yangi-klaviyatura/main/scripts/get.sh -o get.sh && bash get.sh
```

Skript `.pkg` paketini örnatiş uçun administrator parolini söraydi. Söng yuqoridagi ruxsatni bering.

## Manba kodidan örnatiş

Rust va Xcode Command Line Tools kerak. Loyiha papkasida `bash scripts/install-macos.sh` buyruğini bajaring. Ilova `~/Applications/Yangi O'zbek Klaviaturasi.app` manziliga örnatiladi va LaunchAgent orqali işga tuşadi.

```bash
cargo run --release -p yangi-klaviyatura-macos -- --selftest "men ozbekistonda yashayman"
```

Yozuv sozlamalari `~/Library/Application Support/YangiKlaviyatura/settings.txt` faylida, menyu sozlamalari `uz.yangi-klaviyatura` domenida saqlanadi. Skript orqali örnatilgan ilova jurnallari `~/Library/Logs/YangiKlaviyatura/` papkasida.

## Öçiriş

[Öçiriş skripti](../scripts/uninstall-macos.sh) **ikkala papkadagi nusxalarni**, işga tuşiriş yozuvlarini, mahalliy ma’lumotlar va jurnallarni öçiradi. Kerakli fayllardan avval nusxa oling. Loyiha papkasida `bash scripts/uninstall-macos.sh` buyruğini bajaring. Tizim fayllarini ham öçiriş uçun `sudo bash scripts/uninstall-macos.sh` dan foydalaning.
