# RFC-090 section 11 item 2: the Microsoft Japanese input method on a Windows runner, so that the Japanese
# check types through a real one. Windows PowerShell 5.1, administrator (a runner's user is).
#
#   powershell -File scripts/windows-checks/install-japanese.ps1
#
# Adds the language's capabilities (they come from Windows Update: minutes), puts Japanese on the
# user's language list and makes the Japanese input method the one new windows start with. Exits 1,
# saying what is missing, if the layout is not there afterwards: the check then cannot run, and says so.
$ErrorActionPreference = 'Stop'
function Say([string]$m) { Write-Host ('{0}  {1}' -f (Get-Date -Format 'HH:mm:ss'), $m) }

$os = Get-CimInstance Win32_OperatingSystem
Say ('OS: ' + $os.Caption + ' ' + $os.Version)
Say ('language list before: ' + ((Get-WinUserLanguageList | ForEach-Object { $_.LanguageTag + ' [' + ($_.InputMethodTips -join ',') + ']' }) -join '; '))

foreach ($name in @('Language.Basic~~~ja-JP~~~0.0.1.0', 'Language.Fonts.Jpan~~~und-JPAN~~~0.0.1.0')) {
    try {
        $cap = Get-WindowsCapability -Online -Name $name
        Say ($name + ': ' + $cap.State)
        if ($cap.State -ne 'Installed') {
            $r = Add-WindowsCapability -Online -Name $name
            Say ($name + ': installed' + $(if ($r.RestartNeeded) { ', a restart is asked for' } else { '' }))
        }
    }
    catch { Say ($name + ': ' + $_.Exception.Message) }
}

$list = Get-WinUserLanguageList
if (-not ($list | Where-Object { $_.LanguageTag -like 'ja*' })) {
    $ja = New-WinUserLanguageList -Language 'ja-JP'
    $list.Add($ja[0])
    Set-WinUserLanguageList -LanguageList $list -Force
}
Set-WinDefaultInputMethodOverride -InputTip '0411:E0010411'
Start-Sleep -Seconds 3

$after = Get-WinUserLanguageList
Say ('language list after: ' + (($after | ForEach-Object { $_.LanguageTag + ' [' + ($_.InputMethodTips -join ',') + ']' }) -join '; '))
try { Say ('default input method: ' + (Get-WinDefaultInputMethodOverride)) } catch { Say ('default input method: not readable (' + $_.Exception.Message + ')') }
$ja = $after | Where-Object { $_.LanguageTag -like 'ja*' }
if (-not $ja -or -not (($ja.InputMethodTips -join ',') -match '0411:')) {
    Say 'the Japanese input method is not on the language list: the Japanese check cannot run'
    exit 1
}
Say 'the Japanese input method is installed'
exit 0
