$ErrorActionPreference = 'Stop'
Push-Location (Join-Path $PSScriptRoot '..')
try {
    $iscc = @("$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe", "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe") |
        Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
    if (!$iscc) { throw 'Inno Setup 6 topilmadi' }
    $version = (Get-Content crates/daemon-windows/Cargo.toml | Select-String '^version = "([0-9.]+)"').Matches[0].Groups[1].Value
    if (!(Test-Path -LiteralPath target/release/data/model.bin -PathType Leaf)) { throw 'model.bin topilmadi' }
    cargo build --bin yangi-klaviyatura-windows --release -p yangi-klaviyatura-windows --features desktop
    if ($LASTEXITCODE) { throw 'Desktop build xatosi' }
    $data = New-Item -ItemType Directory -Force target/desktop/data
    cargo run --release -p yangi-klaviyatura-engine --bin build_mapped -- target/release/data/model.bin target/desktop/data/model.ykmm
    if ($LASTEXITCODE) { throw 'Model xatosi' }
    foreach ($name in 'lexicon.bin','english_reject.txt','uz_UZ.aff') {
        Copy-Item -LiteralPath "target/release/data/$name" -Destination "$data/$name.tmp" -Force
        [IO.File]::Move("$data/$name.tmp","$data/$name",$true)
    }
    $result = & ./target/release/yangi-klaviyatura-windows.exe --data $data.FullName --selftest "G'isht o'zbekcha " | Out-String
    if ($LASTEXITCODE -or $result -notmatch 'model: yuklangan' -or $result -notmatch 'Ğişt özbekça') { throw "Sinov xatosi $result" }
    Write-Output $result
    cargo run --release -p yangi-klaviyatura-engine --bin build_suggestions -- $data.FullName
    if ($LASTEXITCODE) { throw "Takliflar indeksi xatosi" }
    & $iscc "/DDesktopVersion=$version" /Qp installer/windows/desktop.iss
    if ($LASTEXITCODE) { throw 'Inno Setup xatosi' }
    Get-FileHash -Algorithm SHA256 -LiteralPath "target/desktop/Yangi-Klaviyatura-Desktop-Preview-$version.exe"
} finally { Pop-Location }
