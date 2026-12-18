# macOS o'rnatish (`CGEventTap`)

macOS daemon `CGEventTap` orqali tizim bo'ylab ishlaydi (Safari, Chrome, Telegram, Notes, VS Code va boshqa barcha dasturlarda).

## O'rnatish

### 1-usul: 1 qatorli buyruq (eng osoni — Gatekeeper ogohlantirishisiz)

```bash
curl -fsSL https://raw.githubusercontent.com/kho-ja/yangi-klaviyatura/main/scripts/get.sh | bash
```

### 2-usul: `.pkg` o'rnatgich (brauzerdan)

1. [GitHub Releases](https://github.com/kho-ja/yangi-klaviyatura/releases/latest) dan `Yangi-Ozbek-Klaviaturasi-<versiya>-macos-aarch64.pkg` faylini yuklab oling va ikki marta bosing.
2. Agar macOS Gatekeeper *"Apple could not verify…"* oynasini chiqarsa:
   - **Done** bosing *(Move to Trash ni bosmang!)*
   - **System Settings → Privacy & Security** → pastroq tushing → **Open Anyway** tugmasini bosing.
3. **Continue → Install** bosing.

### 3-usul: Repodan build qilish (dasturchilar uchun)

```bash
bash scripts/install-macos.sh
```

## Bir martalik ruxsat (Accessibility)

O'rnatilgach macOS o'zi **Accessibility** oynasini ochadi:
1. **Open System Settings** tugmasini bosing (yoki **System Settings → Privacy & Security → Accessibility**).
2. **Yangi O'zbek Klaviaturasi** ni **ON** qiling — klaviatura darhol ishga tushadi.

## Foydalanish

- **Yoqib-o'chirish:** `Ctrl + Option + Y`
- **Darhol qoidalar:** `o'` → `ö`, `g'` → `ğ`
- **So'z chegarasida (probel):** `ozbekcha ` → `özbekça `, `o'clock ` → `o'clock `
- **Ortga qaytarish (Undo):** probeldan keyin `Backspace`
- **Sozlamalar fayli:** `~/Library/Application Support/YangiKlaviyatura/settings.txt`

## Terminalda sinash (Accessibility'siz)

```bash
cargo run --release -p yangi-klaviyatura-macos -- --selftest "men ozbekistonda yashayman"
```

## O'chirish

```bash
bash scripts/uninstall-macos.sh
```
