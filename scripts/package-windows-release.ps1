# Windows rasmiy Setup (.exe) o'rnatgichini yig'adi (Inno Setup 6).
# Ishlatish:
#   pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/package-windows-release.ps1 -Version 0.6.0
[CmdletBinding()]
param(
    [string]$Version = '0.6.0',
    [switch]$SkipBuild
)

$ErrorActionPreference = 'Stop'

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
. (Join-Path $PSScriptRoot 'model-data.ps1')
$releaseRoot = Join-Path $repoRoot 'release'
New-Item -ItemType Directory -Force -Path $releaseRoot | Out-Null

# Locate Inno Setup compiler (ISCC.exe)
$iscc = (Get-Command iscc -ErrorAction SilentlyContinue).Source
if (-not $iscc) {
    $candidates = @(
        (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe'),
        'C:\Program Files (x86)\Inno Setup 6\ISCC.exe',
        'C:\Program Files\Inno Setup 6\ISCC.exe'
    )
    $iscc = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
}
if (-not $iscc) {
    throw "Inno Setup 6 (ISCC.exe) topilmadi. O'rnatish: winget install --id JRSoftware.InnoSetup -e --scope user"
}

if (-not $SkipBuild) {
    Write-Host '[1/2] TSF DLL build qilinmoqda...' -ForegroundColor Cyan
    $tsfOutDll = Join-Path $repoRoot 'native\tsf\out-msvc\Release\yangi_klaviyatura_tsf.dll'
    if (Test-Path $tsfOutDll) {
        $old = "$tsfOutDll.old.$(Get-Date -Format 'HHmmss')"
        try { Move-Item -Force $tsfOutDll $old -ErrorAction Stop } catch {}
    }
    & pwsh -NoProfile -ExecutionPolicy Bypass -File (Join-Path $repoRoot 'native\tsf\build.ps1')
    if ($LASTEXITCODE -ne 0) { throw "TSF build xatosi ($LASTEXITCODE)" }
}

$sourceDir = Join-Path $repoRoot 'native\tsf\out-msvc\Release'
$tsfDll = Join-Path $sourceDir 'yangi_klaviyatura_tsf.dll'
if (-not (Test-Path $tsfDll)) { throw "TSF DLL topilmadi: $tsfDll" }

$dataDir = @(
    (Join-Path $sourceDir 'data'),
    (Join-Path $repoRoot 'target\release\data')
) | Where-Object { Test-KeyboardModel $_ } | Select-Object -First 1
if (-not $dataDir) { throw 'model.bin yoki model.ykmm topilmadi' }

Write-Host "[2/2] Rasmiy Setup.exe yig'ilmoqda (v$Version)..." -ForegroundColor Cyan
$issPath = Join-Path $repoRoot 'installer\windows\yangi-klaviyatura.iss'
& $iscc `
    "/DMyAppVersion=$Version" `
    "/DSourceDir=$sourceDir" `
    "/DDataDir=$dataDir" `
    "/DOutputDir=$releaseRoot" `
    $issPath
if ($LASTEXITCODE -ne 0) { throw "Inno Setup build xatosi ($LASTEXITCODE)" }

$exeName = "Yangi-Ozbek-Klaviaturasi-$Version-Setup.exe"
$exePath = Join-Path $releaseRoot $exeName
$shaPath = Join-Path $releaseRoot "$exeName.sha256.txt"
$hash = (Get-FileHash -Path $exePath -Algorithm SHA256).Hash.ToLowerInvariant()
Set-Content -Path $shaPath -Value "$hash  $exeName" -Encoding ASCII

$sizeMb = [Math]::Round((Get-Item $exePath).Length / 1MB, 2)
Write-Host "Tayyor: $exePath ($sizeMb MB)" -ForegroundColor Green
Write-Host "SHA256: $hash" -ForegroundColor Green
