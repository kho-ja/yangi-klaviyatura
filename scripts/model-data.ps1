# Keep the build and install directories consistent when the model format changes.
function Test-KeyboardModel([string]$Directory) {
    return (Test-Path -LiteralPath (Join-Path $Directory 'model.bin') -PathType Leaf) -or
           (Test-Path -LiteralPath (Join-Path $Directory 'model.ykmm') -PathType Leaf)
}

function Copy-KeyboardFile([string]$SourceFile, [string]$TargetFile) {
    $tmp = "$TargetFile.tmp.$PID"
    try {
        $inputFile = [IO.File]::OpenRead($SourceFile)
        try {
            $outputFile = [IO.File]::Open($tmp, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write)
            try {
                $inputFile.CopyTo($outputFile)
                $outputFile.Flush($true)
            } finally { $outputFile.Dispose() }
        } finally { $inputFile.Dispose() }
        [IO.File]::Move($tmp, $TargetFile, $true)
    } finally {
        if (Test-Path -LiteralPath $tmp) { Remove-Item -LiteralPath $tmp }
    }
}

function Copy-KeyboardData([string]$Source, [string]$Destination) {
    New-Item -ItemType Directory -Force -Path $Destination | Out-Null
    foreach ($file in Get-ChildItem -LiteralPath $Source -File) {
        $path = Join-Path $Destination $file.Name
        Copy-KeyboardFile $file.FullName $path
    }
    if (((Test-Path "$Source/lexicon.bin") -or (Test-Path "$Source/lexicon.txt")) -and
        !(Test-Path "$Source/suggestions.bin") -and (Test-Path "$Destination/suggestions.bin")) {
        Remove-Item -LiteralPath "$Destination/suggestions.bin"
    }
    # An older preferred file would mask the newly staged fallback.
    foreach ($pair in @(@('model.bin', 'model.ykmm'), @('lexicon.bin', 'lexicon.txt'),
                       @('suffixes.txt', 'affixes.txt'), @('suffixes.txt', 'uz_UZ.aff'), @('affixes.txt', 'uz_UZ.aff'))) {
        $preferred = Join-Path $Destination $pair[0]
        if ((Test-Path -LiteralPath (Join-Path $Source $pair[1]) -PathType Leaf) -and
            !(Test-Path -LiteralPath (Join-Path $Source $pair[0]) -PathType Leaf) -and
            (Test-Path -LiteralPath $preferred -PathType Leaf)) {
            Remove-Item -LiteralPath $preferred
        }
    }
}
