# Sozlanadigan Shift zaxira tugmalari

## Qaror

`ş` va `ç` avtomatik `sh`/`ch` qaroridan tashqari to'g'ridan-to'g'ri
yozilishi mumkin. Standart zaxiralar:

- `Shift+X` → `ş`
- `Shift+V` → `ç`

Ular odatda katta harf yozish uchun kam ishlatiladigan tugmalar bo'lgani uchun
tanlandi. Foydalanuvchi `%APPDATA%\YangiKlaviyatura\settings.txt` faylida
istalgan `Shift+A..Z`ni `ö`, `ğ`, `ş`, `ç`dan biriga almashtirishi mumkin:

```text
Shift+Q=ö
Shift+W=ğ
Shift+X=ş
Shift+V=ç
```

Fayl yo'q bo'lsa daemon uni standart qiymatlar bilan yaratadi; shu sabab
o'zgarish keyingi ishga tushishda saqlanadi. Tray interfeysi (T7) keyinchalik
aynan shu sozlamani tahrirlaydi.

## Ziddiyatdan himoya

- Faqat daemon yoqilgan va **Ctrl/Alt bosilmagan** holda ishlaydi.
- Zaxira tugma ushlanadi va Unicode belgi bevosita yuboriladi; shu hodisada
  `sh`/`ch` yoki apostrof konvertatsiyasi ishlamaydi.
- Dvigatelning so'z holati tozalanadi: keyingi avtomatik qaror zaxira tugma
  bilan oldingi so'zni noto'g'ri birlashtirmaydi.

## Sabab

`sh`/`ch` avtomatik qarori so'z chegarasini kutadi (`shell` va `shahar`ni
ajratish uchun). Foydalanuvchi esa ayrim paytlar `ş`/`ç`ni darhol yozishni
xohlaydi. Bu yo'l ADR-0002 da saqlab qolinishi aytilgan override'ni amalga
oshiradi.
