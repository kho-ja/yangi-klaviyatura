# ADR-0006: Inglizcha so'zda mexanik konvertatsiya so'z oxirida qaytariladi

Sana: 2026-10-23
Holat: qabul qilindi
Aloqa: ADR-0003 (darhol konvertatsiya) saqlanadi; unga faqat inglizcha-so'z istisnosi
qo'shiladi.

## Kontekst

Mexanik qoida `o'` → `ö` ni darhol, har qanday matnda bajaradi. O'zbekcha matnga inglizcha
so'zlar ham kirib keladi: `o'clock`. Foydalanuvchi inglizcha `o'clock` yozsa, vosita uni
`öclock` qilib qo'yadi — bu foydalanuvchi xohlagan natija emas.

Tadqiqot (docs/research/2026-10-23-fast-typing-and-escape.md) ko'rsatdi: YangiAlifbo bu
muammoni konvertatsiyani so'z oxiriga surib yechadi. Bizning darhol konvertatsiya darhol
natija beradi va foydali — uni saqlaymiz.

## Qaror

1. Darhol konvertatsiya **saqlanadi**: `o'` hozirgidek bir zumda `ö` bo'ladi.
2. **So'z chegarasida** (probel, Enter, tinish belgisi, fokus yo'qolishi) engine so'zning
   **asl imlo shaklini** inglizcha so'zlar ro'yxati bilan tekshiradi.
3. Shakl ro'yxatda bor bo'lsa — so'zdagi **mexanik juftlikdan kelgan** `ö`/`ğ` lar asl
   `o'`/`g'` shakliga qaytariladi (probel bosilganda `o'clock` to'liq shaklida qoladi).

Chegaralar:

- Qaytarish faqat **mexanik juftlikdan** kelgan `ö`/`ğ` ga tegadi — engine qaysi harf
  mexanik qoidadan kelganini kuzatadi.
- `yo'l` → `yöl` o'zgarishi saqlanadi: `yo'l` inglizcha ro'yxatda yo'q (ADR-0003 amaliy
  foydasi qoladi).

## Asos

- Model 10 ming inglizcha so'zda allaqachon 0% xato beradi (`english_reject.txt` mavjud);
  endi shu ro'yxat mexanik juftlikda ham ishlaydi.
- Xavf: o'zbekcha so'z inglizcha deb xato qilib qaytarilishi mumkin (false revert).
  Ro'yxat faqat aniq inglizcha so'zlardan tuziladi va test bilan o'lchanadi.

## Oqibatlar

- Tiket T12: engine'ga so'z-oxiri qaytarish qo'shilib, testlanadi.
- Istisno ro'yxati (foydalanuvchi "bu so'zni hech qachon o'tkazma" ro'yxati) — tadqiqot
  tavsiyasidagi keyingi qadam, alohida tiketlarda (T2/T7 bilan bog'liq).
