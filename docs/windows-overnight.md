# Windows Desktop Preview 0.1.25

2026-12-24 · Windows 10.0.26300 · x64 GNU · Mahalliy sinov

## Birinçi söz

[Prototip](../installer/windows/first-word-v2.prototype.html) bilan [sinov rejasi](windows-test-plan.md) soliştirildi. Salom, alifbo, sinov, sozlamalar va tray namunasidan iborat beş bosqiç saqlandi. Yakunda «Tayyor» oynani yopadi. Prototipdagi qayta köriş uçun menyudagi «Dastur haqida»dan foydalaniladi.

- Slint atrofdagi matn va animatsiyani çizadi. Sinovda yagona Windows EDIT umumiy hook orqali işlaydi. Bosqiçlar orasida maydon berkitiladi. Matn sozlamalarga yozilmaydi. Faol bölmagan oyna EDIT maydoniga fokus bermaydi.
- Animatsiya taymeri 16 ms oraliqda işlaydi. Harakat öçirilganda yoki animatsiya tugaganda töxtaydi. Mavjud WAV fayllari asinxron ijro etiladi. Oyna yopilganda ovoz töxtaydi.
- Ctrl+Alt+L avvalgi MOD_NOREPEAT bilan alifboni almaştiradi. Band bölsa qo‘lda tanlaş mumkin. Ctrl+Alt+Y yoqiş holatini almaştiradi. Tray va klaviatura orqali özgartirişlar oçiq sozlamalar va taniştiruvda aks etadi.

## Taklif va fokus

- Birinçi harfdan boşlab eng yuqori balli 20 tagacha natija saqlanadi. Oynada beştagacha taklif körinadi. Tor gorizontal panelda ekranga siğganlari körinadi. ↑ va ↓ bilan siljitilganda tanlov va siçqonça bir xil röyxatdan foydalanadi.
- Tab tanlaydi. Enter faqat strelka bilan tanlangandan söng qabul qiladi. Oddiy Enter ilovaga ötadi. Esc, yorliqlar va kursor harakati eskirgan prefiksni tozalaydi.
- Faol maydon identifikatori özgarsa eski söz bekor qilinadi. Windows EDIT uslubi aniqlanmasa, parol yoki faqat öqiş rejimi bölsa konvertatsiya qilinmaydi. Almashtirişdan oldin ruxsat qayta tekşiriladi. Dead key holati saqlanadi.
- Yakka nusxa muteksini yaratib bölmasa daemon töxtaydi. Inno Setup foydalanuvçi doirasida işlaydi, ilovalarni avtomatik yopmaydi va TSF profilini özgartirmaydi.

## Sinov natijalari

- Windows debug va release sinovlarining har birida 19 ta test ötdi. Interaktiv sessiya talab qiladigan 6 ta test ötkazib yuborildi. Slint kadrlaridagi tanlov 100%, 125%, 150%, 175% va 200% masshtabda tekşirildi.
- Release ma’lumotlari bilan engine sifat sinovlarining uçalasi ötdi. model.bin hajmi 4 746 566 bayt. build_mapped 7 934 850 baytli indeksni tekşirdi. Örnatuvçi uçun tayyorlangan katalogda selftest natijasi `G'isht o'zbekcha` → `Ğişt özbekça` böldi.
- Takliflar indeksida 966 706 yozuv bor. Alohida oflayn tekşiruvda `a`, `o`, `ş`, `ç` har biriga 20 tadan natija qaytdi. `ozb` va `ozbekiston` uçun birinçi taklif `özbekiston`, `ozbek` uçun `özbek` yoki eski yozuvda `o'zbek` böldi. `gish` uçun `ğişt` törtinçi, `gisht` uçun birinçi örinda. `ozar` uçun `ozarbayjon` birinçi örinda.
- [Mahalliy örnatuvçi](../target/desktop/Yangi-Klaviyatura-Desktop-Preview-0.1.25.exe) hajmi 12 983 330 bayt. Fayl versiyasi 0.1.25.0, daemon versiyasi 0.1.25. SHA-256 `4D322A876C204E4B9CFCC2BA47682B84C5EE04E361F5656FB9B8A1AFEB160CCC`.

## Tekşirilmagan holatlar

Haqiqiy ilovalarga matn kiritilmadi. Interaktiv sinovlar, jumladan EDIT bilan SendInput, T3 Code, Notepad, Word, Chrome, Telegram, VS Code va Terminal tekşiruvlari qoldi. UIA natijasi keşlanadi. Bitta HWND içida fokus hodisasi yetib kelmasa yoki tekşiruv va SendInput orasida fokus özgarsa xato ehtimoli bor. URL, email, kod va administrator maydonlarida alohida sinov zarur.

Ovoz va animatsiya sezgisi, ikki monitor, uyqudan qaytiş, Explorer qayta işga tuşişi, uzoq yuklama, toza örnatiş, yangilaş, ortga qaytiş va olib taşlaş hali sinalmadi. Örnatuvçi işga tuşirilmadi. Foydalanuvçi sozlamalari özgarmadi.

## 06:44 JST · Windows Desktop Preview 0.1.27
Taniştiruv ovozi, animatsiyasi va körilganlik belgisi umumiy faylda saqlanadi. Fayl yöqolsa qayta yaratiladi. 8 ta sozlamaning 256 kombinatsiyasi vaqtinça faylda tekşirildi. Release 22 test ötdi, 6 interaktiv test ötkazilmadi. Clippy toza. scripts/stress-desktop.py bilan 12 davra × 5 test 10,36 soniyada ötdi (30 soniya çegara). Slint tasvirlari 100–200% miqyosda, sozlamalar, himoyalangan maydon uslublari va takliflar tekşirildi. Bu uzoq muddatli xotira yoki jonli klaviatura sinovi emas.
target/desktop/Yangi-Klaviyatura-Desktop-Preview-0.1.27.exe SHA-256 2e96956fa2d9512715fb53eeb0b066cd53bcc8e4b2010f739935402e1ac07356. scripts/verify-desktop.py orqali paketdan 6 fayl soliştirildi va 71/71 misol ötdi. Ekran qulflangan. Jonli UX, ovoz, örnatiş va yangilaş sinalmadi. Örnatilgan nusxa va quvvat holati özgarmadi.
