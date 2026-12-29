$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'model-data.ps1')
Push-Location (Join-Path $PSScriptRoot '..')
try {
    $iscc = @("$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe", "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe") |
        Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
    if (!$iscc) { throw 'Inno Setup 6 topilmadi' }
    $version = (Get-Content crates/daemon-windows/Cargo.toml | Select-String '^version = "([0-9.]+)"').Matches[0].Groups[1].Value
    $binary = Test-Path -LiteralPath target/release/data/model.bin -PathType Leaf
    if (!$binary -and !(Test-Path -LiteralPath target/release/data/model.ykmm -PathType Leaf)) { throw 'model.bin yoki model.ykmm topilmadi' }
    cargo build --locked --bin yangi-klaviyatura-windows --release -p yangi-klaviyatura-windows --features desktop
    if ($LASTEXITCODE) { throw 'Desktop build xatosi' }
    $data = New-Item -ItemType Directory -Force target/desktop/data
    foreach ($stale in 'model.bin','suffixes.txt','affixes.txt') {
        $path = Join-Path $data.FullName $stale
        if (Test-Path -LiteralPath $path) { Remove-Item -LiteralPath $path }
    }
    $files = @('lexicon.bin','english_reject.txt','uz_UZ.aff')
    if ($binary) {
        cargo run --locked --release -p yangi-klaviyatura-engine --bin build_mapped -- target/release/data/model.bin target/desktop/data/model.ykmm
        if ($LASTEXITCODE) { throw 'Model xatosi' }
    } else {
        $files += 'model.ykmm'
    }
    foreach ($name in $files) {
        Copy-KeyboardFile (Join-Path $PWD "target/release/data/$name") (Join-Path $data.FullName $name)
    }
    $result = & ./target/release/yangi-klaviyatura-windows.exe --data $data.FullName --selftest "G'isht o'zbekcha " | Out-String
    if ($LASTEXITCODE -or $result -notmatch 'model: yuklangan' -or $result -notmatch 'Ğişt özbekça') { throw "Sinov xatosi $result" }
    Write-Output $result
    cargo run --locked --release -p yangi-klaviyatura-engine --bin build_suggestions -- $data.FullName
    if ($LASTEXITCODE) { throw "Takliflar indeksi xatosi" }
    & $iscc "/DDesktopVersion=$version" /Qp installer/windows/desktop.iss
    if ($LASTEXITCODE) { throw 'Inno Setup xatosi' }
    $name = "Yangi-Klaviyatura-Desktop-Preview-$version.exe"
    $hash = Get-FileHash -Algorithm SHA256 -LiteralPath "target/desktop/$name"
    "$($hash.Hash.ToLowerInvariant())  $name" | Set-Content -Encoding ascii -LiteralPath "target/desktop/$name.sha256.txt"
    $hash
} finally { Pop-Location }
