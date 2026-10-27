# T8 (#9): admin huquqisiz Windows o'rnatgich.
#
# Ishlatish (release build'dan):
#   pwsh -ExecutionPolicy Bypass -File scripts/install-windows.ps1
#
# `%LOCALAPPDATA%` va HKCU ishlatilgani sababli administrator kerak emas.
[CmdletBinding()]
param(
    # Release ZIP ichidan ishlatilsa exe skriptning yonida bo'ladi; repo ichidan
    # ishlatilsa odatdagi target/release olinadi.
    [string]$Source = $(if (Test-Path (Join-Path $PSScriptRoot 'yangi-klaviyatura-windows.exe')) { $PSScriptRoot } else { Join-Path $PSScriptRoot '..\target\release' }),
    [switch]$NoStart
)

$ErrorActionPreference = 'Stop'
$appName = 'Yangi O''zbek Klaviaturasi'
$id = 'YangiKlaviyatura'
$installDir = Join-Path $env:LOCALAPPDATA $id
$dataSource = Join-Path $Source 'data'
$exeSource = Join-Path $Source 'yangi-klaviyatura-windows.exe'
$exeTarget = Join-Path $installDir 'yangi-klaviyatura-windows.exe'
$runPath = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'

if (-not (Test-Path -LiteralPath $exeSource)) {
    throw "Release exe topilmadi: $exeSource. Avval cargo build --release -p yangi-klaviyatura-windows ni bajaring."
}
if (-not (Test-Path -LiteralPath $dataSource)) {
    throw "Ma'lumotlar papkasi topilmadi: $dataSource"
}

# Oldingi nusxani to'xtatish — nusxa olishda exe qulflanmasin.
Get-Process -Name 'yangi-klaviyatura-windows' -ErrorAction SilentlyContinue | Stop-Process -Force

New-Item -ItemType Directory -Force -Path $installDir | Out-Null
Copy-Item -LiteralPath $exeSource -Destination $exeTarget -Force
Copy-Item -LiteralPath $dataSource -Destination (Join-Path $installDir 'data') -Recurse -Force

# Qo'shtirnoqlar bo'shliqli yo'llar uchun majburiy.
New-ItemProperty -Path $runPath -Name $id -Value ('"{0}"' -f $exeTarget) -PropertyType String -Force | Out-Null

$passport = & $exeTarget --pasport
Write-Host "$appName o'rnatildi: $installDir"
Write-Host "Windows bilan avtomatik ishga tushish yoqildi."
$passport | ForEach-Object { Write-Host $_ }

if (-not $NoStart) {
    Start-Process -FilePath $exeTarget -WorkingDirectory $installDir
}
