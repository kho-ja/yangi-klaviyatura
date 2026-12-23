# Loyihaga hisob berish qoidalari

## Til va tuzilma

- **Rust 2021**, workspace (monorepo). Krate'lar:
  - `crates/core` — **aniq qoidalar** (`o'`→`ö`, `g'`→`ğ`) + UTF-16 C-ABI. Tashqi
    bog'liqliksiz, OS'ga bog'liq emas. Bu qatlam **mexanik** va istisnosiz.
  - `crates/engine` — qaror qatlami: `lexicon.bin` (`mmap` FST) / `lexicon.txt` +
    bigram model + C-ABI. OS'ga bog'liq emas.
  - `crates/daemon-common` — OS'dan mustaqil daemon qaror mantiqi, sozlamalar, CLI va Unix `flock` qulfi.
  - `crates/daemon-windows`, `crates/daemon-macos`, `crates/daemon-linux` — faqat platforma qatlami (`WH_KEYBOARD_LL`, `CGEventTap`, `evdev`+`uinput`).
  - `native/tsf` — Windows 10/11 rasmiy TSF COM DLL (`O'zbek (Yangi)`).
  - `crates/spike` — o'lchash vositasi (throwaway). Mahsulotga bog'liq bo'lmasligi kerak.
- Platforma qatlami **mexanizmni hal qiladi**, qarorni emas: u faqat
  belgilarni yig'adi va `Output` buyruqlarini bajaradi.

## Kod uslubi

- Hujjat izohlari (`///`, `//!`) — **o'zbek tilida**, loyiha tilida.
  Izoh **NIMA** uchun emas, **NEGA** uchun yoziladi.
  (C++/native qatlami: izohlar inglizcha bo'lishi mumkin, lekin NEGA uchun.)
- Funksiya va o'zgaruvchi nomlari o'zbekcha yoki inglizcha — bir tilli
  bo'lishi shart emas, lekin bir modul ichida **izchil** bo'lishi kerak.
- `unsafe` faqat platforma krate'larida, C-ABI ko'prigida (`ffi.rs` / `core` UTF-16) va
  read-only `mmap` (`lexicon.rs`) da ruxsat etiladi — har bir `unsafe` blokida
  `// SAFETY:` izohi bo'lishi shart (`clippy::undocumented_unsafe_blocks`).
- `mmap` orqali o'qiladigan har qanday binar fayl (`lexicon.bin`) faqat atomik usulda
  (`<fayl>.tmp.<pid>` → `sync_all` → `rename`) yozilishi va sandbox/AppContainer uchun
  xotiraga o'qish (`Vec<u8>`) zaxirasiga ega bo'lishi shart.
- Hook yo'lida `panic!` va `unwrap()` **taqiqlanadi**: daemon foydalanuvchining butun sessiyasini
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
  Mavjud ADR da belgilangan xatti-harakat o'zgarsa, o'sha PR ning o'zida tegishli
  ADR va `GLOSSARY.md` yangilanishi shart.
- Terminlar → `GLOSSARY.md` (kod emas, atamalar).
- Tadqiqot natijalari → `docs/research/`.
- Maqsad va yo'l → `docs/vision.md`.

## Umumiy

- Kamida **ikki savol** har bir qarordan oldin: "bu nima uchun kerak?"
  va "buni yo'qlasak nima bo'ladi?" — javob yo'q bo'lsa, qaror
  qabul qilinmaydi.
- Yangi platforma qo'shilganda `core`/`engine` **o'zgermasligi** kerak —
  faqat yangi qatlam qo'shiladi.
