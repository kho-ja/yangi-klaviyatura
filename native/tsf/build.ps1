# Build-only smoke test for the Rust C ABI + MSVC linker.
# Does not register or install a TSF service.
[CmdletBinding()]
param(
    [switch]$EnglishProbe,
    [string]$Configuration = 'Release',
    [string]$Target = 'x86_64-pc-windows-msvc'
)

$ErrorActionPreference = 'Stop'
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
. (Join-Path $repoRoot 'scripts/model-data.ps1')
$buildDir = Join-Path $PSScriptRoot 'out-msvc'
$cargo = (Get-Command cargo -ErrorAction SilentlyContinue).Source
if (-not $cargo) {
    $candidate = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
    if (Test-Path $candidate) { $cargo = $candidate }
}
if (-not $cargo) { throw 'cargo topilmadi (PATH yoki %USERPROFILE%\.cargo\bin\cargo.exe)' }
$cmake = (Get-Command cmake -ErrorAction SilentlyContinue).Source
if (-not $cmake) { throw 'cmake topilmadi; Visual Studio C++ CMake tools yoki CMake o`rnating' }

& $cargo build --manifest-path (Join-Path $repoRoot 'Cargo.toml') --release -p yangi-klaviyatura-core -p yangi-klaviyatura-engine --target $Target
if ($LASTEXITCODE -ne 0) { throw "Rust core/engine build failed ($LASTEXITCODE)" }

if ($EnglishProbe) {
    & $cargo build --manifest-path (Join-Path $repoRoot 'Cargo.toml') --release -p yangi-klaviyatura-windows --lib --target $Target
    if ($LASTEXITCODE) { throw 'TSF UI build failed' }
}
$rustLib = Join-Path $repoRoot "target\$Target\release\yangi_klaviyatura_core.lib"
if (-not (Test-Path $rustLib)) { throw "Rust core static library not found: $rustLib" }
$rustEngineLib = Join-Path $repoRoot "target\$Target\release\yangi_klaviyatura_engine.lib"
if (-not (Test-Path $rustEngineLib)) { throw "Rust engine static library not found: $rustEngineLib" }

$configureArgs = @('-S', $PSScriptRoot, '-B', $buildDir, "-DRUST_CORE_LIB=$rustLib", "-DRUST_ENGINE_LIB=$rustEngineLib")
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
if (Test-Path $vswhere) {
    $vsInstall = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationVersion
    if ($LASTEXITCODE -eq 0 -and $vsInstall) {
        $major = [int]($vsInstall -split '\.')[0]
        $year = switch ($major) {
            18 { 2026 }
            17 { 2022 }
            default { $null }
        }
        if ($year) {
            $generator = "Visual Studio $major $year"
            $cache = Join-Path $buildDir 'CMakeCache.txt'
            # CMake cannot switch generators in an existing cache. Keep the built DLL and data.
            if (Test-Path -LiteralPath $cache) {
                $cached = Get-Content -LiteralPath $cache
                if ($cached -notcontains "CMAKE_GENERATOR:INTERNAL=$generator" -or
                    $cached -notcontains 'CMAKE_GENERATOR_PLATFORM:INTERNAL=x64') {
                    $configureArgs += '--fresh'
                }
            }
            $configureArgs += @('-G', $generator, '-A', 'x64')
        }
    }
}
$configureArgs += "-DYK_ENGLISH_PROBE=$([int]$EnglishProbe.IsPresent)"
& $cmake @configureArgs
if ($LASTEXITCODE -ne 0) { throw "CMake configure failed ($LASTEXITCODE)" }
& $cmake --build $buildDir --config $Configuration
if ($LASTEXITCODE -ne 0) { throw "C++ smoke build failed ($LASTEXITCODE)" }

$smokeTest = Join-Path $buildDir "$Configuration\yangi_klaviyatura_tsf_abi_test.exe"
if (-not (Test-Path $smokeTest)) { throw "ABI smoke test executable not found: $smokeTest" }
& $smokeTest
if ($LASTEXITCODE -ne 0) { throw "ABI runtime smoke test failed ($LASTEXITCODE)" }

# Stage data/ next to the TSF DLL and grant AppContainer read+execute permissions.
$outDir = Join-Path $buildDir $Configuration
$srcDataDir = Join-Path $repoRoot 'target\release\data'
if (Test-KeyboardModel $srcDataDir) {
    $dstDataDir = Join-Path $outDir 'data'
    Copy-KeyboardData $srcDataDir $dstDataDir
    & icacls $dstDataDir /grant '*S-1-15-2-1:(OI)(CI)(RX)' | Out-Null
}
$tsfDll = Join-Path $outDir 'yangi_klaviyatura_tsf.dll'
if (Test-Path $tsfDll) {
    & icacls $tsfDll /grant '*S-1-15-2-1:(RX)' | Out-Null
}

Write-Host 'TSF DLL + ABI smoke build succeeded.' -ForegroundColor Green
