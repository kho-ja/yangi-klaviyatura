# Windows o'rnatish (T8)

## O'rnatish

Release fayllar tayyor bo'lgach:

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/install-windows.ps1
```

O'rnatgich administrator so'ramaydi. U:

1. `target/release/yangi-klaviyatura-windows.exe` va `data/`ni
   `%LOCALAPPDATA%\YangiKlaviyatura`ga nusxalaydi;
2. `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`ga autostart yozuvini qo'shadi;
3. daemonni darhol ishga tushiradi;
4. `--pasport` bilan versiya, tuzilish va litsenziyani ko'rsatadi.

`-NoStart` parametri faqat nusxalash/autostart uchun: daemon shu zahoti ochilmaydi.

## O'chirish

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/uninstall-windows.ps1
```

Bu daemonni to'xtatadi, `Run` yozuvini, o'rnatilgan fayllarni va
`%APPDATA%\YangiKlaviyatura`dagi sozlamalarni o'chiradi.

## Pasport

```powershell
& "$env:LOCALAPPDATA\YangiKlaviyatura\yangi-klaviyatura-windows.exe" --pasport
```

Natija: dastur nomi, versiyasi, `windows-x86_64` kabi tuzilishi va litsenziya.
