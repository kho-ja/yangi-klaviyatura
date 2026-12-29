# Yangi o'zbek klaviaturasi

Bu loyiha 2026-yilgi yangi o'zbek alifbosi uchun konvertatsiya tizimi: foydalanuvchi eski yozuvda (o', g', sh, ch) yozadi, tizim uni yangi harflarga (ö, ğ, ş, ç) aylantiradi. Maqsad — barcha platformada (Windows, macOS, Linux, keyin Android/iOS) bitta xil xatti-harakat.

## Terminlar

### Alifbo va yozuv

**Yangi o'zbek alifbosi**:
2026-yil 21-oktabrdagi qonun (OʻRQ-1184) bilan qabul qilingan o'zbek alifbosining lotin yozuvi: **28 ta harf + tutuq belgisi** — `A B D E F G Ğ H I J K L M N O Ö P Q R S Ş Ç T U V X Y Z`. **`c` va `w` harflari yo'q.** Kuchga kirish: 2027-04-22.
_Avoid_: yangi til (bu o'zbek tilining o'zi, tili emas)

**Konvertatsiya qoidasi**:
Mexanik qoida: `o'` → `ö`, `g'` → `ğ`. `sh` va `ch` uchun lug‘at va model qarori hisobga olinadi. Hiatus holatlari ham shu qoidaga bo'ysunadi (`yo'l` → `yöl`, `bo'ladi` → `böladi`). Qonun konvertatsiya qoidasini o'zi belgilamagan — texnik standart ~2026-12-21 gacha chiqadi (ADR-0003).

**Eski yozuv**:
Foydalanuvchi klaviaturada yozayotgan kiritish shakli: o', g', sh, ch.
_Avoid_: eski alifbo (yozuv shakli, alifbo emas)

**Tutuq belgisi**:
Yangi alifboda `oʻ` va `gʻ` harflarining tarkibidagi belgi. Kirishda `o'` (U+0027), `oʼ` (U+02BC) va `oʻ` (U+02BB) shakllari hammasi qabul qilinadi.
_Avoid_: apostrof (bu — eski yozuvdagi belgi, bizning natijamiz emas)

**Tutuq belgisiz yozuv**:
Foydalanuvchining tutuq belgisini tashlab yozishi: `ozbek`, `soz`, `bosh`. Model to'g'rilaydigan asosiy holat; natija **darhol yangi alifboda** chiqadi (`ozbek` → `özbek`), oraliq eski ko'rinish ko'rinmaydi.
_Avoid_: apostrofsiz yozuv

### Konvertatsiya

**Konvertatsiya**:
Eski yozuvdagi ketma-ketlikni yangi alifbo harfiga almashtirish: o' → ö, g' → ğ, sh → ş, ch → ç.

**Avtomatik konvertatsiya**:
Foydalanuvchi yozayotgan vaqtda, darhol (so'z chegarasini kutmasdan) amalga oshiriladigan konvertatsiya. Yangi alifbo harflari matnda paydo bo'lgach, matn keyin o'zgarmaydi.
_Avoid_: word-boundary konvertatsiya, probel bilan konvertatsiya (rad etilgan usul: kechikish hissi beradi)

**Shift-qoida**:
Foydalanuvchi sozlaydigan qo'shimcha tugma kombinatsiyasi — masalan, Shift+x → ş. Avtomatik konvertatsiyaga qo'shimcha sifatida ishlatiladi, ayniqsa sh/ch uchun.
_Avoid_: remap, hotstring

**Lug'at**:
So'zlarni tanib, tutuq belgisini tiklash va chastota bo'yicha farqlash uchun ishlatiladigan so'z ro'yxati (`lexicon.bin` / `lexicon.txt`). Chet el so'zlari (`shell`, `search`), URL va kod identifikatorlari alohida himoya ro'yxati orqali tegilmay qoladi (ADR-0002 tuzatishi, T14).

**Windows Desktop Preview** — joriy klaviatura tartibida ishlaydigan, til profilini talab qilmaydigan daemon. Tray yuzchasi konvertatsiyaning yoqilgan yoki öçirilgan holatini bildiradi. Modelni öçiriş mexanik qoidalarni öçirmaydi.

**Alifboni almaştiriş** — Windows Desktop’da `Ctrl+Alt+L`, macOS’da `Ctrl+Option+L` yangi alifbo va eski yozuvni almaştiradi. Klaviaturani yoqiş yoki öçiriş uchun Windows/Linux’da `Ctrl+Alt+Y`, macOS’da `Ctrl+Option+Y` işlatiladi. Bu ikki tanlov alohida saqlanadi.

### Söz takliflari

**Söz taklifi**:
Yozila boshlagan sözni tugatiş uçun **lug'at**dan tanlangan variant.

**Taklifni tanlaş**:
Röyxatdagi bir **söz taklifi**ni ajratib körsatiş. Matn hali özgarmaydi.

**Taklifni qabul qiliş**:
Yozilayotgan sözni tanlangan **söz taklifi** bilan tugatiş. Heç qaysi variant ajratilmagan bölsa, birinçi taklifni bevosita qabul qiliş mumkin.
