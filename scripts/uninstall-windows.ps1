# T8 (#9): Windows o'rnatilishini to'liq tozalash.
#
# Ishlatish:
#   pwsh -ExecutionPolicy Bypass -File scripts/uninstall-windows.ps1
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
$id = 'YangiKlaviyatura'
$installDir = Join-Path $env:LOCALAPPDATA $id
$settingsDir = Join-Path $env:APPDATA $id
$runPath = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'

Get-Process -Name 'yangi-klaviyatura-windows' -ErrorAction SilentlyContinue | Stop-Process -Force
Remove-ItemProperty -Path $runPath -Name $id -ErrorAction SilentlyContinue
Remove-Item -LiteralPath $installDir -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -LiteralPath $settingsDir -Recurse -Force -ErrorAction SilentlyContinue

Write-Host "Yangi O'zbek Klaviaturasi va uning sozlamalari tozalandi."
