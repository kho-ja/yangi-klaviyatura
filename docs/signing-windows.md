# Windows kod imzosi va antivirus ishonchi (T10)

## Hozirgi holat

- EXE ichida versiya pasporti bor: kompaniya, tavsif, MIT litsenziyasi, versiya `0.1.0`.
- Release build va install/uninstall qadamlari ochiq: `docs/install-windows.md`.
- Imzolash skripti: `scripts/sign-windows.ps1`.
- **Ishlab chiqarish sertifikati hali yo'q** — imzo va AV arizalari bu sababli yuborilmagan.

## Imzolash

OV/EV sertifikat Current User certificate store'da bo'lgach:

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/sign-windows.ps1 `
  -CertificateThumbprint 0123456789ABCDEF0123456789ABCDEF01234567
```

Skript SHA-256 fayl digest, RFC 3161 timestamp va `signtool verify /pa /v` tekshiruvini
majbur qiladi. Sertifikat private key'i, `.pfx` yoki parol **repo, CI log yoki chatga
yozilmaydi**.

Microsoftning 2026-10 dagi ko'rsatmasiga ko'ra production uchun Azure Artifact Signing
(avval Trusted Signing) yoki CA'dan OV code-signing sertifikati ishlatiladi. Yangi imzoli
publisher ham SmartScreen reputatsiyasini vaqt bilan yig'adi; imzo ogohlantirishni bir
kunda kafolatlamaydi. Timestamp sertifikat muddati tugagandan keyin ham imzoni yaroqli
saqlaydi.

## Antivirus soxta pozitiv arizasi

Imzolangan release chiqqach, quyidagini har bir vendor portaliga yuboring:

```text
Mahsulot: Yangi O'zbek Klaviaturasi
Versiya: <versiya>
Publisher: <sertifikat Subject'i>
SHA-256: <Get-FileHash natijasi>
Yuklab olish: <release URL>
Manba kodi: https://github.com/kho-ja/yangi-klaviyatura
Xatti-harakat: global keyboard hook va SendInput faqat O'zbek lotin
alifbosiga real-time konvertatsiya uchun; hech qanday keylog/xotira o'qish/
tarmoq yuborish yo'q. Ctrl+Alt+Y bilan o'chiriladi, tray menyuda Chiqish bor.
```

Ariza yuborilgan vendor, sana, ticket/URL va natijani release changelog'iga yozing.
