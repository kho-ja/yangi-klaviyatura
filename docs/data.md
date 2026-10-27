# Ma'lumotlar: manbalar, litsenziya va qurish

Bu hujjat vosita jo'natadigan **lug'at**, **suffix qoidalari** va **model** qanday
qurilishini va qaysi litsenziya ostida tarqatilishini yozadi (T5 / #4).

## Manbalar

| Manba | Nima uchun | Litsenziya |
|---|---|---|
| O'zbekcha Vikipediya (OPUS `wikimedia` v20260327, `uz`) — `data/uz-wiki.txt.gz` | Lug'at, suffixlar va model uchun asosiy korpus | **CC BY-SA 4.0** |
| Uzbek News Dataset (Zenodo `10.5281/zenodo.7677431`) — `data/news-all.txt` | Lug'at va suffixlar uchun ikkinchi korpus (yangiliklar tili) | **CC-BY-4.0** |

Ikkala korpus ham **git'ga kirmaydi** (`data/` — `.gitignore`), chunki hajmi katta
va litsenziyasi CC. Ularni qo'lda yuklab olish kerak (havolalar
`docs/research/uzbek-corpora.md` da).

## Jo'natiladigan fayllar

| Fayl | Nima | Litsenziya |
|---|---|---|
| `model.bin` | Bigram chastota modeli (Vikipediyadan o'qitilgan) | CC BY-SA 4.0 hosilasi |
| `lexicon.txt` | Korpusdan qurilgan lug'at, chastota ≥ 5 (428 368 so'z) | CC BY-SA 4.0 hosilasi |
| `suffixes.txt` | Korpus lug'atidan hisoblangan 250 qo'shimcha | CC BY-SA 4.0 hosilasi |
| `english_reject.txt` | Ingliz/chet el so'zlari rad ro'yxati (konvertatsiya qilinmasin) | alohida tekshirilmoqda (quyida) |

**Atribut matni** (tarqatishda, "Haqida" oynasida yoki README'da):

> Lug'at, qo'shimchalar ro'yxati va statistika O'zbekcha Vikipediya (CC BY-SA 4.0)
> hamda Uzbek News Dataset (CC-BY-4.0) asosida qurilgan. Hosilalar CC BY-SA 4.0
> ostida tarqatiladi.

## Nima jo'natilmaydi

- `uz_UZ.aff`, `uz_UZ.dic` — hunspell fayllari, **GPL-3.0**. Faqat sinov/cross-check
  uchun ishlatiladi; mahsulot bilan tarqatilmaydi.
- `uzbek_words.txt` — MIT repo, lekin manbasi (`anvarnarz/uzwords`) litsenziyasiz.
  Faqat spike o'lchovlarida ishlatiladi.
- Korpuslar (`uz-wiki.txt.gz`, `news-all.txt`) — hajm va litsenziya sababli.

`english_reject.txt` — inglizcha so'zlar ro'yxati (konvertatsiya qilinmasligi uchun
to'siq). Uning aniq manbasi hali hujjatlashtirilmagan; T12 / #13 dagi
`crates/engine/data/english_apostrophe.txt` kabi **repo ichida** saqlanadigan
ro'yxatga o'tkazish keyingi qadam.

## Qurish (takrorlanuvchi qadam)

Barcha qadamlar Rust'da — Windows, Linux va macOS'da bir xil natija beradi.
Tasodifiylik yo'q: chiqish chastota va alifbo tartibiga qarab saralanadi.

```powershell
$spike = "cargo run --release -p yangi-klaviyatura-spike --"

# 1) Lug'at: ikki korpusdan, chastota ≥ 5.
cargo run --release -p yangi-klaviyatura-spike -- build-lexicon `
    --corpus data/uz-wiki.txt.gz,data/news-all.txt `
    --out target/release/data/lexicon.txt --min-count 5 `
    --reject data/english_reject.txt

# 2) Suffixlar: lug'atdan, kamida 40 ta har xil asos bilan uchraydigan qo'shimchalar.
cargo run --release -p yangi-klaviyatura-spike -- build-suffixes `
    --lexicon target/release/data/lexicon.txt `
    --out target/release/data/suffixes.txt

# 3) Model: bigram, kamida 5 marta uchragan birikmalar.
cargo run --release -p yangi-klaviyatura-spike -- train `
    --words data/uz-wiki.txt.gz --out target/release/data/model.bin `
    --min-uni 5 --min-bi 5

# 4) Tekshirish: 98% bar.
cargo run --release -p yangi-klaviyatura-engine --example eval -- `
    target/release/data crates/engine/data/eval-quality.tsv
```

### Nega `sh`/`ch` lug'atda `ş`/`ç` ga o'girilmaydi

`build-lexicon` ataylab faqat `o'→ö`, `g'→ğ` ni qo'llaydi. `sh`/`ch` qarori
**kontekstga bog'liq** (inglizcha `shell` ham `sh` bilan yoziladi) va u dvigatel
tomonidan lug'at + model bilan hal qilinadi. Lug'at nomzodlar maydoni bilan bir
xil bo'lishi kerak — aks holda qaror topilmaydi (ADR-0002).

## Lug'at tozaligi

- Eski yozuv qoldiqlari yo'q: `lexicon.txt` da `o'` va `g'` **0 marta** uchraydi.
- Har bir so'z mexanik qoida bilan yangi alifbo shakliga o'tkazilgan.
- Chastota chegarasi (≥ 5) tufayli tasodifiy/iflos kiruvchilar (masalan `oziz`)
  lug'atga tushmaydi.
