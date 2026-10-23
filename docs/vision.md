# Loyiha haqida o'ylash (vision)

> Bu hujjat mahsulotning *nima uchun* qilinishini saqlaydi — texnik
> qarorlar esa `docs/adr/` da.

## Yozish endi tabiiy

Yang(i) alifboda yozish **mexanik qiyinchiliklardan qutiladi**:

```
xo'ja   →  xöja
```

Bunda `kh` yozuvi kerak emas — `x` o'zbek lotinida alohida harf (خ), `o'`
esa `ö` ga aylanadi. Ya'ni:

- `xo'ja` → `xöja` (oddiy, bir belgidan iborat yozuv)
- `khoja` / `kho-ja` kabi **chegirmalar** kerak bo'lmaydi
- natija: **imloviy xatolar kamayadi**, o'zbekcha matn tabiiy yoziladi

> **Brendinglar istisno.** Loyihaning o'z nomi ("kho-ja") — brend, u
> o'zgartirilmaydi. Qoida matndagi so'zlarga qo'llanadi, nomlarga emas;
> vosita brendni ham "tuzatishi" kerak emas (u buni bilmaydi va
> bilmasligi kerak).

Bu bizning mahsulotimizning asosiy va'di: foydalanuvchi eski yozuvda
yozadi (`o'zbek`, `g'isht`, `shahar`, `xo'ja`) — tizim yangi alifboga
o'zgartiradi va natija **boshqacha ko'rinmaydi**: hech qachon oraliq
`o'zbek` ko'rinishi, hech qanday "bekor qilish" oynasi yo'q.

## Nima qilmoqchiligimiz (2026-2027)

1. **Barcha platforma** — Windows, macOS, Linux (Wayland), keyin Android/iOS.
2. **OS til ro'yxatida** — "O'zbek (Yangi)" kabi ko'rinish (Windows: TSF
   matn xizmati; Linux: IBus engine). Foydalanuvchi o'zi tanlaydi.
3. **Ikki qatlamli konvertatsiya** — darhol (`o'` → `ö`) va so'z chegarasida
   (tutuq belgisi tiklash, `sh`/`ch` → `ş`/`ç`).
4. **Tugma (toggle)** — `Ctrl+Alt+Y` va tray ikonkasi: bir bosish bilan
   o'chiriladi, "klaviatura tilini" almashtirish kabi.
5. **Xato tuzatish** — avtomatik to'g'rilgan so'zni `backspace` bilan
   asl holatga qaytarish mumkin bo'lishi kerak (foydalanuvchi ko'rib,
   xato bo'lsa, darhol "yoq" demishi kerak).
6. **Qo'lda kiritilgan apostrofga tegilmaslik** — foydalanuvchi apostrofni
   o'zi qo'ygan bo'lsa (kursor bilan orqaga borib), vosita uni avtomatik
   `ö`/`ğ` ga aylantirmasligi kerak: ba'zi so'zlarda (`yo'l`, `yo'q`)
   apostrof glottal belgi emas.

## Nima uchun bu muhim

Yangi alifbo 2027-yil 22-apreldan kuchga kiradi. Dastur o'sha paytdan
oldin tayyor bo'lishi kerak — aks holda o'zbek interneti va kundalik
yozuv yangi yozuvga **qisman** o'tadi (bir xil so'z boshqa dasturlarda
boshqacha ko'rinadi) va bu aynan eng qimmatli muammo: bir xil so'z
boshqa ko'rinishda bo'lsa, yozish sekinlashadi va xatolar ko'payadi.
