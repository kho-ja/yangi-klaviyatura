# Windows o'rnatish

Windows 10 yoki 11 uchun [GitHub Releases](https://github.com/kho-ja/yangi-klaviyatura/releases/latest) sahifasidan bitta o‘rnatgichni tanlang. Desktop Preview va TSF’ni bir vaqtda ishlatmang.

## Desktop Preview

1. `Yangi-Klaviyatura-Desktop-Preview-<versiya>.exe` faylini ishga tushiring. Administrator huquqi va alohida til profili talab qilinmaydi.
2. **Start → Yangi Klaviyatura Desktop Preview** orqali ilovani oching. Vazifalar panelidagi [holat belgisini](identity.md) bosing va **Klaviatura** hamda **Söz takliflari** yoqilganini tekshiring.
3. Notepad’da `ozb` yozing. Birinchi taklifni `Tab` bilan yoki ↑/↓ orqali tanlangan taklifni `Enter` bilan qabul qiling.

`Ctrl + Alt + Y` klaviaturani yoqadi yoki o‘chiradi. `Ctrl + Alt + L` yangi alifbo va eski yozuv o‘rtasida almashadi.

Yangilashdan oldin menyudagi **Çiqiş** bilan ilovani yoping. O‘chirish uchun **Settings → Apps → Installed apps → Yangi Klaviyatura Desktop Preview → Uninstall** ni tanlang.

## TSF klaviatura (`Win + Space → O'zbek (Yangi)`)

### Rasmiy Setup o'rnatgichi (oddiy foydalanuvchi uchun)

1. [GitHub Releases](https://github.com/kho-ja/yangi-klaviyatura/releases/latest) sahifasidan `Yangi-Ozbek-Klaviaturasi-<versiya>-Setup.exe` faylini yuklab oling, ishga tushiring va **Next → Install → Finish** bosing.
2. Agar Windows'da **Uzbek (Latin)** tili o'rnatilmagan bo'lsa:
   **Settings → Time & Language → Language & region → Add a language → Uzbek (Latin)**.
3. `Win + Space` bosib **O'zbek (Yangi)** ni tanlang. Yangilagandan keyin sinov uchun Notepad’ni qayta ishga tushiring. Avval ochilgan ilovalar eski DLL’dan foydalanishi mumkin.

O'chirish uchun **Settings → Apps → Installed apps → Yangi O'zbek Klaviaturasi → Uninstall**.

### Repodan build va o'rnatish (dasturchilar uchun)

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File native/tsf/build.ps1
sudo pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/install-tsf.ps1
```

O'chirish:

```powershell
sudo pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/uninstall-tsf.ps1
```

Release `Setup.exe` yig'ish:

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/package-windows-release.ps1 -Version 0.6.0
```

---

## Repodan o‘rnatish uchun muqobil skript (Hook daemon)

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
