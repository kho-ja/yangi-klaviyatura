# macOS o'rnatish (`CGEventTap`)

macOS daemon `CGEventTap` orqali tizim bo'ylab ishlaydi (Safari, Chrome, Telegram, Notes, VS Code va boshqa ilovalarda).

## O'rnatish

### 1-usul: 1 qatorli buyruq (Apple Silicon)

```bash
curl -fsSL https://raw.githubusercontent.com/kho-ja/yangi-klaviyatura/main/scripts/get.sh | bash
```

Bu buyruq `.pkg` paketini `/Applications` papkasiga o‘rnatadi va administrator parolini so‘raydi. Quyidagi usullardan faqat bittasini tanlang.

### 2-usul: `.pkg` o'rnatgich (brauzerdan, Apple Silicon)

1. [GitHub Releases](https://github.com/kho-ja/yangi-klaviyatura/releases/latest) dan `Yangi-Ozbek-Klaviaturasi-<versiya>-macos-aarch64.pkg` faylini yuklab oling va ikki marta bosing.
2. Agar macOS Gatekeeper *"Apple could not verify…"* oynasini chiqarsa:
   - **Done** bosing *(Move to Trash ni bosmang!)*
   - **System Settings → Privacy & Security** → pastroq tushing → **Open Anyway** tugmasini bosing.
3. **Continue → Install** bosing.

### 3-usul: Repodan build qilish (Apple Silicon va Intel Mac uchun)

```bash
bash scripts/install-macos.sh
```

Bu buyruq ilovani `~/Applications/Yangi O'zbek Klaviaturasi.app` ga o'rnatadi va `~/Library/LaunchAgents/uz.yangi-klaviyatura.user.plist` orqali ishga tushiradi.

## Bir martalik ruxsatlar (Accessibility va Input Monitoring)

O'rnatilgach macOS xavfsizlik qoidasiga ko'ra quyidagi ruxsatlarni yoqing:

1. **Accessibility (majburiy):**
   **System Settings → Privacy & Security → Accessibility**
   - **`Yangi O'zbek Klaviaturasi`** ni **ON** qiling.
   - Ro'yxatda yo'q bo'lsa **`+`** bosib **Applications** (yoki `~/Applications`) papkasidan **`Yangi O'zbek Klaviaturasi`** ni tanlang.
2. **Input Monitoring (agar ro'yxatda ko'rinsa):**
   **System Settings → Privacy & Security → Input Monitoring**
   - **`Yangi O'zbek Klaviaturasi`** ko'rinsa, uni ham **ON** qiling.

Ilova ruxsatni avtomatik qayta tekshiradi. Belgi hali ham ruxsat so‘rasa, Finder’da aynan ishlayotgan nusxani toping. Paket orqali o‘rnatilgan ilova `/Applications` ichida, foydalanuvchi uchun o‘rnatilgani esa `~/Applications` ichida bo‘ladi.

## Foydalanish va tugma birikmalari

- **Yoqib-o'chirish:** `Ctrl + Option + Y`
- **Yangi alifbo / eski yozuvni almashtirish:** `Ctrl + Option + L`
- **Darhol qoidalar:** `o'` → `ö`, `g'` → `ğ`
- **So'z chegarasida (probel/Enter/Tab):** `ozbekcha ` → `özbekça `, `o'clock ` → `o'clock `
- **Ortga qaytarish (Undo):** probeldan keyin `Backspace`

## Menu bar holatlari va interfeys

Menu bar'dagi belgi klaviaturaning joriy holatini ko'rsatadi:
- **Faol (yangi alifbo)** — konvertatsiya yangi o'zbek alifbosiga (`ö`, `ğ`, `ş`, `ç`) ishlayapti.
- **Faol (eski yozuv)** — konvertatsiya eski yozuv (`o'`, `g'`, `sh`, `ch`) rejimida ishlayapti (`Ctrl + Option + L`).
- **O'chirilgan** — klaviatura vaqtincha o'chirilgan (`Ctrl + Option + Y`).
- **Istisno qilingan** — joriy faol ilova istisnolar ro'yxatida (konvertatsiya avtomatik to'xtatilgan).
- **Mavjud emas (Unavailable)** — Accessibility ruxsati berilmagan yoki model/lug'at yuklanmagan.
- **Xatolik (Error)** — `CGEventTap` ishga tushmadi yoki matn kiritishda xatolik yuz berdi.

Menu bar menyusi orqali quyidagi oynalar va funksiyalar mavjud:
- **Sozlamalar** — 5 bo'limli oyna:
  - *Umumiy*: klaviaturani yoqib-o'chirish, tizim bilan birga ishga tushirish, ekran indikatori (OSD).
  - *Yoziş*: aqlli model, so'z takliflari, katta harf (`auto_capitalize`), zaxira `Shift+` tugmalari.
  - *Ilovalar*: konvertatsiya o'chiriladigan istisno ilovalar ro'yxati.
  - *Maxfiylik*: parol maydonlaridan avtomatik himoya va mahalliy (oflayn) ishlash ma'lumoti.
  - *Haqida* bo‘limidan tanishtiruvni qayta ochishingiz mumkin.
- **Ekran indikatori (OSD)** — rejim o'zgarganda (`Ctrl + Option + Y`, `Ctrl + Option + L` yoki istisno) kursor/karetka yonida qisqa xabar ko'rsatadi.
- **So'z takliflari (Suggestions)** — yozish jarayonida lug'at asosida so'z variantlarini taklif qiladi (birinchi taklif uchun `Tab`, boshqasini tanlash uchun ↑/↓ va tasdiqlash uchun `Enter`).
- **Ilova istisnolari** — joriy ilovani menu bar'dan bir bosishda istisnolar ro'yxatiga qo'shish yoki olib tashlash mumkin.

## Sozlamalar va loglar qayerda saqlanadi

macOS da sozlamalar ikki joyda saqlanadi:
- **UI sozlamalari, istisnolar, OSD va tanishtiruv holati:** `NSUserDefaults` (`uz.yangi-klaviyatura` domeni).
- **Yozish sozlamalari (`auto_capitalize` va zaxira `Shift+` tugmalari):** `~/Library/Application Support/YangiKlaviyatura/settings.txt`.
- **Loglar (`scripts/install-macos.sh` orqali o'rnatilganda):** `~/Library/Logs/YangiKlaviyatura/daemon.{log,err}`.

## Terminalda sinash (Accessibility'siz)

```bash
cargo run --release -p yangi-klaviyatura-macos -- --selftest "men ozbekistonda yashayman"
```

## O'chirish

Foydalanuvchi o'rnatishi (`scripts/install-macos.sh`) uchun:

```bash
bash scripts/uninstall-macos.sh
```

Agar `.pkg` orqali `/Applications` ga o'rnatilgan bo'lsa, tizim fayllarini ham tozalash uchun `sudo` bilan ishga tushiring:

```bash
sudo bash scripts/uninstall-macos.sh
```

Skript foydalanuvchi va tizim LaunchAgent'larini to'xtatib o'chiradi, ishlab turgan daemon jarayonini yopadi, `.app` ilovasini (`~/Applications` va `/Applications`), `~/Library/Application Support/YangiKlaviyatura`, `~/Library/Logs/YangiKlaviyatura` papkalarini hamda `uz.yangi-klaviyatura` (`NSUserDefaults`) sozlamalarini tozalaydi.
