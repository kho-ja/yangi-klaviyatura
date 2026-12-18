# macOS o'rnatish (`CGEventTap`)

macOS daemon `CGEventTap` orqali tizim bo'ylab ishlaydi (Safari, Chrome, Telegram, Notes, VS Code va boshqa barcha dasturlarda).

## O'rnatish

```bash
bash scripts/install-macos.sh
```

Skript:
1. `yangi-klaviyatura-macos` ni release rejimda yig'adi va `~/Library/Application Support/YangiKlaviyatura/` ga nusxalaydi;
2. `data/` (model va lug'at) bo'lsa, yoniga joylaydi;
3. `~/Library/LaunchAgents/uz.yangi-klaviyatura.plist` orqali tizim bilan birga ishga tushishni yoqadi.

## Bir martalik ruxsat (Accessibility)

macOS xavfsizlik qoidasiga ko'ra klaviatura tutqichi uchun bir marta ruxsat berish kerak:

1. **System Settings → Privacy & Security → Accessibility**
2. `+` tugmasini bosib `~/Library/Application Support/YangiKlaviyatura/yangi-klaviyatura-macos` faylini qo'shing va yoqing.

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
