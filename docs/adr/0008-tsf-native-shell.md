# TSF qobig'i: C++ COM, qoidalar: Rust

T9 bilan oldingi daemon-only qarori (ADR-0001) kengayadi: Windows'da haqiqiy
til ro'yxati UX'i uchun Text Services Framework qobig'i qo'shiladi. Bu native
COM API; qobiq C++ bo'ladi, lekin alifbo qoidalari va model Rust kodida qoladi.

Hook daemon olib tashlanmaydi: u TSF bo'lmagan dasturlar uchun zaxira va
Linux/macOS portlari uchun umumiy yo'l bo'lib qoladi.

TSF DLL va uning profili faqat Windows SDK/Visual Studio muhitida to'liq
kompilyatsiya va Win+Space sinovidan keyin tarqatiladi. Ungacha qisman COM DLL
chiqarilmaydi — noto'g'ri registratsiya foydalanuvchi til ro'yxatini buzishi
mumkin.
