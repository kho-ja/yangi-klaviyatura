# Yangi o'zbek klaviaturasi

Foydalanuvchi eski yozuvda yozadi (`o'zbek`, `g'isht`, `shahar`), tizim uni darhol yangi alifboga o'giradi (`özbek`, `ğişt`, `şahar`) — Windows, macOS va Linux (Wayland bilan) da, keyin Android/iOS.

2026-yil 21-oktabrdagi qonunga mos: yangi alifbo kuchga kirishidan (2027-04-22) oldin ishlatishga tayyor bo'lishi kerak.

## O'rnatish (Windows, macOS, Linux)

**[Eng so'nggi versiyani yuklab oling (GitHub Releases)](https://github.com/kho-ja/yangi-klaviyatura/releases/latest)**

Windows Desktop Preview

<a href="https://slint.dev/"><img src="docs/assets/made-with-slint.png" alt="Made with Slint" width="212"></a>

### Windows 10 / 11 (`Win + Space → O'zbek (Yangi)`)
1. `Yangi-Ozbek-Klaviaturasi-<versiya>-Setup.exe` faylini yuklab oling va **Next → Install → Finish** bosing.
   *(Windows SmartScreen chiqarsa: **More info → Run anyway** — ochiq manbali, hali pullik sertifikatsiz.)*
2. Agar Windows'da **Uzbek (Latin)** qo'shilmagan bo'lsa:
   **Settings → Time & Language → Language & region → Add a language → Uzbek (Latin)**.
3. **`Win + Space`** bosib **`O'zbek (Yangi)`** ni tanlang.
- **O'chirish:** **Settings → Apps → Installed apps → Yangi O'zbek Klaviaturasi → Uninstall**.
- Batafsil: [`docs/install-windows.md`](docs/install-windows.md)

### macOS (Apple Silicon — `CGEventTap`)
- **Eng oson yo'l (Gatekeeper ogohlantirishisiz, 1 qator):**
  ```bash
  curl -fsSL https://raw.githubusercontent.com/kho-ja/yangi-klaviyatura/main/scripts/get.sh | bash
  ```
- **Yoki `.pkg` faylini brauzerdan yuklab:** `Yangi-Ozbek-Klaviaturasi-<versiya>-macos-aarch64.pkg` ni ikki marta bosing.
  - *macOS Gatekeeper "could not be verified / 検証できませんでした" oynasini chiqarsa:* **Done (完了)** bosing → **System Settings → Privacy & Security** → pastda **Open Anyway (このまま開く)** bosing.
- **macOS ruxsatlari (bir marta):**
  1. **System Settings → Privacy & Security → Accessibility** → **`Yangi O'zbek Klaviaturasi`** ni **ON** qiling *(ro'yxatda yo'q bo'lsa `+` bosib **Applications** papkasidan tanlang)*.
  2. **System Settings → Privacy & Security → Input Monitoring** → agar **`Yangi O'zbek Klaviaturasi`** ko'rinsa, uni ham **ON** qiling.
  3. Ruxsat yoqilgach **2 soniya** ichida klaviatura o'zi avtomatik faollashadi.
- Yoqib-o'chirish: **`Ctrl + Option + Y`** | Yozuvni almashtirish: **`Ctrl + Option + L`** | Batafsil: [`docs/install-macos.md`](docs/install-macos.md)

### Linux (`evdev + uinput`, Wayland & X11)
- **Ubuntu / Debian / Mint:** `yangi-klaviyatura_<versiya>_amd64.deb` faylini yuklab olib ikki marta bosing (yoki `sudo apt install ./yangi-klaviyatura_*.deb`).
- **Istalgan Linux (yoki macOS) — 1 qatorli buyruq:**
  ```bash
  curl -fsSL https://raw.githubusercontent.com/kho-ja/yangi-klaviyatura/main/scripts/get.sh | bash
  ```
- Yoqib-o'chirish: **`Ctrl + Alt + Y`** | Batafsil: [`docs/install-linux.md`](docs/install-linux.md)

### Yozish misollari
- `o'zbek` → `özbek`, `g'alaba` → `ğalaba` (darhol)
- `ozbekcha ` → `özbekça `, `shahar ` → `şahar `, `soch ` → `soç ` (tutuq belgisiz, probel bosilganda)
- `5 o'clock ` → `5 o'clock ` (inglizcha so'zlar buzilmaydi)
- Noto'g'ri o'zgargan so'zni qaytarish uchun probeldan keyin **`Backspace`** bosing.

## Qanday ishlaydi

Ikki qatlam:

1. **Aniq qoidalar (darhol)** — `o'` → `ö`, `g'` → `ğ`. Tutuq belgisi bosilganda o'zi o'zgaradi, kechikish yo'q, lug'at kerak emas.
2. **Model (so'z chegarasida)** — tutuq belgisini tashlab yozsa ham to'g'rilaydi: `ozbek ` → `özbek `. Kichik n-gram model + lug'at; **precision ≥98%** — o'tmasa model o'chirilib, faqat aniq qoidalar bilan chiqadi.

`sh`/`ch` uchun zaxira — sozlanuvchi **shift-qoida** (Savodxon uslubida).

Yoqib-o'chirish: **`Ctrl+Alt+Y`** (Windows/Linux) yoki **`Ctrl+Option+Y`** (macOS) hamda tray / menu bar ikonkasi. Yangi alifbo va eski yozuv o'rtasida almashtirish: **`Ctrl+Alt+L`** (Windows) yoki **`Ctrl+Option+L`** (macOS).

## Hozirgi holat

| Qism | Holat |
|---|---|
| Core: aniq qoidalar (`o'`→`ö`, `g'`→`ğ`) | ✅ `crates/core` — testlangan |
| Model: lug'at + bigram, so'z chegarasida | ✅ `crates/engine` — **precision 99.97%**, 4.53 MiB, 5.3 µs/so'z |
| Windows TSF klaviatura (`Win+Space → O'zbek (Yangi)`) | ✅ `native/tsf` — to'liq model + lug'at + `sh`/`ch` + Backspace undo |
| Windows daemon (hook, zaxira) | ✅ `crates/daemon-windows` |
| macOS daemon (`CGEventTap`) | ✅ `crates/daemon-macos` — [`docs/install-macos.md`](docs/install-macos.md) |
| Linux daemon (`evdev` + `uinput`, Wayland & X11) | ✅ `crates/daemon-linux` — [`docs/install-linux.md`](docs/install-linux.md) |
| Android / iOS | ⏳ (2027+) |

Model baholash natijalari: [`docs/research/spike-results.md`](docs/research/spike-results.md) —
uchala vazifa ham ≥98% precision chegarasini o'tdi.

## Struktura

```
yangi-klaviyatura/
├── crates/
│   ├── core/             ← aniq qoidalar (o'→ö, g'→ğ) — OS'siz, hamma platforma uchun
│   ├── engine/           ← yadro + model + C-ABI: so'z chegarasida to'g'rilash
│   ├── daemon-common/    ← OS'siz daemon qaror mantiqi, sozlamalar va CLI
│   ├── daemon-windows/   ← Windows hook qatlami (WH_KEYBOARD_LL, zaxira)
│   ├── daemon-macos/     ← macOS daemon (CGEventTap, Ctrl+Option+Y)
│   ├── daemon-linux/     ← Linux daemon (evdev + uinput, Wayland va X11)
│   └── spike/            ← offline model baholash (spike, throwaway)
├── native/tsf/           ← Windows 11 TSF text service (`O'zbek (Yangi)`)
├── scripts/              ← Windows TSF va daemon o'rnatish/o'chirish skriptlari
├── data/                 ← korpuslar va model (git'da yo'q)
├── GLOSSARY.md           ← loyiha terminlari
└── docs/
    ├── research/         ← tadqiqotlar: til tanlovi, mavjud yechimlar, korpuslar, spike natijasi
    └── adr/              ← muhim qarorlar va ularning sabablari
```

## Dasturchilar uchun (build va test)

```powershell
# testlar
cargo test

# Windows TSF klaviaturasini build + o'rnatish (Admin / sudo kerak)
pwsh -NoProfile -ExecutionPolicy Bypass -File native/tsf/build.ps1
sudo pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/install-tsf.ps1

# O'chirish
sudo pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/uninstall-tsf.ps1

# model bilan tekshirish (hook'siz, terminalda)
cargo build
.\target\debug\yangi-klaviyatura-windows.exe --selftest "men ozbekistonda yashayman"

# zaxira hook daemon (model va lug'at data/ da bo'lishi kerak)
cargo run --release -p yangi-klaviyatura-windows -- --data data
```

## Hujjatlar

- [`GLOSSARY.md`](GLOSSARY.md) — terminlar
- [`docs/research/language-choice.md`](docs/research/language-choice.md) — nima uchun Rust
- [`docs/research/existing-solutions.md`](docs/research/existing-solutions.md) — mavjud loyihalar nima qiladi
- [`docs/research/uzbek-corpora.md`](docs/research/uzbek-corpora.md) — qaysi korpuslardan foydalanamiz
- [`docs/research/new-alphabet-rules.md`](docs/research/new-alphabet-rules.md) — qonun qanday, nimani hal qilmagan
- [`docs/research/spike-results.md`](docs/research/spike-results.md) — model nech foiz ishlaydi
- [`docs/adr/`](docs/adr/) — nima uchun daemon, nima uchun tray, nima uchun mexanik qoida

## Litsenziya

MIT (korpuslarning o'zlari boshqa litsenziyada — Vikipediya CC BY-SA, yangiliklar CC BY; `data/` git'da saqlanmaydi).
