# Windows Desktop Preview sinov rejasi

Har bir reliz oldidan build raqami, Windows versiyasi, ilova versiyasi, ekran masshtabi, kutilgan va kuzatilgan natijani yozing. Sinov matnini sun’iy misollar bilan cheklang.

## Avtomatik sinovlar

- [ ] Release ma’lumotlari bilan engine sifat testlarini bajaring. model.bin mavjudligini alohida tekshiring.
- [ ] Mapped indeksni qayta quring. Asl modeldagi barcha unigram va bigram ballarini tekshiring.
- [ ] Desktop testlarini interaktiv Windows sessiyasida bitta oqimda bajaring. T3 Code yozuv maydoniga fokus bering. Sinov vaqtida boshqa oynaga o‘tmang.
- [ ] Har bir DPI qiymatida tanlov foni, matn, pastki qator va sichqoncha koordinatalari mosligini tekshiring.
- [ ] 1, 2, 3 va uzunroq prefikslarda taklif tartibi, eski alifbo, bosh harflar va tutuq belgisi variantlarini tekshiring.

## Haqiqiy ilovalar

- [ ] Notepad va T3 Code’da ozb, ozbek, o'zbekiston, gisht, shahar va ozar yozing. Tab bilan tanlang. Hech bir oldingi belgi o‘chmasin.
- [ ] Word, Chrome, Telegram, VS Code va Windows Terminal uchun alohida moslik jadvali tuzing. Qo‘llanmaydigan maydonda Tab va Enter odatdagidek ishlasin.
- [ ] T3 Code’da oddiy Enter xabar yuborish uchun saqlansin. Strelkadan so‘ng Enter taklifni tanlasin. Sinovni faqat mahalliy sinov chatida bajaring.
- [ ] Esc, Backspace, Shift+Tab, Ctrl+Alt+Y, Ctrl+V, Alt+Tab va sichqoncha bilan fokus almashtirishni sinang. Eskirgan taklif qo‘llanmasin.
- [ ] Parol, URL, email, kod va administrator oynalarida soxta matn bilan tekshiring. Maxfiy maydonda taklif chiqmasin.
- [ ] 100%, 125%, 150%, 200%, ikki monitor, manfiy koordinata, ekran chetlari, uzun so‘z va yorug‘/qorong‘i mavzularni tekshiring.
- [ ] Tray, eski alifbo, takliflarni o‘chirish, Explorer qayta ishga tushishi va sozlamalarning saqlanishini tekshiring.

## Barqarorlik va o‘rnatish

- [ ] 30 daqiqa uzluksiz yozuv, 8 soat bo‘sh turish, uyqudan qaytish va 1000 marta ochish-yopishda RAM, CPU, GDI obyektlari va kechikishni o‘lchang.
- [ ] Toza o‘rnatish, 0.1.3 dan yangilash, ortga qaytish, olib tashlash va TSF profili saqlanishini tekshiring. Bir vaqtda bitta daemon ishlasin.
- [ ] Chiqarishdan oldin matn yo‘qolishi, noto‘g‘ri oynaga yozish, fokus o‘g‘irlash va maxfiy maydondagi xatolarni bartaraf eting.

- [ ] Avvalgi desktop.welcome=true va desktop.intro_v2=true bilan yangilang. Taniştiruv bir marta oçilsin. Tayyor bilan yoping, qayta işga tuşiring va Dastur haqida orqali oçing. Bitta EDIT maydoni bölsin. U faqat Sinov bosqiçida körinsin.
- [ ] Ctrl+Alt+L ni boşib turing. Alifbo bir marta almaşsin. Tray, Yoziş va taniştiruv mos bölsin. Ctrl+Alt+Y holati özgarmasin. Kombinatsiya band bölganda sozlamadan almaştiring.

## 0.1.24 · Birinçi söz

- [ ] Birinçi işga tuşirişda «Salom» animatsiyasi, ovoz, ovozsiz va harakatsiz rejimlarni tekşiring. Animatsiya tugagaç taymer töxtasin.
- [ ] Alifbo bosqiçida Ctrl+Alt+L va tanlov tugmalarini tekşiring. Öçirilgan klaviatura özidan yoqilmasin.
- [ ] Sinov bosqiçida bitta EDIT orqali yozing. Orqaga va oldinga ötib, matn saqlanganini tekşiring. Oyna yopilgaç matn diskka yozilmasin.
- [ ] Söz takliflari, indikator va Windows bilan işga tuşiriş tanlovlarini asosiy sozlamalar bilan soliştiring. Sinovdan söng avvalgi holatni qaytaring.
- [ ] Yakunda yuzça oynadagi tray namunasiga köçsin. Tayyor tugmasi oynani yopsin. Keyingi işga tuşirişda desktop.journey=true taniştiruvni ötkazib yuborsin.
