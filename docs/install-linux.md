# Linux o'rnatish (`evdev` + `uinput`, Wayland va X11)

Linux daemon to'g'ridan-to'g'ri kernel `evdev` + `uinput` darajasida ishlaydi — shuning uchun **Wayland** (GNOME, KDE, Sway, Hyprland) va **X11** da bir xil ishlaydi.

## O'rnatish

```bash
bash scripts/install-linux.sh
```

Skript:
1. `yangi-klaviyatura-linux` ni release rejimda yig'adi va `~/.local/bin/` ga nusxalaydi;
2. `data/` (model va lug'at) bo'lsa, `~/.local/share/yangi-klaviyatura/data/` ga nusxalaydi;
3. `/etc/udev/rules.d/99-yangi-klaviyatura.rules` qoidasini o'rnatadi va joriy foydalanuvchini `input` guruhiga qo'shadi (bir martalik `sudo`);
4. `systemd --user` xizmatini (`yangi-klaviyatura.service`) yoqadi.

> **Eslatma:** Agar foydalanuvchi `input` guruhiga yangi qo'shilgan bo'lsa, guruh kuchga kirishi uchun bir marta tizimdan chiqib qayta kiring (log out / log in).

## Foydalanish

- **Yoqib-o'chirish:** `Ctrl + Alt + Y`
- **Darhol qoidalar:** `o'` → `ö`, `g'` → `ğ`
- **So'z chegarasida (probel):** `ozbekcha ` → `özbekça `, `o'clock ` → `o'clock `
- **Ortga qaytarish (Undo):** probeldan keyin `Backspace`
- **Sozlamalar fayli:** `~/.config/yangi-klaviyatura/settings.txt`
- **Xizmat holati:** `systemctl --user status yangi-klaviyatura.service`

## Terminalda sinash (udev'siz)

```bash
cargo run --release -p yangi-klaviyatura-linux -- --selftest "men ozbekistonda yashayman"
```

## O'chirish

```bash
bash scripts/uninstall-linux.sh
```
