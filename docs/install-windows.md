# Windows’da örnatiş

Windows 10 yoki 11 uçun **Desktop Preview** ni tavsiya qilamiz. Agar klaviaturani `Win + Space` bilan tanlamoqçi bölsangiz, **TSF** ni örnating. Ikkalasini bir vaqtda işlatmang.

| Versiya | Örnatgiç | Tekşiriş fayli |
|---|---|---|
| Desktop Preview | [Desktop Preview.exe](https://github.com/kho-ja/yangi-klaviyatura/releases/download/v0.6.0/Yangi-Klaviyatura-Desktop-Preview-0.6.0.exe) | [SHA-256](https://github.com/kho-ja/yangi-klaviyatura/releases/download/v0.6.0/Yangi-Klaviyatura-Desktop-Preview-0.6.0.exe.sha256.txt) |
| TSF | [Setup.exe](https://github.com/kho-ja/yangi-klaviyatura/releases/download/v0.6.0/Yangi-Ozbek-Klaviaturasi-0.6.0-Setup.exe) | [SHA-256](https://github.com/kho-ja/yangi-klaviyatura/releases/download/v0.6.0/Yangi-Ozbek-Klaviaturasi-0.6.0-Setup.exe.sha256.txt) |

Örnatgiçlar raqamli imzosiz. Windows ogohlantiriş körsatişi mumkin. Bir qatordagi ikkala faylni bir papkaga yuklab oling. Öşa papkada PowerShell’ni oçing. TSF uçun birinçi qatordagi fayl nomini `Yangi-Ozbek-Klaviaturasi-0.6.0-Setup.exe` bilan almaştiring.

```powershell
$file = 'Yangi-Klaviyatura-Desktop-Preview-0.6.0.exe'
$expected = ((Get-Content -LiteralPath "$file.sha256.txt" -Raw -ErrorAction Stop) -split '\s+')[0]
$actual = (Get-FileHash -LiteralPath $file -Algorithm SHA256 -ErrorAction Stop).Hash
if ($actual -and $actual -eq $expected) {
    Start-Process -FilePath ".\$file"
} else {
    throw 'SHA-256 mos kelmadi.'
}
```

## Desktop Preview

1. Örnatişni yakunlang. Administrator huquqi yoki tizimga til qöşiş talab qilinmaydi.
2. **Start → Yangi Klaviyatura Desktop Preview** ni oçing. Vazifalar panelidagi [belgini](identity.md) bosing. **Klaviatura** va **Söz takliflari** yoqilganini tekşiring.
3. Notepad’da `ozb` deb yozing. `Tab` birinçi taklifni qabul qiladi. Boşqa sözni ↑ yoki ↓ bilan tanlab, `Enter` tugmasini bosing.

`Ctrl + Alt + Y` klaviaturani yoqadi yoki öçiradi. `Ctrl + Alt + L` yozuvni almaştiradi. Yangilaşdan oldin menyudan **Çiqiş** ni tanlang.

## TSF

1. Administrator huquqi bilan **Next → Install → Finish** bosqiçlaridan öting.
2. **Uzbek (Latin)** hali örnatilmagan bölsa, **Settings → Time & Language → Language & region → Add a language** orqali qöşing.
3. `Win + Space` ni bosib, **O'zbek (Yangi)** ni tanlang. Yangilaşdan keyin matn muharrirlarini qayta işga tuşiring. Avval oçilgan oynalar eski versiyadan foydalanişi mumkin.

## Öçiriş

**Settings → Apps → Installed apps** bölimida **Yangi Klaviyatura Desktop Preview** yoki **Yangi O'zbek Klaviaturasi** ni tanlab, **Uninstall** ni bosing. Windows 10’da bu bölim **Apps & features** deb ataladi.

## Dasturçilar uçun

Loyiha papkasida TSF kutubxonasini yiğiş va örnatiş uçun quyidagi buyruqlarni bajaring. `sudo` mavjud bölmasa, ikkinçi buyruqni administrator sifatida oçilgan PowerShell’da `sudo` siz bajaring.

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File native/tsf/build.ps1
sudo pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/install-tsf.ps1
```

Öçiriş uçun [uninstall-tsf.ps1](../scripts/uninstall-tsf.ps1) skriptini administrator sifatida işga tuşiring. [Paket yiğiş skripti](../scripts/package-windows-release.ps1) `Setup.exe` yaratadi.

[install-windows.ps1](../scripts/install-windows.ps1) eski fon dasturini `%LOCALAPPDATA%\YangiKlaviyatura` papkasiga örnatadi va avtomatik işga tuşiradi. Desktop Preview uçun yuqoridagi `.exe` faylidan foydalaning. Eski fon dasturi va sozlamalarini [uninstall-windows.ps1](../scripts/uninstall-windows.ps1) öçiradi.
