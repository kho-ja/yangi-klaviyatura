# ADR-0005: Yangi harflar apostrof usulida yoziladi; avtomatik bosh harf — ixtiyoriy funksiya

Sana: 2026-10-23
Holat: qabul qilindi

## Kontekst

Yangi harflar (ö, ğ, ş, ç) va ularning katta ko'rinishlarini yozishning qisqaroq yo'llari
muhokama qilindi. Uchta variant ko'rildi:

1. **Ctrl+Alt+harf** (masalan `Ctrl+Alt+o` → ö): harf bir zumda, apostrofsiz chiqadi.
   Lekin Windows'da Ctrl+Alt uchun dasturlarda ko'plab alohida hotkey biriktiruvlari bor —
   to'qnashuv xavfi yuqori. Bekor qilindi (ADR-0004 da AltGr mosligi hujjatlashtirilmagan).
2. **Hozirgi usulni saqlash**: `o'` → `ö`, `O'` → `Ö` va h.k. — moslik muammosi nol.
3. **Avtomatik bosh harf** (telefon uslubi): gap boshidagi so'zni engine o'zi katta harfga
   o'tkazadi — Shift umuman kerak emas.

## Qaror

1. Yangi harflar **hozirgi usulda** yoziladi: `o'` → `ö`, `O'` → `Ö`, `g'` → `ğ`,
   `G'` → `Ğ` (katta harflar Shift bilan), `sh`/`ch` → `ş`/`ç` so'z chegarasida.
2. **Ctrl+Alt+harf kombinatsiyalari ishlatilmaydi** — dasturaralasidagi hotkey biriktiruvlari
   bilan to'qnashuv xavfi yuqori.
3. **Avtomatik bosh harf foydali deb topildi**, lekin **kelajakda ixtiyoriy funksiya**
   sifatida qo'shiladi: config'da yoqish/o'chirish mumkin, standart holatda **o'chirilgan**.

## Asos

- Foydalanuvchi har doim ham konvertatsiyani xohlamasligi mumkin — shuning uchun o'zgarish
  foydalanuvchi yozmagan joyga tegmasin: standart off va u ochiq tanlov bo'lsin.
- Avtomatik bosh harf model aniqligiga bog'liq; model xato qilsa (~0.5% "halokat" toifasi)
  foydalanuvchi yozmagan o'zgarish paydo bo'ladi — uni ixtiyoriy qilish xavsizligi kamaytiradi.
- Yangi harf yozish 3 bosish (Shift+o + apostrof) — moslik muammosi yo'q.

## Oqibatlar

- Tiket T11 avtomatik bosh harf ixtiyoriy funksiyasini kuzatadi (standart o'chirilgan).
- "Hozigina konvertatsiyani xohlamadim" holati tugma bilan o'chirish (Ctrl+Alt+Y) va
  tray menyu (T7) orqali yechiladi.
- Ctrl+Alt usulida kutilgan qisqarish (apostrofsiz yozish) endi maqsad emas.
