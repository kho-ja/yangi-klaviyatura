# Windows ish stoli ochiq bo'lishi kerak. Faqat vaqtinchalik Edge profilini ishlatadi.
param([string[]]$Scales = @('1','1.25','1.5','1.75','2'))
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
function Test-DesktopUnlocked {
    $focus = [System.Windows.Automation.AutomationElement]::FocusedElement
    if (!$focus -or (Get-Process -Id $focus.Current.ProcessId).Name -in 'LockApp','LogonUI') {
        throw 'Windows ekranini qulfdan chiqaring.'
    }
}
Test-DesktopUnlocked
$edge = (Get-Item 'HKLM:/Software/Microsoft/Windows/CurrentVersion/App Paths/msedge.exe').GetValue('').Trim('"')
$work = New-Item -ItemType Directory -Path (Join-Path $env:TEMP "yk-caret-$([guid]::NewGuid())")
$shell = New-Object -ComObject WScript.Shell
Push-Location (Join-Path $PSScriptRoot '..')
try {
    $argsTest = @('test','--release','-p','yangi-klaviyatura-windows','--features','desktop')
    cargo @argsTest --no-run
    if ($LASTEXITCODE) { throw 'Build xatosi' }
    foreach ($scale in $Scales) {
        if ($scale -notin '1','1.25','1.5','1.75','2') { throw 'Nomaʼlum masshtab' }
        foreach ($value in 'ozbek','') {
            Test-DesktopUnlocked
            $title = "YKProbe-$([guid]::NewGuid())"
            $file = Join-Path $work.FullName "$title.html"
            Set-Content $file "<title>$title</title><textarea id=t style='position:absolute;top:260px;left:40px;font:18px monospace;width:360px;height:90px'>$value</textarea><script>t.focus();t.setSelectionRange(t.value.length,t.value.length);document.title+='-'+devicePixelRatio</script>"
            $url = ([uri]::new($file)).AbsoluteUri
            Start-Process -FilePath $edge -ArgumentList ('--user-data-dir="{0}/edge-{1}" --force-device-scale-factor={1} --no-first-run --no-default-browser-check --app="{2}"' -f $work.FullName,$scale,$url)
            $window = $null
            try {
                for ($i=0; $i -lt 80; $i++) {
                    Start-Sleep -Milliseconds 300
                    $window = Get-Process msedge -ErrorAction SilentlyContinue | Where-Object MainWindowTitle -like "$title-*" | Select-Object -First 1
                    if ($window) { break }
                }
                if (!$window -or $window.MainWindowTitle -ne "$title-$scale") { throw "Edge masshtabi mos emas ($scale)" }
                [void]$shell.AppActivate($window.Id)
                Start-Sleep -Milliseconds 1200
                Test-DesktopUnlocked
                $focus = [System.Windows.Automation.AutomationElement]::FocusedElement
                $root = [System.Windows.Automation.AutomationElement]::FromHandle($window.MainWindowHandle)
                if ($focus.Current.ControlType -ne [System.Windows.Automation.ControlType]::Edit -or !$root.FindFirst([System.Windows.Automation.TreeScope]::Descendants,[System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::HasKeyboardFocusProperty,$true))) { throw 'Edge matn maydonida fokus yoʻq' }
                Write-Output "Edge DPR $scale, matn uzunligi $($value.Length)"
                cargo @argsTest actual_composer_popup -- --ignored --nocapture
                if ($LASTEXITCODE) { throw 'Taklif oynasi sinovdan oʻtmadi' }
            } finally {
                if ($window) { [void]$window.CloseMainWindow() }
            }
        }
    }
} finally { Pop-Location }

