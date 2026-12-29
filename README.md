# Yangi Klaviyatura

Odatdagidek `G'isht o'zbekcha` deb yozing. Natija — **Ğişt özbekça**. So‘z takliflari kompyuteringizdagi lug‘atdan olinadi va internetsiz ham ishlaydi.

[![Birinçi söz — Yangi Klaviyatura v0.6.0 videosini ko‘rish](docs/assets/birinchi-soz.jpg)](https://github.com/kho-ja/yangi-klaviyatura/releases/download/v0.6.0/birinchi-soz.mp4)

[▶ Birinçi söz](https://github.com/kho-ja/yangi-klaviyatura/releases/download/v0.6.0/birinchi-soz.mp4) · 1 daqiqa 12 soniya · O‘zbekcha ovoz va [subtitrlar](https://github.com/kho-ja/yangi-klaviyatura/releases/download/v0.6.0/birinchi-soz.uz.srt)

## O‘rnatish

**[GitHub Releases’dan yuklab oling](https://github.com/kho-ja/yangi-klaviyatura/releases/latest)** va tizimingizga mos paketni tanlang.

| Tizim | Paket | Keyingi qadam |
|---|---|---|
| [Windows 10/11 · Desktop Preview](docs/install-windows.md) | `Yangi-Klaviyatura-Desktop-Preview-<versiya>.exe` | Start menyusidan ilovani oching. Windows’ga o‘zbek tilini qo‘shish shart emas. |
| [Windows 10/11 · TSF](docs/install-windows.md) | `Yangi-Ozbek-Klaviaturasi-<versiya>-Setup.exe` | **Uzbek (Latin)** tilini qo‘shing va `Win + Space` orqali **O'zbek (Yangi)** ni tanlang. |
| [macOS · Apple Silicon](docs/install-macos.md) | `Yangi-Ozbek-Klaviaturasi-<versiya>-macos-aarch64.pkg` | **System Settings → Privacy & Security → Accessibility** bo‘limida ilovaga ruxsat bering. |
| [Linux · x86_64](docs/install-linux.md) | `yangi-klaviyatura_<versiya>_amd64.deb` yoki `yangi-klaviyatura-<versiya>-linux-x86_64.tar.gz` arxivi | Debian va Ubuntu’da `.deb` paketini tanlang. `input` guruhiga yangi qo‘shilgan bo‘lsangiz, tizimdan chiqib qayta kiring. |

Windows’da Desktop Preview va TSF’dan birini tanlang. Ikkalasini bir vaqtda ishlatmang.

## Birinchi xabaringiz

Desktop Preview, macOS yoki Linux’da [menyu belgisini](docs/identity.md) bosing. **Klaviatura** va **Söz takliflari** yoqilganini tekshiring.

1. Yangi alifbo rejimida `ozb` yozing. Birinchi taklif **özbekiston** bo‘lsa, uni `Tab` bilan qabul qiling.
2. `choyx` yozing. Ro‘yxatdagi beshta taklifdan **çoyxonada** so‘zini ↓ bilan tanlang va `Enter` bosing. Takliflarni yopish uchun `Esc` bosing.

<p>
  <img src="docs/assets/tray-active.png" width="306" alt="Klaviatura va so‘z takliflari yoqilgan menyu">
  <img src="docs/assets/popup-choyx-4.png" width="282" alt="Beshta taklifdan çoyxonada tanlangan">
</p>

| Amal | Windows Desktop Preview va Linux | macOS |
|---|---|---|
| Klaviaturani yoqish yoki o‘chirish | `Ctrl + Alt + Y` | `Ctrl + Option + Y` |
| Yangi alifbo va eski yozuv o‘rtasida almashish | `Ctrl + Alt + L` | `Ctrl + Option + L` |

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

<a href="https://slint.dev/"><img src="docs/assets/made-with-slint.png" alt="Made with Slint" width="212"></a>

## Hozirgi holat

| Qism | Holat |
|---|---|
| Core: aniq qoidalar (`o'`→`ö`, `g'`→`ğ`) | ✅ `crates/core` — testlangan |
| Model: lug'at + bigram, so'z chegarasida | ✅ `crates/engine` — **precision 99.97%**, 4.53 MiB, 5.3 µs/so'z |
| Windows TSF klaviatura (`Win+Space → O'zbek (Yangi)`) | ✅ `native/tsf` — to'liq model + lug'at + `sh`/`ch` + Backspace undo |
| Windows Desktop Preview | ✅ `crates/daemon-windows` |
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
│   ├── daemon-windows/   ← Windows Desktop Preview (WH_KEYBOARD_LL)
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
