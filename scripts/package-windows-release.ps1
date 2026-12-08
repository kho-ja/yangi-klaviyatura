# Windows release paketini yig'adi: TSF DLL + data/ + bir klikli install.cmd + zaxira hook daemon.
# Ishlatish:
#   pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/package-windows-release.ps1 -Version 0.2.0
[CmdletBinding()]
param(
    [string]$Version = '0.2.0',
    [switch]$SkipBuild
)

$ErrorActionPreference = 'Stop'

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$bundleName = "Yangi-Ozbek-Klaviaturasi-$Version-windows-x86_64"
$releaseRoot = Join-Path $repoRoot 'release'
$bundleDir = Join-Path $releaseRoot $bundleName
$zipPath = Join-Path $releaseRoot "$bundleName.zip"
$shaPath = Join-Path $releaseRoot "$bundleName.sha256.txt"

if (-not $SkipBuild) {
    Write-Host '[1/3] TSF DLL build qilinmoqda...' -ForegroundColor Cyan
    $tsfOutDll = Join-Path $repoRoot 'native\tsf\out-msvc\Release\yangi_klaviyatura_tsf.dll'
    if (Test-Path $tsfOutDll) {
        $old = "$tsfOutDll.old.$(Get-Date -Format 'HHmmss')"
        try { Move-Item -Force $tsfOutDll $old -ErrorAction Stop } catch {}
    }
    & pwsh -NoProfile -ExecutionPolicy Bypass -File (Join-Path $repoRoot 'native\tsf\build.ps1')
    if ($LASTEXITCODE -ne 0) { throw "TSF build xatosi ($LASTEXITCODE)" }

    Write-Host '[2/3] Zaxira hook daemon build qilinmoqda...' -ForegroundColor Cyan
    $cargo = (Get-Command cargo -ErrorAction SilentlyContinue).Source
    if (-not $cargo) { $cargo = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe' }
    & $cargo build --manifest-path (Join-Path $repoRoot 'Cargo.toml') --release -p yangi-klaviyatura-windows
    if ($LASTEXITCODE -ne 0) { throw "Windows daemon build xatosi ($LASTEXITCODE)" }
}

$tsfDll = Join-Path $repoRoot 'native\tsf\out-msvc\Release\yangi_klaviyatura_tsf.dll'
$daemonExe = Join-Path $repoRoot 'target\release\yangi-klaviyatura-windows.exe'
if (-not (Test-Path $tsfDll)) { throw "TSF DLL topilmadi: $tsfDll" }
if (-not (Test-Path $daemonExe)) { throw "Daemon exe topilmadi: $daemonExe" }

$dataSource = @(
    (Join-Path $repoRoot 'native\tsf\out-msvc\Release\data'),
    (Join-Path $repoRoot 'target\release\data')
) | Where-Object { Test-Path (Join-Path $_ 'model.bin') } | Select-Object -First 1
if (-not $dataSource) { throw 'data/model.bin topilmadi (native/tsf/out-msvc/Release/data yoki target/release/data)' }

Write-Host "[3/3] Release paketi yig'ilmoqda: $bundleName" -ForegroundColor Cyan
if (Test-Path $bundleDir) { Remove-Item -Recurse -Force $bundleDir }
if (Test-Path $zipPath) { Remove-Item -Force $zipPath }
New-Item -ItemType Directory -Force -Path $bundleDir | Out-Null
$bundleDataDir = Join-Path $bundleDir 'data'
New-Item -ItemType Directory -Force -Path $bundleDataDir | Out-Null

Copy-Item -Force $tsfDll $bundleDir
Copy-Item -Force $daemonExe $bundleDir
Copy-Item -Force -Path (Join-Path $dataSource '*') -Destination $bundleDataDir
Copy-Item -Force (Join-Path $repoRoot 'scripts\install-tsf.ps1') $bundleDir
Copy-Item -Force (Join-Path $repoRoot 'scripts\uninstall-tsf.ps1') $bundleDir
Copy-Item -Force (Join-Path $repoRoot 'scripts\install-windows.ps1') $bundleDir
Copy-Item -Force (Join-Path $repoRoot 'scripts\uninstall-windows.ps1') $bundleDir

# One-click UAC-elevated CMD wrappers so non-technical users can double-click to install/uninstall.
$installCmd = @'
@echo off
setlocal
net session >nul 2>&1
if %errorlevel% neq 0 (
    powershell -NoProfile -Command "Start-Process -FilePath '%~f0' -Verb RunAs"
    exit /b
)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0install-tsf.ps1"
echo.
pause
'@
$uninstallCmd = @'
@echo off
setlocal
net session >nul 2>&1
if %errorlevel% neq 0 (
    powershell -NoProfile -Command "Start-Process -FilePath '%~f0' -Verb RunAs"
    exit /b
)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0uninstall-tsf.ps1"
echo.
pause
'@
$readmeTxt = @'
Yangi O'zbek Klaviaturasi v__VERSION__ (Windows x64)
=================================================

O'RNATISH (tavsiya etiladi — Windows 11/10 TSF klaviatura):
1. ZIP arxivni biror papkaga chiqarib oling.
2. install.cmd faylini ikki marta bosing (Administrator ruxsatini tasdiqlang).
3. Agar Windows'da "Uzbek (Latin)" tili qo'shilmagan bo'lsa:
   Settings -> Time & Language -> Language & region -> Add a language -> Uzbek (Latin).
4. Win + Space bosib "O'zbek (Yangi)" ni tanlang va yozing!
   - o' -> ö, g' -> ğ darhol o'zgaradi.
   - ozbekcha  -> özbekça , ozgarmayapti  -> özgarmayapti  probel bosganda avtomatik to'g'rilanadi.
   - Avtomatik o'zgargan so'zni qaytarish uchun: probeldan keyin Backspace (2 marta).

O'CHIRISH:
- uninstall.cmd faylini ikki marta bosing.

ZAXIRA REJIM (Admin huquqisiz hook daemon):
- PowerShell'da install-windows.ps1 ni ishga tushiring (Ctrl+Alt+Y bilan yoqib-o'chiriladi).
'@.Replace('__VERSION__', $Version)

Set-Content -Path (Join-Path $bundleDir 'install.cmd') -Value $installCmd -Encoding ASCII
Set-Content -Path (Join-Path $bundleDir 'uninstall.cmd') -Value $uninstallCmd -Encoding ASCII
Set-Content -Path (Join-Path $bundleDir 'README.txt') -Value $readmeTxt -Encoding UTF8

Compress-Archive -Path $bundleDir -DestinationPath $zipPath -CompressionLevel Optimal
$hash = (Get-FileHash -Path $zipPath -Algorithm SHA256).Hash.ToLowerInvariant()
Set-Content -Path $shaPath -Value "$hash  $bundleName.zip" -Encoding ASCII

$sizeMb = [Math]::Round((Get-Item $zipPath).Length / 1MB, 2)
Write-Host "Tayyor: $zipPath ($sizeMb MB)" -ForegroundColor Green
Write-Host "SHA256: $hash" -ForegroundColor Green
