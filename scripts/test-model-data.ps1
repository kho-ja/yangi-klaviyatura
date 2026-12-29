$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'model-data.ps1')

$root = Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString())
$source = Join-Path $root 'source'
$dest = Join-Path $root 'installed'
try {
    New-Item -ItemType Directory -Path $source, $dest -Force | Out-Null
    if (Test-KeyboardModel $source) { throw 'Empty directory selected' }
    Set-Content "$dest/suffixes.txt" old
    Set-Content "$dest/affixes.txt" old
    Set-Content "$source/uz_UZ.aff" current
    Set-Content "$dest/suggestions.bin" old
    Set-Content "$dest/model.bin" old
    Set-Content "$dest/lexicon.bin" old
    Set-Content "$source/model.ykmm" mapped
    Set-Content "$source/lexicon.txt" text
    Copy-KeyboardData $source $dest
    if ((Test-Path "$dest/suffixes.txt") -or (Test-Path "$dest/affixes.txt")) { throw 'Stale suffix list' }
    if (Test-Path "$dest/suggestions.bin") { throw "Stale index" }
    if (!(Test-KeyboardModel $dest) -or (Test-Path "$dest/model.bin") -or
        (Test-Path "$dest/lexicon.bin") -or (Get-Content "$dest/lexicon.txt") -ne 'text') {
        throw 'Older preferred files masked the new package'
    }

    Set-Content "$source/suggestions.bin" new
    Set-Content "$source/model.bin" binary
    Set-Content "$source/lexicon.bin" dictionary
    Copy-KeyboardData $source $dest
    if ((Get-Content "$dest/suggestions.bin") -ne 'new') { throw "Missing index" }
    if ((Get-Content "$dest/model.bin") -ne 'binary' -or
        (Get-Content "$dest/lexicon.bin") -ne 'dictionary') {
        throw 'Preferred files missing'
    }
} finally {
    Remove-Item -LiteralPath $root -Recurse -Force
}
