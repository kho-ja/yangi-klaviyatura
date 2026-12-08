# Windows o'rnatish

## 1. TSF klaviatura (tavsiya etiladi — `Win + Space → O'zbek (Yangi)`)

### Release ZIP orqali (oddiy foydalanuvchi uchun)

1. `Yangi-Ozbek-Klaviaturasi-<versiya>-windows-x86_64.zip` arxivini chiqarib oling.
2. `install.cmd` faylini ikki marta bosing va Administrator ruxsatini tasdiqlang.
3. Agar Windows'da **Uzbek (Latin)** tili o'rnatilmagan bo'lsa:
   **Settings → Time & Language → Language & region → Add a language → Uzbek (Latin)**.
4. `Win + Space` bosib **O'zbek (Yangi)** ni tanlang.

O'chirish uchun `uninstall.cmd` faylini ikki marta bosing.

### Repodan build va o'rnatish (dasturchilar uchun)

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File native/tsf/build.ps1
sudo pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/install-tsf.ps1
```

O'chirish:

```powershell
sudo pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/uninstall-tsf.ps1
```

Release ZIP yig'ish:

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/package-windows-release.ps1 -Version 0.2.0
```

---

## 2. Zaxira rejim — Hook daemon (Admin huquqisiz, T8)

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/install-windows.ps1
```

O'rnatgich administrator so'ramaydi. U:

1. `target/release/yangi-klaviyatura-windows.exe` va `data/`ni
   `%LOCALAPPDATA%\YangiKlaviyatura`ga nusxalaydi;
2. `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`ga autostart yozuvini qo'shadi;
3. daemonni darhol ishga tushiradi;
4. `--pasport` bilan versiya, tuzilish va litsenziyani ko'rsatadi.

O'chirish:

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/uninstall-windows.ps1
```
