# TSF tizim reyestrini o‘zgartiradi. Faqat bir martalik GitHub runnerida sinaymiz.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version,
    [Parameter(Mandatory)][string]$RunnerEnvironment
)

$ErrorActionPreference = 'Stop'
if (!$IsWindows -or $env:GITHUB_ACTIONS -ne 'true' -or $RunnerEnvironment -ne 'github-hosted' -or
    ![Environment]::Is64BitProcess -or !$env:RUNNER_TEMP) {
    throw 'Requires a disposable 64-bit GitHub-hosted Windows runner.'
}

$repo = (Resolve-Path "$PSScriptRoot/..").Path
$work = Join-Path $env:RUNNER_TEMP "Yangi RC $([guid]::NewGuid())"
$com = 'HKLM:\SOFTWARE\Classes\CLSID\{A1B2C3D4-E5F6-7890-ABCD-EF1234567890}\InprocServer32'
if (Test-Path -LiteralPath $com) { throw 'Existing TSF registration on runner' }
New-Item -ItemType Directory -Path $work | Out-Null

function Invoke-Inno([string]$Exe, [string]$Log, [string]$Destination) {
    $options = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', "/LOG=`"$Log`"")
    if ($Destination) { $options += @('/SP-', "/DIR=`"$Destination`"") }
    $process = Start-Process -FilePath $Exe -ArgumentList $options -Wait -PassThru
    if ($process.ExitCode -ne 0) {
        if (Test-Path $Log) { Get-Content $Log -Tail 40 }
        throw "$Exe exited with $($process.ExitCode)"
    }
}

function Assert-Payload([string]$Source, [string]$Installed) {
    if ((Get-FileHash -LiteralPath $Source).Hash -ne (Get-FileHash -LiteralPath $Installed).Hash) {
        throw "Installed file differs from build output: $Installed"
    }
}

function Test-Installer([string]$Name, [string]$Setup, [string]$Source, [string]$Data) {
    $dest = Join-Path $work $Name
    $installed = Join-Path $dest (Split-Path $Source -Leaf)
    $uninstaller = Join-Path $dest 'unins000.exe'
    $desktop = $Name -eq 'Desktop'
    $files = @('lexicon.bin', 'uz_UZ.aff', 'english_reject.txt')
    if ($desktop) {
        $files += @('model.ykmm', 'suggestions.bin')
    } else {
        $files += if (Test-Path "$Data/model.bin") { 'model.bin' } else { 'model.ykmm' }
        foreach ($optional in 'suffixes.txt', 'affixes.txt') {
            if (Test-Path "$Data/$optional") { $files += $optional }
        }
    }
    $stale = @('suffixes.txt', 'affixes.txt', 'model.bin') | Where-Object { $_ -notin $files }
    $digest = (Get-Content -LiteralPath "$Setup.sha256.txt" -Raw).Split(' ')[0]
    if ((Get-FileHash -LiteralPath $Setup).Hash -ne $digest) { throw "Invalid checksum for $Setup" }
    try {
        foreach ($pass in 'clean', 'repeat') {
            if ($pass -eq 'repeat') {
                foreach ($file in $stale) {
                    New-Item -Path "$dest/data/$file" -ItemType File -Value 'stale' | Out-Null
                }
            }
            Invoke-Inno $Setup "$work/$Name-$pass.log" $dest
            if (!(Test-Path $uninstaller)) { throw "Missing uninstaller for $Name" }
            Assert-Payload $Source $installed
            foreach ($file in $files) { Assert-Payload "$Data/$file" "$dest/data/$file" }
            foreach ($file in $stale) {
                if (Test-Path "$dest/data/$file") { throw "Stale resource in $Name package: $file" }
            }
            if ($desktop) {
                $result = & $installed --selftest "G'isht o'zbekcha " | Out-String
                if ($LASTEXITCODE -or !$result.Contains("$dest\data\lexicon.bin") -or
                    !$result.Contains('model: yuklangan') -or !$result.Contains('Ğişt özbekça')) {
                    throw "Installed desktop self-test failed: $result"
                }
            } elseif ((Get-Item -LiteralPath $com).GetValue('') -ne $installed) {
                throw 'TSF registration does not point to the installed DLL'
            }
            Write-Host "$Name $pass install passed"
        }
    } finally {
        if (Test-Path $uninstaller) { Invoke-Inno $uninstaller "$work/$Name-uninstall.log" }
    }
    if (Test-Path -LiteralPath $installed) { throw "$Name executable remained after uninstall" }
    if (Test-Path -LiteralPath $com) { throw "Unexpected TSF registration after $Name uninstall" }
    Write-Host "$Name uninstall passed"
}

Test-Installer Desktop "$repo/target/desktop/Yangi-Klaviyatura-Desktop-Preview-$Version.exe" `
    "$repo/target/release/yangi-klaviyatura-windows.exe" "$repo/target/desktop/data"
$tsf = "$repo/native/tsf/out-msvc/Release"
Test-Installer TSF "$repo/release/Yangi-Ozbek-Klaviaturasi-$Version-Setup.exe" `
    "$tsf/yangi_klaviyatura_tsf.dll" "$tsf/data"
