# Yangi O'zbek Klaviaturasi (TSF) — Windows o'chirish skripti.
# Admin (yoki `sudo`) bilan ishga tushiring:
#   sudo pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/uninstall-tsf.ps1
[CmdletBinding()]
param(
    [string]$InstallDir = "$env:ProgramFiles\Yangi Klaviatura"
)

$ErrorActionPreference = 'Stop'

$principal = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw "TSF o'chirish uchun Administrator huquqi kerak. 'sudo pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/uninstall-tsf.ps1' bilan ishga tushiring."
}

$dstDll = Join-Path $InstallDir 'yangi_klaviyatura_tsf.dll'
if (Test-Path $dstDll) {
    $proc = Start-Process -FilePath 'regsvr32.exe' -ArgumentList @('/s', '/u', "`"$dstDll`"") -Wait -PassThru
    if ($proc.ExitCode -ne 0) {
        Write-Warning "regsvr32 /u ExitCode=$($proc.ExitCode)"
    }
}

if (Test-Path $InstallDir) {
    try {
        Remove-Item -Recurse -Force $InstallDir -ErrorAction Stop
        Write-Host "O'chirildi: $InstallDir" -ForegroundColor Green
    } catch {
        Write-Warning "Ba'zi fayllar ochiq dasturlar tomonidan band — Windows qayta ishga tushgach '$InstallDir' ni o'chirishingiz mumkin."
    }
} else {
    Write-Host "O'rnatilgan katalog topilmadi: $InstallDir" -ForegroundColor Yellow
}
