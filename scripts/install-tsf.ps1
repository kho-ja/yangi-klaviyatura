# Yangi O'zbek Klaviaturasi (TSF) — Windows o'rnatish skripti.
# Admin (yoki `sudo`) bilan ishga tushiring:
#   sudo pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/install-tsf.ps1
[CmdletBinding()]
param(
    [string]$InstallDir = "$env:ProgramFiles\Yangi Klaviatura",
    [switch]$Build
)

$ErrorActionPreference = 'Stop'

$principal = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw "TSF ro'yxatdan o'tkazish uchun Administrator huquqi kerak. 'sudo pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/install-tsf.ps1' bilan ishga tushiring."
}

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$bundledDll = Join-Path $PSScriptRoot 'yangi_klaviyatura_tsf.dll'
if (Test-Path $bundledDll) {
    $srcOutDir = $PSScriptRoot
    $srcDll = $bundledDll
} else {
    $srcOutDir = Join-Path $repoRoot 'native\tsf\out-msvc\Release'
    $srcDll = Join-Path $srcOutDir 'yangi_klaviyatura_tsf.dll'

    if ($Build -or -not (Test-Path $srcDll)) {
        Write-Host 'TSF DLL build qilinmoqda...' -ForegroundColor Cyan
        & pwsh -NoProfile -ExecutionPolicy Bypass -File (Join-Path $repoRoot 'native\tsf\build.ps1')
        if ($LASTEXITCODE -ne 0) { throw "TSF build xatosi ($LASTEXITCODE)" }
    }
}
if (-not (Test-Path $srcDll)) {
    throw "TSF DLL topilmadi: $srcDll"
}

$srcDataDir = Join-Path $srcOutDir 'data'
if (-not (Test-Path (Join-Path $srcDataDir 'model.bin'))) {
    $srcDataDir = Join-Path $repoRoot 'target\release\data'
}

New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
$dstDll = Join-Path $InstallDir 'yangi_klaviyatura_tsf.dll'
if (Test-Path $dstDll) {
    $backup = "$dstDll.old.$(Get-Date -Format 'yyyyMMdd-HHmmss')"
    try {
        Move-Item -Force $dstDll $backup -ErrorAction Stop
    } catch {
        Remove-Item -Force $dstDll -ErrorAction SilentlyContinue
    }
}
Copy-Item -Force $srcDll $dstDll

if (Test-Path (Join-Path $srcDataDir 'model.bin')) {
    $dstDataDir = Join-Path $InstallDir 'data'
    New-Item -ItemType Directory -Force -Path $dstDataDir | Out-Null
    Copy-Item -Force -Path (Join-Path $srcDataDir '*') -Destination $dstDataDir
} else {
    Write-Warning "data/model.bin topilmadi — faqat aniq qoidalar (o'->ö, g'->ğ) ishlaydi."
}

# Windows 11 Notepad / UWP / AppContainer ilovalari DLL va data/ ni o'qiy olishi uchun.
& icacls $InstallDir /grant '*S-1-15-2-1:(OI)(CI)(RX)' /T /Q | Out-Null

$proc = Start-Process -FilePath 'regsvr32.exe' -ArgumentList @('/s', "`"$dstDll`"") -Wait -PassThru
if ($proc.ExitCode -ne 0) {
    throw "regsvr32 xatosi (ExitCode=$($proc.ExitCode))"
}

Write-Host "O'rnatildi: $dstDll" -ForegroundColor Green
Write-Host "Win+Space bosib 'O'zbek (Yangi)' klaviaturasini tanlang." -ForegroundColor Green

# Yangi DLL faqat yangi ochilgan jarayonlarga yuklanadi; eski nusxani ushlab
# turgan ochiq ilovalarni foydalanuvchiga ko'rsatamiz.
$holding = @()
foreach ($p in Get-Process) {
    try {
        $matched = $p.Modules | Where-Object { $_.FileName -like '*yangi_klaviyatura_tsf.dll*' }
        if ($matched) {
            $holding += "$($p.ProcessName) (PID $($p.Id))"
        }
    } catch {
        # Tizim va himoyalangan jarayonlarning modullariga kirish cheklangan.
    }
}
if ($holding.Count -gt 0) {
    Write-Host ''
    Write-Host "Diqqat: quyidagi ochiq ilovalar eski DLL nusxasini ushlab turibdi (yangilanishi uchun qayta ishga tushiring):" -ForegroundColor Yellow
    foreach ($item in ($holding | Sort-Object -Unique)) {
        Write-Host "  - $item" -ForegroundColor Yellow
    }
}
