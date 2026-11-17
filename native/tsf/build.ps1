# Build-only smoke test for the Rust C ABI + MSVC linker.
# Does not register or install a TSF service.
[CmdletBinding()]
param(
    [string]$Configuration = 'Release',
    [string]$Target = 'x86_64-pc-windows-msvc'
)

$ErrorActionPreference = 'Stop'
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$buildDir = Join-Path $PSScriptRoot 'out-msvc'
$cargo = (Get-Command cargo -ErrorAction SilentlyContinue).Source
if (-not $cargo) {
    $candidate = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
    if (Test-Path $candidate) { $cargo = $candidate }
}
if (-not $cargo) { throw 'cargo topilmadi (PATH yoki %USERPROFILE%\.cargo\bin\cargo.exe)' }
$cmake = (Get-Command cmake -ErrorAction SilentlyContinue).Source
if (-not $cmake) { throw 'cmake topilmadi; Visual Studio C++ CMake tools yoki CMake o`rnating' }

& $cargo build --manifest-path (Join-Path $repoRoot 'Cargo.toml') --release -p yangi-klaviyatura-core --target $Target
if ($LASTEXITCODE -ne 0) { throw "Rust core build failed ($LASTEXITCODE)" }

$rustLib = Join-Path $repoRoot "target\$Target\release\yangi_klaviyatura_core.lib"
if (-not (Test-Path $rustLib)) { throw "Rust static library not found: $rustLib" }

$configureArgs = @('-S', $PSScriptRoot, '-B', $buildDir, "-DRUST_CORE_LIB=$rustLib")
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
            $configureArgs += @('-G', "Visual Studio $major $year", '-A', 'x64')
        }
    }
}
& $cmake @configureArgs
if ($LASTEXITCODE -ne 0) { throw "CMake configure failed ($LASTEXITCODE)" }
& $cmake --build $buildDir --config $Configuration
if ($LASTEXITCODE -ne 0) { throw "C++ smoke build failed ($LASTEXITCODE)" }

$smokeTest = Join-Path $buildDir "$Configuration\yangi_klaviyatura_tsf_abi_test.exe"
if (-not (Test-Path $smokeTest)) { throw "ABI smoke test executable not found: $smokeTest" }
& $smokeTest
if ($LASTEXITCODE -ne 0) { throw "ABI runtime smoke test failed ($LASTEXITCODE)" }

Write-Host 'ABI smoke DLL built. It is not a TSF service and must not be registered.' -ForegroundColor Green
