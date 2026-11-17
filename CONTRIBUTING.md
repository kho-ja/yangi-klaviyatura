# Loyihaga hisob berish qoidalari

## Til va tuzilma

- **Rust 2021**, workspace (monorepo). Krate'lar:
  - `crates/core` — **aniq qoidalar** (`o'`→`ö`, `g'`→`ğ`). Tashqi
    bog'liqliksiz, OS'ga bog'liq emas. Bu qatlam **mexanik** va
    istisnosiz.
  - `crates/engine` — qaror qatlami: lug'at + bigram model, so'z
    chegarasida ishlaydi. OS'ga bog'liq emas.
  - `crates/spike` — o'lchash vositasi (throwaway). Mahsulotga bog'liq
    bo'lmasligi kerak.
  - `crates/daemon-*` — faqat platforma qatlami. U yerda `unsafe` va
    Win32/evdev/CGEventTap kodlari yashaydi.
- Platforma qatlami **mexanizmni hal qiladi**, qarorni emas: u faqat
  belgilarni yig'adi va `Output` buyruqlarini bajaradi.

## Kod uslubi

- Hujjat izohlari (`///`, `//!`) — **o'zbek tilida**, loyiha tilida.
  Izoh **NIMA** uchun emas, **NEGA** uchun yoziladi.
  (C++/native qatlami: izohlar inglizcha bo'lishi mumkin, lekin NEGA uchun.)
- Funksiya va o'zgaruvchi nomlari o'zbekcha yoki inglizcha — bir tilli
  bo'lishi shart emas, lekin bir modul ichida **izchil** bo'lishi kerak.
- `unsafe` faqat platforma krate'larida. Hook yo'lida `panic!` va
  `unwrap()` **taqiqlanadi**: daemon foydalanuvchining butun sessiyasini
  buzmasligi kerak (xato → belgi o'tkazib yuboriladi).
- Platforma qatlamida **barcha** kirish belgilarini tekshirish shart
  (`LLKHF_INJECTED` filtri, `Ctrl`/`Alt` bilan shortcutlar, kursor
  harakati, backspace).
- Xatolarni yutib tashlash (`unwrap_or`, `unwrap_or_default`) — lekin
  jim qoldirmaslik: muammo bo'lsa konsolga yoziladi.

## Testlar

- Har bir xatti-harakat o'zgarishida **test** bor (`cargo test`).
- Testlar real ma'lumotga bog'liq bo'lmasin (katta fayllar `data/` da —
  testlar kichik lug'at bilan ishlaydi).
- Model sifat mezoni: **precision ≥ 98%** (qarorlar ko'rilgan
  `docs/research/spike-results.md` da). Recall — kuzatuv uchun, bloklamaydi.
- O'lchash takrorlanuvchi bo'lishi kerak: bir xil kirish → bir xil
  natija (tasodifiy sonlar ishlatilmaydi).

## Hujjatlar

- Yangi qaror, qaytarib bo'lmaydigan bo'lsa → `docs/adr/NNNN-*.md`.
- Terminlar → `GLOSSARY.md` (kod emas, atamalar).
- Tadqiqot natijalari → `docs/research/`.
- Maqsad va yo'l → `docs/vision.md`.

## Umumiy

- Kamida **ikki savol** har bir qarordan oldin: "bu nima uchun kerak?"
  va "buni yo'qlasak nima bo'ladi?" — javob yo'q bo'lsa, qaror
  qabul qilinmaydi.
- Yangi platforma qo'shilganda `core`/`engine` **o'zgermasligi** kerak —
  faqat yangi qatlam qo'shiladi.
