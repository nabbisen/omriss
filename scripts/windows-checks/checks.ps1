# RFC-090 section 11: the Windows checks that were the owner's hand steps, run by machine on a Windows
# runner, with real key events into the release binary. Windows PowerShell 5.1.
#
#   powershell -File scripts/windows-checks/checks.ps1 -Exe <omriss.exe> -Out <dir> -Items typing,large
#
# Items (RFC section 11): typing = 1, japanese = 2, large = 3, language = 4.
#   typing    Ctrl+Home in a long section, a sentence at 12, 40 and 60 ms between keys, idle and with
#             the application held to one busy core; Ctrl+S; close; reopen. The file is compared byte
#             for byte. (RELEASE_CHECKLIST "Typing stays where it was typed", step 1.)
#   large     Check J, Windows: a 1 MB and a 100 KB text; the characters reach the file, and "has not
#             reached omriss" never appears at 100 KB.
#   japanese  The Microsoft Japanese input method (install-japanese.ps1 first): a word started at the
#             start of a section, converted with Space, Ctrl+S, and more typing. (Step 2.)
#   language  Check H and step 22: with Japanese the display language, omriss starts in Japanese.
#
# Every item runs on every call; one failing does not stop the next. The exit code is 1 if any item
# failed, or if an item whose result is needed (not `language`) could not run. The results go to
# <dir>/results-*.md, the job's summary, and a log and a screenshot per run in <dir>.
param(
    [Parameter(Mandatory = $true)][string]$Exe,
    [Parameter(Mandatory = $true)][string]$Out,
    [string]$Items = 'typing,large,japanese,language',
    # Busy loops on the one core the application is held to, in the loaded runs (Task 031's slow machine).
    [int]$Loops = 3
)

. (Join-Path $PSScriptRoot 'lib.ps1')

$Exe = (Resolve-Path $Exe).Path
New-Item -ItemType Directory -Force -Path $Out | Out-Null
$Out = (Resolve-Path $Out).Path
$script:Log = Join-Path $Out ('checks-' + (Get-Date -Format 'HHmmss') + '.log')
$work = Join-Path $env:RUNNER_TEMP 'omriss-checks'
if (Test-Path $work) { Remove-Item -Recurse -Force $work }
New-Item -ItemType Directory -Force -Path $work | Out-Null
Set-WebViewPolicy $true      # the DevTools port, to read the page through (lib.ps1)

$Section = 'Edit section text'
$HeadLine = "# Long section`n"
$JaUndo = ([string][char]0x5143 + [char]0x306B + [char]0x623B + [char]0x3059)   # ja: the toolbar's Undo (modoru)
$Sentence = 'The quick brown fox jumps over the lazy dog 0123456789.'
$Refusals = @('has not reached omriss', ([string][char]0x5C4A + [char]0x304B + [char]0x305A))  # English; ja: todo-ka-zu

function New-LongText([int]$Lines) { return ($HeadLine + "`n" + (("lorem ipsum dolor sit amet, consectetur adipiscing elit.`n") * $Lines)) }

# The names on the screen mention the refusal "has not reached omriss" (or its Japanese).
function Get-Refusal {
    $names = Get-AllNames
    foreach ($r in $Refusals) { if ($names.Contains($r)) { return $true } }
    return $false
}

# -- item 1: typing stays where it was typed ----------------------------------

function Test-Typing([int]$Delay, [bool]$Loaded, [int]$Try) {
    $label = ('typing at {0} ms, {1}, try {2}' -f $Delay, $(if ($Loaded) { 'held to one busy core' } else { 'idle' }), $Try)
    $id = ('typing-{0}-{1}-{2}' -f $Delay, $(if ($Loaded) { 'loaded' } else { 'idle' }), $Try)
    $file = Join-Path $work ($id + '.md')
    $original = New-LongText 4000
    Write-Bytes $file $original
    $expected = $original.Insert($HeadLine.Length, $Sentence)
    $load = @()
    try {
        Start-Omriss $Exe $file $Out
        Focus-Field $Section 90
        Start-Sleep -Seconds 2
        if ($Loaded) { $load = Start-Load $Loops; Hold-Core; Start-Sleep -Seconds 2 }
        Send-Chord @('Ctrl', 'Home')
        Start-Sleep -Milliseconds 300
        Send-Text $Sentence $Delay
        Start-Sleep -Seconds $(if ($Loaded) { 12 } else { 5 })
        Send-Chord @('Ctrl', 'S')
        $text = Wait-File $file { param($t) $t -ceq $expected } $(if ($Loaded) { 120 } else { 40 })
        Save-Shot $Out $id
        $refused = $false
        try { $refused = Get-Refusal } catch { }
        if ($Loaded) { Stop-Load $load; $load = @() }
        if ($null -eq $text) {
            $now = Read-Text $file
            Add-Result $label 'FAIL' ('the saved file is not the original with the sentence at the start: ' + (Describe-Difference $expected $now) + $(if ($refused) { '; omriss said the typing had not reached it' } else { '' }))
            return
        }
        Stop-Omriss
        Start-Omriss $Exe $file $Out
        Focus-Field $Section 90
        $again = Read-Text $file
        Stop-Omriss
        if ($again -cne $expected) { Add-Result $label 'FAIL' ('after close and reopen: ' + (Describe-Difference $expected $again)); return }
        Add-Result $label 'pass' 'the sentence is at the start, whole and in order; the file is the original with only it added; the same after close and reopen'
    }
    catch { Add-Result $label 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
    finally { Stop-Load $load; try { Stop-Omriss } catch { } }
}

function Run-Typing {
    # Idle: each speed three times. 0.18.0 loses the start of a sentence at 40 ms about seven times in ten, so a
    # single try would let it through now and then; nine tries do not (round 2: 5 of 7 runs of 0.18.0 failed
    # with one try, and the current code passed every one of its tries).
    foreach ($try in 1, 2, 3) { foreach ($delay in @(12, 40, 60)) { Test-Typing $delay $false $try } }
    foreach ($delay in @(12, 40, 60)) { Test-Typing $delay $true 1 }
}

# -- item 3: check J, Windows -------------------------------------------------

# $new is $original with $typed once, at the end: or at the end before one more line ending.
function Test-Appended([string]$Original, [string]$New, [string]$Typed) {
    $i = $New.IndexOf($Typed, [StringComparison]::Ordinal)
    if ($i -lt 0 -or $New.IndexOf($Typed, $i + 1, [StringComparison]::Ordinal) -ge 0) { return $false }
    $rest = $New.Remove($i, $Typed.Length)
    return ($rest -ceq $Original) -or ($rest -ceq ($Original + "`n"))
}

function Test-Large([string]$Name, [int]$Lines, [string]$Typed, [bool]$Pauses) {
    $label = ('check J, Windows: {0} ({1} lines)' -f $Name, $Lines)
    $file = Join-Path $work $Name
    $original = "# Large input`n`n" + (("lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor.`n") * $Lines)
    Write-Bytes $file $original
    $test = { param($t) Test-Appended $original $t $Typed }
    try {
        Start-Omriss $Exe $file $Out
        Focus-Field $Section 240
        Start-Sleep -Seconds 3
        Send-Chord @('Ctrl', 'End')
        Start-Sleep -Milliseconds 500
        $refused = $false
        if ($Pauses) {
            foreach ($word in ($Typed -split '(?<= )')) {
                Send-Text $word 40
                Start-Sleep -Milliseconds 500
                if (Get-Refusal) { $refused = $true }
            }
        }
        else { Send-Text $Typed 60 }
        Start-Sleep -Seconds 6
        if (Get-Refusal) { $refused = $true }
        Send-Chord @('Ctrl', 'S')
        $text = Wait-File $file $test 90
        Start-Sleep -Seconds 2
        if (Get-Refusal) { $refused = $true }
        Save-Shot $Out ('large-' + $Name)
        if ($refused) { Add-Result $label 'FAIL' 'omriss said the latest typing had not reached it (a false alarm of the guard, or a loss)'; return }
        if ($null -eq $text) { Add-Result $label 'FAIL' 'the typed characters are not in the saved file, once, with nothing else changed'; return }
        Stop-Omriss
        Start-Omriss $Exe $file $Out
        Focus-Field $Section 240
        $again = Read-Text $file
        Stop-Omriss
        if (-not (& $test $again)) { Add-Result $label 'FAIL' 'after close and reopen the typed characters are not in the file'; return }
        Add-Result $label 'pass' 'the characters are in the file, once, and the refusal never appeared; the same after close and reopen'
    }
    catch { Add-Result $label 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
    finally { try { Stop-Omriss } catch { } }
}

function Run-Large {
    Test-Large 'big.md' 13000 'QXZ' $false
    Test-Large 'normal.md' 1300 'The quick brown fox jumps over the lazy dog. ' $true
}

# -- item 2: Japanese through the input method --------------------------------

function Run-Japanese {
    $label = 'Japanese input method: a word at the start of a section, converted, Ctrl+S, and typing on'
    $installed = ''
    try { $installed = (Get-WinUserLanguageList | ForEach-Object { $_.LanguageTag + ':' + ($_.InputMethodTips -join ',') }) -join ' ' } catch { }
    if ($installed -notmatch 'ja') { Add-Result $label 'not-run' ('the Japanese input method is not installed on this runner (' + $installed + ')'); return }
    $file = Join-Path $work 'japanese.md'
    $original = New-LongText 4000
    Write-Bytes $file $original
    $word = ([string][char]0x65E5) + [char]0x672C + [char]0x8A9E            # nihongo, the first candidate for nihongo
    $kana = ([string][char]0x306B) + [char]0x307B + [char]0x3093 + [char]0x3054   # if it was not converted
    $desu = ([string][char]0x3067) + [char]0x3059                           # desu
    $allowed = @(($word + $desu), ($kana + $desu))
    try {
        Enable-JapaneseIme
        Start-Omriss $Exe $file $Out
        Enable-JapaneseIme
        Start-Sleep -Seconds 1
        Write-Log ('keyboard layout of the window: ' + [Win]::LayoutOf($script:Hwnd))
        Focus-Field $Section 90
        Watch-FieldEvents
        Send-Chord @('Ctrl', 'Home')
        Start-Sleep -Milliseconds 300
        [Win]::Key(0x16, $false); [Win]::Key(0x16, $true)     # VK_IME_ON
        Start-Sleep -Milliseconds 700
        Send-Text 'nihongo' 60
        Start-Sleep -Milliseconds 800
        Write-Log ('composing: ' + (Get-FieldHead $Section 40))
        Save-Shot $Out 'japanese-composing'
        Send-Chord @('Space')                                  # convert
        Start-Sleep -Milliseconds 900
        Write-Log ('converted, not yet committed: ' + (Get-FieldHead $Section 40))
        Save-Shot $Out 'japanese-converting'
        # Save while the word is still being composed. A real Ctrl+S cannot be used here: the Microsoft IME
        # takes it for itself while it is composing or converting (it moves its own cursor left), and the page
        # never sees an S: the same in a plain Edge page, and the same in 0.18.0 (round 2, RFC-090 PR 6). So Ctrl
        # is a real key and S is posted to the page's window (Send-CtrlSPosted). The save is proved from the file.
        Send-CtrlSPosted
        Start-Sleep -Seconds 2
        $onDisk = Read-Text $file
        Write-Log ('file on disk after that Ctrl+S: ' + ($onDisk.Substring(0, [Math]::Min(30, $onDisk.Length)) -replace "`n", '\n'))
        Start-Sleep -Seconds 3
        Write-Log ('after Ctrl+S: ' + (Get-FieldHead $Section 40))
        Send-Text 'desu' 60                                    # go on typing
        Start-Sleep -Milliseconds 800
        Send-Chord @('Enter')
        Start-Sleep -Seconds 2
        Write-Log ('after typing on: ' + (Get-FieldHead $Section 40))
        Write-Log ('events seen by the page: ' + (Get-FieldEvents))
        Send-Chord @('Ctrl', 'S')
        $text = Wait-File $file { param($t) $allowed | Where-Object { $t -ceq $original.Insert($HeadLine.Length, $_) } } 40
        Save-Shot $Out 'japanese-saved'
        $now = Read-Text $file
        $hit = $allowed | Where-Object { $now -ceq $original.Insert($HeadLine.Length, $_) }
        if ($hit) {
            $note = if ($hit -ceq $allowed[0]) { 'converted (' + $word + ')' } else { 'NOT converted: the kana arrived whole (' + $kana + ')' }
            Add-Result $label 'pass' ('the word and what was typed after it are at the start of the section, whole and in order; the file is otherwise the original; ' + $note)
        }
        else { Add-Result $label 'FAIL' ('the saved file is not the original with the word and the typing after it at the start: ' + (Describe-Difference $original.Insert($HeadLine.Length, $allowed[0]) $now)) }
    }
    catch { Add-Result $label 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
    finally { try { Stop-Omriss } catch { } }
}

# -- item 4: check H and step 22 ----------------------------------------------

function Get-StartScreenNames {
    Start-Omriss $Exe '' $Out
    try {
        $deadline = (Get-Date).AddSeconds(60)
        $names = ''
        while ((Get-Date) -lt $deadline) {
            $names = Get-AllNames
            if ($names.Contains('Undo') -or $names.Contains($JaUndo)) { break }
            Start-Sleep -Milliseconds 500
        }
        Save-Shot $Out ('language-' + (Get-Date -Format 'HHmmss'))
        return $names
    }
    finally { Stop-Omriss }
}

function Run-Language {
    $label = 'check H and step 22: with Japanese the display language, omriss starts in Japanese'
    $ja = $JaUndo
    try {
        Write-Log ('display languages before, for a fresh process: ' + (Get-FreshLanguages))
        $english = Get-StartScreenNames
        if (-not $english.Contains('Undo')) { Add-Result $label 'FAIL' 'with the runner as it is, the start screen has no English "Undo": the check cannot tell the languages apart'; return }
        # Ways to make a process started now be told "ja-JP", tried in turn until one is (GetUserPreferredUILanguages
        # only names a display language that is installed, so the language pack comes first).
        $after = ''
        $seen = ''
        $how = @(
            @{ Name = 'Set-WinUILanguageOverride'; Do = { Set-WinUILanguageOverride -Language ja-JP } },
            @{ Name = 'PreferredUILanguages in the registry'; Do = {
                New-ItemProperty -Path 'HKCU:\Control Panel\Desktop' -Name 'PreferredUILanguages' -PropertyType MultiString -Value @('ja-JP') -Force | Out-Null } }
        )
        foreach ($m in $how) {
            try { & $m.Do } catch { Write-Log ($m.Name + ' stopped: ' + $_.Exception.Message) }
            Start-Sleep -Seconds 2
            $after = Get-FreshLanguages
            $seen = (& powershell.exe -NoProfile -Command '[System.Globalization.CultureInfo]::CurrentUICulture.Name') -join ''
            Write-Log ('after ' + $m.Name + ', for a fresh process: ' + $after + '; its UI culture: ' + $seen)
            if ($after -match 'ja') { break }
        }
        $japanese = Get-StartScreenNames
        if ($japanese.Contains($ja)) { Add-Result $label 'pass' ('the start screen is in Japanese (' + $ja + ') with no saved preference; in English before the override'); return }
        if ($seen -notmatch '^ja' -and $after -notmatch 'ja') {
            Add-Result $label 'not-run' ('the runner cannot be given a Japanese display language for a fresh launch: after Set-WinUILanguageOverride and a PreferredUILanguages entry in the registry the system still reports "' + $after + '" (a fresh process: "' + $seen + '")')
            return
        }
        Add-Result $label 'FAIL' ('the system reports "' + $after + '" (a fresh process "' + $seen + '") and omriss still starts in English')
    }
    catch { Add-Result $label 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
}

# -- run ----------------------------------------------------------------------

try {
    $wanted = @($Items -split ',' | ForEach-Object { $_.Trim() } | Where-Object { $_ })
    Write-Log ('omriss: ' + $Exe + ' (' + (Get-Item $Exe).Length + ' bytes, sha256 ' + (Get-FileHash $Exe -Algorithm SHA256).Hash + ')')
    Write-Log ('items: ' + ($wanted -join ', '))
    foreach ($item in $wanted) {
        switch ($item) {
            'typing' { Run-Typing }
            'large' { Run-Large }
            'japanese' { Run-Japanese }
            'language' { Run-Language }
            default { throw ('unknown item: ' + $item) }
        }
    }
}
finally { Set-WebViewPolicy $false }
Save-Results $Out

$failed = @($script:Results | Where-Object { $_.Status -eq 'FAIL' })
# An item whose result is needed that could not run is no pass. Only `language` may be not-run.
$blocked = @($script:Results | Where-Object { $_.Status -eq 'not-run' -and $_.Item -notlike 'check H*' })
if ($failed.Count -gt 0 -or $blocked.Count -gt 0) { Write-Log ('{0} failed, {1} could not run' -f $failed.Count, $blocked.Count); exit 1 }
Write-Log 'all items that ran passed'
exit 0
