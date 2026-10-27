# T10 (#11): Authenticode imzolash va tekshirish.
#
# Ishlatish (OV/EV sertifikat CurrentUser\My store'da bo'lsa):
#   pwsh -ExecutionPolicy Bypass -File scripts/sign-windows.ps1 -CertificateThumbprint <SHA1>
#
# Sertifikat/kalit repo yoki skriptga hech qachon yozilmaydi.
[CmdletBinding()]
param(
    [Parameter(Mandatory)]
    [ValidatePattern('^[0-9A-Fa-f]{40}$')]
    [string]$CertificateThumbprint,
    [string]$File = (Join-Path $PSScriptRoot '..\target\release\yangi-klaviyatura-windows.exe'),
    [string]$TimestampUrl = 'http://timestamp.digicert.com'
)

$ErrorActionPreference = 'Stop'
$cert = Get-Item "Cert:\CurrentUser\My\$CertificateThumbprint" -ErrorAction SilentlyContinue
if (-not $cert) { throw "Sertifikat CurrentUser\\My store'da topilmadi: $CertificateThumbprint" }
if (-not $cert.HasPrivateKey) { throw 'Sertifikatning private key qismi yo''q.' }
if (-not (Test-Path -LiteralPath $File)) { throw "Fayl topilmadi: $File" }

$signtool = Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\bin\*\x64\signtool.exe' -ErrorAction SilentlyContinue |
    Sort-Object FullName -Descending | Select-Object -First 1 -ExpandProperty FullName
if (-not $signtool) {
    throw 'signtool.exe topilmadi. Windows SDK yoki Azure Artifact Signing Client Tools o''rnating.'
}

& $signtool sign /sha1 $CertificateThumbprint /fd SHA256 /tr $TimestampUrl /td SHA256 $File
if ($LASTEXITCODE -ne 0) { throw "SignTool xatosi: $LASTEXITCODE" }
& $signtool verify /pa /v $File
if ($LASTEXITCODE -ne 0) { throw "Imzo tekshiruvi xatosi: $LASTEXITCODE" }

$signature = Get-AuthenticodeSignature -FilePath $File
if ($signature.Status -ne 'Valid') { throw "PowerShell tekshiruvi: $($signature.Status)" }
Write-Host "Imzo yaroqli: $($signature.SignerCertificate.Subject)"
