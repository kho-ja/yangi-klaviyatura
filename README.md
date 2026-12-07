# Yangi o'zbek klaviaturasi

Foydalanuvchi eski yozuvda yozadi (`o'zbek`, `g'isht`, `shahar`), tizim uni darhol yangi alifboga o'g'iradi (`özbek`, `ğisht`, `şahar`) — Windows, macOS va Linux (Wayland bilan) da, keyin Android/iOS.

2026-yil 21-oktabrdagi qonunga mos: yangi alifbo kuchga kirishidan (2027-04-22) oldin ishlatishga tayyor bo'lishi kerak.

## Qanday ishlaydi

Ikki qatlam:

1. **Aniq qoidalar (darhol)** — `o'` → `ö`, `g'` → `ğ`. Tutuq belgisi bosilganda o'zi o'zgaradi, kechikish yo'q, lug'at kerak emas.
2. **Model (so'z chegarasida)** — tutuq belgisini tashlab yozsa ham to'g'rilaydi: `ozbek ` → `özbek `. Kichik n-gram model + lug'at; **precision ≥98%** — o'tmasa model o'chirilib, faqat aniq qoidalar bilan chiqadi.

`sh`/`ch` uchun zaxira — sozlanuvchi **shift-qoida** (Savodxon uslubida).

Yoqib-o'chirish: **`Ctrl+Alt+Y`** yoki tray ikonkasi (ikkalasi, config'da o'zgaradi).

## Hozirgi holat

| Qism | Holat |
|---|---|
| Core: aniq qoidalar (`o'`→`ö`, `g'`→`ğ`) | ✅ `crates/core` — testlangan |
| Model: lug'at + bigram, so'z chegarasida | ✅ `crates/engine` — **precision 99.97%**, 4.53 MiB, 5.3 µs/so'z |
| Windows TSF klaviatura (`Win+Space → O'zbek (Yangi)`) | ✅ `native/tsf` — to'liq model + lug'at + `sh`/`ch` + Backspace undo |
| Windows daemon (hook, zaxira) | ✅ `crates/daemon-windows` |
| Linux (evdev, Wayland) | ⏳ |
| macOS (CGEventTap) | ⏳ |
| Android / iOS | ⏳ (2027+) |

Model baholash natijalari: [`docs/research/spike-results.md`](docs/research/spike-results.md) —
uchala vazifa ham ≥98% precision chegarasini o'tdi.

## Struktura

```
yangi-klaviyatura/
├── crates/
│   ├── core/             ← aniq qoidalar (o'→ö, g'→ğ) — OS'siz, hamma platforma uchun
│   ├── engine/           ← yadro + model + C-ABI: so'z chegarasida to'g'rilash
│   ├── spike/            ← offline model baholash (spike, throwaway)
│   └── daemon-windows/   ← Windows hook qatlami (WH_KEYBOARD_LL, zaxira)
├── native/tsf/           ← Windows 11 TSF text service (`O'zbek (Yangi)`)
├── scripts/              ← Windows TSF va daemon o'rnatish/o'chirish skriptlari
├── data/                 ← korpuslar va model (git'da yo'q)
├── GLOSSARY.md           ← loyiha terminlari
└── docs/
    ├── research/         ← tadqiqotlar: til tanlovi, mavjud yechimlar, korpuslar, spike natijasi
    └── adr/              ← muhim qarorlar va ularning sabablari
```

## Ishga tushirish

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
