# Yangi Klaviyatura

**Özbekça yozing. Odatdagidek.**

`Do'stim, bugun choyxonada uchrashamizmi?` deb yozing.

**Döstim, bugun çoyxonada uçraşamizmi?**

[![Birinçi söz — videoni köring](docs/assets/birinchi-soz.jpg)](https://github.com/kho-ja/yangi-klaviyatura/releases/download/v0.6.0/birinchi-soz.mp4)

[▶ Birinçi söz · 1:12](https://github.com/kho-ja/yangi-klaviyatura/releases/download/v0.6.0/birinchi-soz.mp4) · [Özbekça subtitrlar](https://github.com/kho-ja/yangi-klaviyatura/releases/download/v0.6.0/birinchi-soz.uz.srt)

## Örnatiş

[Eng sönggi versiyani yuklab oling](https://github.com/kho-ja/yangi-klaviyatura/releases/latest) yoki tizimingizni tanlang.

| Tizim | Qaysi paketni tanlaş kerak? |
|---|---|
| [Windows 10 va 11](docs/install-windows.md) | Desktop Preview uçun tizimga til qöşiş şart emas. `Win + Space` orqali tanlaş uçun TSF versiyasini örnating. |
| [macOS](docs/install-macos.md) | Apple Silicon uçun `.pkg` faylini oçing va **Accessibility** bölimida ruxsat bering. |
| [Linux](docs/install-linux.md) | Ubuntu va Debian uçun `.deb`, boşqa distributivlar uçun `.tar.gz` arxivini tanlang. |

## Birinçi sözingiz

Menyuda **Klaviatura** va **Söz takliflari** yoqilganini tekşiring. Takliflar kompyuteringizdagi luğatdan olinadi. Internet kerak emas.

- `ozb` deb yozing. Birinçi taklifni qabul qiliş uçun `Tab` tugmasini bosing.
- `choyx` deb yozing. ↓ bilan **çoyxonada** sözini tanlang va `Enter` tugmasini bosing. `Esc` röyxatni yopadi.

<p>
  <img src="docs/assets/tray-active.png" width="306" alt="Klaviatura va söz takliflari yoqilgan menyu">
  <img src="docs/assets/popup-choyx-4.png" width="282" alt="Beşta taklifdan çoyxonada tanlangan">
</p>

| Amal | Windows Desktop Preview va Linux | macOS |
|---|---|---|
| Yoqiş yoki öçiriş | `Ctrl + Alt + Y` | `Ctrl + Option + Y` |
| Eski yozuv va yangi alifbo orasida almaşiş | `Ctrl + Alt + L` | `Ctrl + Option + L` |

[Menyu belgilari](docs/identity.md) · [Alifbo qoidalari](docs/research/new-alphabet-rules.md) · [Loyihaga hissa qöşiş](CONTRIBUTING.md)

## Dastur qanday işlaydi?

`o'` va `g'` darhol **ö** va **ğ** ga aylanadi. Böş joy qoldirganingizda `ozbekcha` → **özbekça**, `shahar` → **şahar**, `soch` → **soç** böladi. Notöğri özgargan sözni qaytariş uçun böş joydan keyin `Backspace` tugmasini bosing.

Manba kodini sinaş uçun loyiha papkasida `cargo test` buyruğini bajaring. Model bilan sinaş uçun [ma’lumotlarni tayyorlang](docs/data.md).

[Sinov natijalari](docs/research/spike-results.md) · [Texnik qarorlar](docs/adr/) · [Luğat manbalari](docs/data.md) · [Atamalar](GLOSSARY.md)

<a href="https://slint.dev/"><img src="docs/assets/made-with-slint.png" alt="Made with Slint" width="212"></a>

Dastur kodi MIT litsenziyasi asosida tarqatiladi. Luğat, qöşimçalar röyxati va statistika Özbekça Vikipediya (CC BY-SA 4.0) hamda Uzbek News Dataset (CC BY 4.0) asosida tayyorlangan. Hosilalar CC BY-SA 4.0 asosida tarqatiladi.
