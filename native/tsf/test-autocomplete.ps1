# Faqat mahalliy sinov. Windows til profillarini o'zgartirmaydi.
$ErrorActionPreference = 'Stop'
& "$PSScriptRoot/build.ps1" -EnglishProbe
Push-Location (Join-Path $PSScriptRoot 'out-msvc/Release')
try {
    if (!(Test-Path -LiteralPath 'data/lexicon.bin')) { throw 'data/lexicon.bin topilmadi' }
    & ./yk_panel_test.exe
    if ($LASTEXITCODE) { throw "Slint sinovi: $LASTEXITCODE" }
    & ./yk_host_test.exe
    if ($LASTEXITCODE) { throw "RichEdit sinovi: $LASTEXITCODE" }
} finally {
    Pop-Location
}
