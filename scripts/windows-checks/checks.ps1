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
#   pagelang  RFC-079 section 3.1: <html> carries lang and dir, in each language and after a switch; section 8.1: the
#             user's own text carries lang="" (unknown), and so do the titles in the words of a Document Map drop
#             (RFC-092 section 12 item 4), where the words around them do not; and a language's own name is in its own
#             language in the Settings dialog (RFC-092 section 12.2).
#   settingsdialog  RFC-083 section 15 (0.19.0 item 9): the Settings dialog, opened by its button and by Quick
#             Actions; the language, line wrapping and recent files changed in it, saved, and kept after a restart.
#   textsize  RFC-080 section 11.1.2, 11.2: the text size chosen in Settings: the root and a button grow together,
#             the place in a long text is kept, the next start opens at the size, and what fits at 125, 150, 175 and 200 %.
#   openrecent  RFC-083 section 15, items 6 and 7: Open recent, from its button and from Quick Actions, with the
#             words for an empty list and for remembering off; and the window's size, kept and used at the next start.
#   fit       RFC-079 section 7.5: the layout check's own measurement script, in the real WebView2.
#   layouts   RFC-081 sections 8 and 12.4: Z undoes and Y redoes on four layouts, and the keys the study decided
#             (F1, F6, Shift+F6, F9, Ctrl+, and the text size set) on all five, each judged.
#   toolbar   RFC-080 section 15.1 and 15.2: at 100 % the toolbar is today's (every button, Quick Actions' button inside the
#             window, a second row allowed); at 150 % it is ONE row in both languages, and the buttons that are left are the end of
#             the order of leaving; every threshold of the style sheet is at least the width WebView2 and this machine's fonts need
#             for the buttons that stay; Quick Actions starts with the Toolbar group in the toolbar's own order; and focus is never
#             lost to a button that leaves (the focused button leaves as the window narrows; a dialog closes after its button left).
#   savegap   RFC-093 section 4.7 and 4.6: a save, and then a write of the settings file, do not hold the window. NOT in the default items: run it on a build whose
#             every save stops N ms after its fsync (the workflow's `slow-save-ms`, patched in before the build). The
#             application is asked, with a real click, for something only it can do (open a section's menu) through a save:
#             the answer must come in under 250 ms. (The window's own message pump and UI Automation are logged too: on
#             Windows they answered in 32 ms through a save that held the application, so they cannot gate.) Then a close
#             during a save: the process ends after the save, the file is whole, and no temporary file is left beside it.
#   mappanel  RFC-080 section 15.1 item 3 (PR 2): the Map as a panel in a window of 531 (the default window at 200 %), with the real mouse and keys.
#             In the default items, and a step of its own in the workflow.
#   widepage  RFC-080 section 15.5 (PR 1e), a gate since section 15.14 (PR 4): the page of the real application is as wide as its window and is not
#             scrolled sideways, at every size offered (100, 125, 150, 175 and 200 %), in both languages, Wrap long lines on and off, a long line
#             typed, in the window it opens in and made 864, 720 and 540 wide. In the default items, and a step of its own in the workflow.
#   mapdrop   RFC-092 section 8: a section is moved by dragging its row in the Document Map, with real mouse events
#             (SendInput: the button goes down on a row, the pointer moves over the rows, the button goes up). The file
#             saved afterwards is the truth; a drop on a section's own child is refused, with the reason in the status
#             line; Esc cancels a drag. A build that discards the drop fails the first.
#   keystudy  RFC-081 section 11.3: what the page is told of each candidate and existing key, in five layouts,
#             with Sticky Keys on, and with the Japanese input method idle and composing. Recorded, never judged.
#             Not in the default items (12 minutes): the workflow runs it when started with `key-study`.
#
# Every item runs on every call; one failing does not stop the next. The exit code is 1 if any item
# failed, or if an item whose result is needed (not `language`) could not run. The results go to
# <dir>/results-*.md, the job's summary, and a log and a screenshot per run in <dir>.
param(
    [Parameter(Mandatory = $true)][string]$Exe,
    [Parameter(Mandatory = $true)][string]$Out,
    [string]$Items = 'typing,large,japanese,language,pagelang,fit,reduced,dialog,remote,settings,settingsdialog,openrecent,textsize,colors,writing,clarity,icons,quickactions,toolbar,layouts,mapdrop,mappanel,widepage,measure',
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


# -- RFC-079 section 3.1: the page says its language and direction ----------------
# Read from the real WebView2 page. A screen reader takes its voice from these; what it then says is
# not heard here.
function Get-PageLanguage { return [string](Invoke-Cdp '"lang=" + document.documentElement.getAttribute("lang") + " dir=" + document.documentElement.getAttribute("dir")') }

# Waits for the page to say $Tag, and records what it says either way.
function Test-PageLanguage([string]$Tag, [string]$When) {
    $label = ('lang and dir on the page, ' + $When)
    $want = ('lang=' + $Tag + ' dir=ltr')
    [void](Wait-Js ('document.documentElement.getAttribute("lang") === "' + $Tag + '"') 15)
    $seen = Get-PageLanguage
    if ($seen -ceq $want) { Add-Result $label 'pass' $seen } else { Add-Result $label 'FAIL' ('the page says "' + $seen + '", not "' + $want + '"') }
}

# The language chosen in the running app: the Settings button, then that language's choice in the dialog
# (RFC-083 section 15), then Escape. The choice is used at once, so the page is read after it.
function Switch-Language([string]$Tag) {
    Click-Js '(document.querySelector("#toolbar-settings-btn"))' 20 'the settings button'
    if (-not (Wait-Js 'document.querySelector(".settings-modal")' 15)) { throw 'no settings dialog' }
    Click-Js ('(document.querySelector("input[name=settings-language][value=' + $Tag + ']"))') 20 ('the choice of ' + $Tag)
    Start-Sleep -Milliseconds 500
    Send-Chord @('Escape')
    if (-not (Wait-Js '!document.querySelector(".settings-modal")' 15)) { throw 'the settings dialog stayed' }
    Start-Sleep -Milliseconds 300
}

# RFC-079 section 8.1: the user's own text says it is of no known language. lang="" is "unknown": an
# attribute that is there and empty, which is not the same as none (null). Read from the real WebView2 page,
# on a document with a section inside a section, so that the heading, the editor, the Map's row, the
# breadcrumb, the child card and the file's name are all on the page.
$script:UserTextPlaces = '[".focus-title","textarea.body-editor",".document-map-tree .dx-swdir-label",".breadcrumb .here",".child-card","span.file"]'
function Test-UserTextLanguage([string]$Tag) {
    $label = ('lang is empty on the user text, interface in ' + $Tag)
    $file = Join-Path $work ('userlang-' + $Tag + '.md')
    Write-Bytes $file ("# A title`n`nSome body text.`n`n## Inside`n`nmore`n")
    Start-Omriss $Exe $file $Out -SettingsBytes ($script:Utf8.GetBytes("language = `"$Tag`"`n"))
    if (-not (Wait-Js 'document.querySelector("textarea.body-editor")' 60)) { throw 'no editor on the page' }
    Start-Sleep -Milliseconds 500
    $seen = [string](Invoke-Cdp ('JSON.stringify(' + $script:UserTextPlaces + '.map(function(s){var e=document.querySelector(s);return s+"="+(e?JSON.stringify(e.getAttribute("lang")):"missing");}))'))
    $bad = @(($seen | ConvertFrom-Json) | Where-Object { -not $_.EndsWith('=""') })
    if ($bad.Count -eq 0) { Add-Result $label 'pass' $seen }
    else { Add-Result $label 'FAIL' ('not lang="" : ' + ($bad -join ' ; ') + ' (all: ' + $seen + ')') }
    Save-Shot $Out ('userlang-' + $Tag)
    Stop-Omriss
}

# RFC-092 section 12 item 4 and RFC-079 section 9: the drop's words keep the user's titles in their own language. A section
# is dragged in the Document Map with the real mouse, and the status line is read from the real WebView2 page: each title is
# an element of its own with lang="", and the words around them are in the status line's own element, which has no lang of
# its own and sits under the page's (the interface's).
function Test-DropLanguage([string]$Tag) {
    $label = ('lang is empty on the titles in the drop''s words, interface in ' + $Tag)
    $file = Join-Path $work ('droplang-' + $Tag + '.md')
    Write-Bytes $file ("# One`nx`n`n# Two`ny`n`n# Three`nz`n")
    Start-Omriss $Exe $file $Out -SettingsBytes ($script:Utf8.GetBytes("language = `"$Tag`"`n"))
    if (-not (Wait-Js 'document.querySelectorAll(".dx-swdir-row").length >= 3' 60)) { throw 'the Document Map has no rows' }
    Start-Sleep -Seconds 1
    Invoke-MapDrag 1 3 'after' 'release'
    $seen = [string](Invoke-Cdp '(function(){var r=document.querySelector(".status-routine");if(!r){return JSON.stringify({missing:true});}var c=r.closest("[lang]");return JSON.stringify({own:r.getAttribute("lang"),under:c?c.tagName+"="+c.getAttribute("lang"):"none",theirs:Array.from(r.querySelectorAll(".users-text")).map(function(e){return {lang:e.getAttribute("lang"),text:e.textContent};}),all:r.textContent});})()')
    Save-Shot $Out ('droplang-' + $Tag)
    $got = $seen | ConvertFrom-Json
    $names = @()
    $langs = @()
    foreach ($e in $got.theirs) { $names += $e.text; $langs += ('[' + $e.lang + ']') }
    $bad = @()
    if ($null -ne $got.PSObject.Properties['missing']) { $bad += 'no status line' }
    else {
        if ($names.Count -ne 2) { $bad += ('the titles are not two elements of their own: ' + $seen) }
        elseif ($names[0] -cne 'One' -or $names[1] -cne 'Three') { $bad += ('the elements hold ' + ($names -join ',') + ', not One and Three') }
        if (@($langs | Where-Object { $_ -ne '[]' }).Count -gt 0) { $bad += ('a title is not lang="": ' + ($langs -join ' ')) }
        if ($null -ne $got.own) { $bad += ('the status line has a lang of its own: ' + $got.own) }
        if ($got.under -cne ('HTML=' + $Tag)) { $bad += ('the words sit under ' + $got.under + ', not under the page''s ' + $Tag) }
    }
    if ($bad.Count -eq 0) { Add-Result $label 'pass' ('the status line is "' + $got.all + '": two titles with lang="", the words under ' + $got.under) }
    else { Add-Result $label 'FAIL' ($bad -join ' ; ') }
    Stop-Omriss
}

# RFC-092 section 12.2 and RFC-079 section 9: a language's own name is in its own language. The Settings dialog is opened in the
# real WebView2 page, interface in $Tag, and read: each choice names its language in an element with that language's tag
# (English as lang=en, the Japanese name as lang=ja) and its label has no lang of its own; "Same as my computer (currently: ...)"
# holds the detected language's name in an element with that language's tag, and the words around it sit under the page's.
function Test-LanguageNames([string]$Tag) {
    $label = ('a language''s own name is in its own language, interface in ' + $Tag)
    $ja = ([string][char]0x65E5) + [char]0x672C + [char]0x8A9E
    Start-Omriss $Exe '' $Out -SettingsBytes ($script:Utf8.GetBytes("language = `"$Tag`"`n"))
    if (-not (Wait-Js 'document.querySelector(".toolbar")' 60)) { throw 'no toolbar on the page' }
    Click-Js '(document.querySelector("#toolbar-settings-btn"))' 20 'the settings button'
    if (-not (Wait-Js 'document.querySelector(".settings-modal")' 15)) { throw 'no settings dialog' }
    Start-Sleep -Milliseconds 500
    $seen = [string](Invoke-Cdp '(function(){var out=[];document.querySelectorAll("input[name=settings-language]").forEach(function(i){var l=i.closest("label");var u=l.closest("[lang]");out.push({value:i.value,own:l.getAttribute("lang"),under:(u?u.tagName+"="+u.getAttribute("lang"):"none"),names:Array.from(l.querySelectorAll(".language-name")).map(function(e){return {lang:e.getAttribute("lang"),text:e.textContent};})});});return JSON.stringify(out);})()')
    Save-Shot $Out ('languagenames-' + $Tag)
    $rows = @()
    foreach ($r in (ConvertFrom-Json -InputObject $seen)) { $rows += $r }
    $bad = @()
    if ($rows.Count -ne 3) { $bad += ('the language group has ' + $rows.Count + ' choices, not 3: ' + $seen) }
    else {
        $want = @(@{ lang = 'en'; text = 'English' }, @{ lang = 'ja'; text = $ja })
        for ($i = 0; $i -lt 2; $i++) {
            $n = @($rows[$i].names)
            if ($n.Count -ne 1) { $bad += ('choice ' + $rows[$i].value + ' has ' + $n.Count + ' names'); continue }
            if ($n[0].lang -cne $want[$i].lang -or $n[0].text -cne $want[$i].text) { $bad += ('choice ' + $rows[$i].value + ' names ' + $n[0].text + ' as lang=' + $n[0].lang) }
        }
        $c = $rows[2]
        $cn = @($c.names)
        if ($cn.Count -ne 1) { $bad += ('the computer''s choice has ' + $cn.Count + ' names') }
        elseif (($cn[0].lang -ceq 'en' -and $cn[0].text -cne 'English') -or ($cn[0].lang -ceq 'ja' -and $cn[0].text -cne $ja) -or ($cn[0].lang -cne 'en' -and $cn[0].lang -cne 'ja')) { $bad += ('the computer''s language is ' + $cn[0].text + ' as lang=' + $cn[0].lang) }
        foreach ($r in $rows) {
            if ($null -ne $r.own) { $bad += ('the label of ' + $r.value + ' has a lang of its own: ' + $r.own) }
            if ($r.under -cne ('HTML=' + $Tag)) { $bad += ('the label of ' + $r.value + ' sits under ' + $r.under + ', not the page''s ' + $Tag) }
        }
    }
    if ($bad.Count -eq 0) { Add-Result $label 'pass' ('en=English, ja=' + $ja + ' and the computer''s language (lang=' + $rows[2].names[0].lang + ') each in an element of its own; the words around them under HTML=' + $Tag) }
    else { Add-Result $label 'FAIL' ($bad -join ' ; ') }
    Send-Chord @('Escape')
    Stop-Omriss
}

function Run-PageLang {
    try {
        foreach ($tag in 'en', 'ja') {
            Start-Omriss $Exe '' $Out -SettingsBytes ($script:Utf8.GetBytes("language = `"$tag`"`n"))
            if (-not (Wait-Js 'document.querySelector(".toolbar")' 60)) { throw 'no toolbar on the page' }
            Test-PageLanguage $tag ('started in ' + $tag)
            Save-Shot $Out ('pagelang-' + $tag)
            Stop-Omriss
        }
        Start-Omriss $Exe '' $Out -SettingsBytes ($script:Utf8.GetBytes("language = `"en`"`n"))
        if (-not (Wait-Js 'document.querySelector(".toolbar")' 60)) { throw 'no toolbar on the page' }
        Switch-Language 'ja'
        Test-PageLanguage 'ja' 'switched from en to ja'
        Switch-Language 'en'
        Test-PageLanguage 'en' 'switched back to en'
        Stop-Omriss
        foreach ($tag in 'en', 'ja') { Test-UserTextLanguage $tag }
        foreach ($tag in 'en', 'ja') { Test-DropLanguage $tag }
        foreach ($tag in 'en', 'ja') { Test-LanguageNames $tag }
    }
    catch { Add-Result 'lang and dir on the page' 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
    finally { try { Stop-Omriss } catch { } }
}


# -- RFC-079 section 7.5: does the page fit in the real WebView2? -----------------
# The script the layout check runs in headless Chromium, run here on views this window can show, with
# the same allow list inside it. The window is the size the application opens at.
$Measure = [IO.File]::ReadAllText((Join-Path $PSScriptRoot '..\..\crates\app\src\tests\layout_check\measure.js'))

# The text size `Run-Fit` is at, in the label of each reading (empty: the size the caller set up by itself).
$script:FitPercent = ''
# The root's font size at 100 %, read by the first pass of `fit` and `widepage`: what the other sizes are held to (a build that does not offer a
# size draws the page at 100 %, and a check that did not look would pass it).
$script:RootAt100 = 0.0

# Is the page at the size the reading says? Returns the words of the fault, or an empty string. At 100 % it records the base.
function Get-SizeFault([int]$percent) {
    $root = [double](Invoke-Cdp 'parseFloat(getComputedStyle(document.documentElement).fontSize)')
    if ($percent -eq 100) { $script:RootAt100 = $root; return '' }
    if ($script:RootAt100 -le 0) { return 'the size at 100 % was not read first' }
    $want = $script:RootAt100 * $percent / 100
    if ([Math]::Abs($root - $want) -gt 0.2) { return ('the page is at ' + $root + ' px, not ' + $want + ' px (' + $percent + ' % of ' + $script:RootAt100 + '): the size is not offered by this build') }
    return ''
}

function Test-Fits([string]$View) {
    Start-Sleep -Seconds 1
    $found = ([string](Invoke-Cdp $Measure)) | ConvertFrom-Json
    $label = ('fit: ' + $View)
    if ($script:FitPercent -ne '') {
        $label = ($label + ' at ' + $script:FitPercent + ' %'); $View = ($View + '-' + $script:FitPercent)
        $fault = Get-SizeFault ([int]$script:FitPercent)
        if ($fault -ne '') { Add-Result $label 'FAIL' $fault; return }
    }
    Save-Shot $Out ('fit-' + $View)
    $size = ('{0}x{1}, {2} boxes' -f $found.width, $found.height, @($found.boxes).Count)
    if (@($found.boxes).Count -eq 0) { Add-Result $label 'FAIL' 'nothing was measured'; return }
    # Targets are judged from RFC-080 PR 5: at least 32 px at 100 %, growing with the text size, 44 px from about 137 %.
    $little = @($found.small)
    if ($little.Count -gt 0) { Add-Result $label 'FAIL' ($size + ': a target under ' + $found.least + ' px: ' + ($little -join '; ')); return }
    if (@($found.findings).Count -eq 0) { Add-Result $label 'pass' ('nothing overflows or is cut off, and every target is at least ' + $found.least + ' px (' + $size + ')') }
    else { Add-Result $label 'FAIL' ($size + ': ' + (@($found.findings) -join '; ')) }
}

function Run-Fit {
    $dir = Join-Path $work 'fit'
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $md = Join-Path $dir 'release-notes.md'
    Write-Bytes $md ("# Release notes for the quarter`n`nThe first paragraph, long enough to wrap in any column of an ordinary window, and then some more words so that it does.`n`n## A section inside with a rather long heading that does not fit the map`n`ntext`n`n# Second`n`n- one`n")
    $json = Join-Path $dir 'value.json'
    # Letters only: a '-' or a '/' is a place to wrap, and a value with one cannot overflow.
    Write-Bytes $json ("{`n  `"url`": `"" + ('averylongvaluewithnoplacetowrap' * 8) + "`"`n}`n")
    # RFC-080 section 15.14: at every size the application offers, one pass of the same views (the default window it opens in).
    foreach ($percent in 100, 125, 150, 175, 200) {
        $script:FitPercent = [string]$percent
        Run-FitAt $percent $md $json
    }
    $script:FitPercent = ''
}

# Is the window narrow for the Map (RFC-080 section 15.1 item 3)? Then the Map is closed behind a strip, and is a panel when it is opened.
function Test-Narrow { return ((Invoke-Cdp '!!(document.querySelector(".body") && document.querySelector(".body").classList.contains("narrow"))') -eq $true) }

# What a person in a narrow window does before the rows of the Map are there: opens the panel (the strip opens it).
function Open-MapIfNarrow {
    if (-not (Test-Narrow)) { return }
    if ((Invoke-Cdp '!!document.querySelector("aside.document-map-pane.as-panel")') -eq $true) { return }
    Click-Js '(document.querySelector(".map-strip"))' 20 'the strip'
    if (-not (Wait-Js 'document.querySelector("aside.document-map-pane.as-panel")' 15)) { throw 'the strip did not open the Map panel' }
    Start-Sleep -Milliseconds 400
}

# The panel, closed by its own Close (a panel that is open covers part of the Writing Area: the views that are not about it are read without it).
function Close-MapIfOpen {
    if ((Invoke-Cdp '!!document.querySelector("aside.document-map-pane.as-panel")') -ne $true) { return }
    Click-Js '(document.querySelector("aside.as-panel .document-map-hide"))' 20 'the Close button of the Map panel'
    if (-not (Wait-Js '!document.querySelector("aside.document-map-pane.as-panel")' 15)) { throw 'the Map panel stayed open' }
}

# The Settings dialog, opened as a person does at this size: by its button where the toolbar still has it, and through Quick Actions where the
# button has left (RFC-080 section 15.2: buttons leave the toolbar whole, and each of them is in Quick Actions). A button that has left is in the
# page and is not drawn, so the question is whether it has a box.
function Open-Settings {
    if ((Invoke-Cdp '(function(){var b=document.querySelector("#toolbar-settings-btn");return !!b && b.getBoundingClientRect().width>0;})()') -eq $true) {
        Click-Js '(document.querySelector("#toolbar-settings-btn"))' 20 'the settings button'
    }
    else {
        Send-Chord @('Ctrl', 'P')
        if (-not (Wait-Js 'document.querySelector(".palette-list")' 15)) { throw 'no quick actions' }
        Send-Text 'Settings' 40
        Start-Sleep -Milliseconds 400
        Send-Chord @('Enter')
    }
    if (-not (Wait-Js 'document.querySelector(".settings-modal")' 15)) { throw 'no settings dialog' }
}

function Run-FitAt([int]$percent, [string]$md, [string]$json) {
    $english = $script:Utf8.GetBytes("language = `"en`"`ntext_size = $percent`n")
    try {
        Start-Omriss $Exe '' $Out -SettingsBytes $english
        if (-not (Wait-Js 'document.querySelector(".welcome")' 60)) { throw 'no welcome screen' }
        Test-Fits 'welcome'
        Stop-Omriss

        Start-Omriss $Exe $md $Out -SettingsBytes $english
        Focus-Field $Section 90
        Test-Fits 'writing'
        Click-Js '(document.querySelector(".btn-preview"))' 20 'the Preview button'
        if (-not (Wait-Js 'document.querySelector(".preview-body")' 15)) { throw 'no preview' }
        Test-Fits 'preview'
        Click-Js '(document.querySelector(".preview-back"))' 20 'the button back from the preview'
        if (-not (Wait-Js 'document.querySelector(".body-editor")' 15)) { throw 'the preview stayed' }
        $item = '([...document.querySelectorAll("[role=menuitem]")].find(function(e){{return e.textContent.trim().indexOf("{0}")===0;}}))'
        # A window that is narrow for the text size (1062 px at 150 %, 1416 px at 200 %) has the Map closed behind its strip: open the panel before reading a row.
        Open-MapIfNarrow
        Click-Js '(document.querySelector(".row-menu-btn"))' 20 'the row menu button'
        if (-not (Wait-Js 'document.querySelector("[role=menu]")' 15)) { throw 'no row menu' }
        Test-Fits 'row-menu'
        Click-Js ($item -f 'Rename') 20 'Rename'
        if (-not (Wait-Js 'document.querySelector(".split-dialog-input")' 15)) { throw 'no title dialog' }
        Test-Fits 'dialog-title'
        Send-Chord @('Escape')
        if (-not (Wait-Js '!document.querySelector(".modal-overlay")' 15)) { throw 'the title dialog stayed' }
        Open-MapIfNarrow
        Click-Js '(document.querySelector(".row-menu-btn"))' 20 'the row menu button again'
        Click-Js ($item -f 'Delete') 20 'Delete'
        if (-not (Wait-Js 'document.querySelector(".modal-overlay")' 15)) { throw 'no delete dialog' }
        Test-Fits 'dialog-delete'
        Send-Chord @('Escape')
        if (-not (Wait-Js '!document.querySelector(".modal-overlay")' 15)) { throw 'the delete dialog stayed' }
        # The views that follow are not about the Map: the panel, if it is open, is closed.
        Close-MapIfOpen
        Send-Chord @('Ctrl', 'F')
        if (-not (Wait-Js 'document.querySelector(".search-input")' 15)) { throw 'no search' }
        Test-Fits 'search'
        Send-Chord @('Escape')
        Send-Chord @('Ctrl', 'P')
        if (-not (Wait-Js 'document.querySelector(".palette-list")' 15)) { throw 'no quick actions' }
        Test-Fits 'quick-actions'
        Send-Chord @('Escape')
        Send-Chord @('Ctrl', 'Backtick')
        if (-not (Wait-Js 'document.querySelector(".raw-pre")' 15)) { throw 'no plain file text' }
        Test-Fits 'file-text'
        Send-Chord @('Ctrl', 'Backtick')
        Open-Settings
        Test-Fits 'settings'
        foreach ($name in 'line_wrapping', 'recent_files') {
            Click-Js ('(document.querySelector("[aria-controls=settings-panel-' + $name + ']"))') 20 ('the disclosure ' + $name)
        }
        if (-not (Wait-Js 'document.querySelector("#settings-remember")' 15)) { throw 'the disclosures did not open' }
        Test-Fits 'settings-open'
        Send-Chord @('Escape')
        if (-not (Wait-Js '!document.querySelector(".settings-modal")' 15)) { throw 'the settings dialog stayed' }
        if (Test-Narrow) {
            # A narrow window has the Map hidden whatever was saved: what is read is the strip, with the panel closed.
            Close-MapIfOpen
            if (-not (Wait-Js 'document.querySelector(".map-strip")' 15)) { throw 'no strip for the closed Map' }
        }
        else {
            Click-Js '(document.querySelector(".document-map-hide"))' 20 'the Hide button'
            if (-not (Wait-Js 'document.querySelector(".body.map-hidden")' 15)) { throw 'the map did not hide' }
        }
        Test-Fits 'map-hidden'
        Stop-Omriss

        # A settings file that cannot be read: the notice, with the long path of the kept file. A file that cannot be read keeps no text size
        # (the application starts at 100 %), so this notice is read at 100 % only; the layout check reads it at every size.
        if ($percent -eq 100) {
            Start-Omriss $Exe $md $Out -SettingsBytes ($script:Utf8.GetBytes("[[[ not toml`n"))
            if (-not (Wait-Js 'document.querySelector(".settings-notice-dismiss")' 60)) { throw 'no notice' }
            Test-Fits 'notice'
            Stop-Omriss
        }
        else {
            Add-Result ('fit: notice at ' + $percent + ' %') 'record' 'a settings file that cannot be read keeps no text size, so this notice is read at 100 % here (and at every size in the layout check); the notice below is the one a file that is read keeps its size for'
        }
        # A value the file has wrong is reset and named, and the rest of the file is used (RFC-083 section 10.2): the text size stays.
        Start-Omriss $Exe $md $Out -SettingsBytes ($script:Utf8.GetBytes("language = `"en`"`ntext_size = $percent`ncolors = `"not a palette`"`n"))
        if (-not (Wait-Js 'document.querySelector(".settings-notice-dismiss")' 60)) { throw 'no notice for a value that is wrong' }
        Test-Fits 'notice-reset'
        Stop-Omriss

        Start-Omriss $Exe $json $Out -SettingsBytes $english
        if (-not (Wait-Js 'document.querySelector(".structured-value-input")' 60)) { throw 'no value on screen' }
        Test-Fits 'json-value'
        Stop-Omriss
    }
    catch { Add-Result ('fit at ' + $percent + ' %') 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
    finally { try { Stop-Omriss } catch { } }
}


# -- the reduced run A-I (RELEASE_CHECKLIST.md), by machine -----------------------
# Files are opened through the real Open dialog, read by UI Automation. Works on COPIES of the tracked
# fixtures. Check D is a record, not a pass or a fail. Check H is not run here (the language item).
# A check that fails stops the run: the checks after it are `not-run`.

$Fix = Join-Path $PSScriptRoot '..\..\crates\core\tests\fixtures'

function Page-Text { return [string](Invoke-Cdp 'document.body.innerText') }
# What the page says that waits for the reader: an error, or a save the disk did not confirm. Since RFC-080 PR 3 such a message stands in the
# region under the breadcrumb, not in the status bar (the bar keeps the routine line), so the words of a refusal are read from the region.
function Waiting-Words { return [string](Invoke-Cdp '(function(){var r=document.querySelector("main .message-region");return r?r.innerText:"";})()') }
function Status-Line { return [string](Invoke-Cdp '(function(){var f=document.querySelector("footer.statusbar");return f?f.innerText:"";})()') }
# The button that opens a child section or value: its first text is the title (a count may follow).
# A row of the Document Map, by its label (a JSON key is a row; so is a heading).
function Row-Js([string]$Title) { return ('Array.from(document.querySelectorAll(".dx-swdir-label")).filter(function(e){return e.textContent.trim()==="' + $Title + '";})[0]') }
function Card-Js([string]$Title) { return ('Array.from(document.querySelectorAll(".child-card")).filter(function(e){return e.firstChild&&e.firstChild.textContent.trim()==="' + $Title + '";})[0]') }

function Run-Reduced {
    $rr = Join-Path $work 'rr'
    New-Item -ItemType Directory -Force -Path $rr | Out-Null
    foreach ($f in 'academic-paper.md', 'structured-sample.json', 'html_content.md') { Copy-Item (Join-Path $Fix $f) (Join-Path $rr $f) -Force }
    $md = Join-Path $rr 'academic-paper.md'
    $json = Join-Path $rr 'structured-sample.json'
    $origMd = Read-Text $md
    $origJson = Read-Text $json
    $baseline = (Get-FileHash (Join-Path $Fix 'academic-paper.md')).Hash + (Get-FileHash (Join-Path $Fix 'structured-sample.json')).Hash + (Get-FileHash (Join-Path $Fix 'html_content.md')).Hash
    Write-Bytes (Join-Path $rr 'raw-html.md') ("# Raw HTML`n`n<b>bold</b>`n`n<table><tr><td>cell</td></tr></table>`n`n<img src=x onerror=""document.title='XSS'"">`n`n[a link](javascript:alert(1))`n")
    $stopped = $false
    $order = @('A', 'B', 'C', 'D', 'E', 'F', 'G', 'I')
    function Check([string]$Letter, [string]$Title, [scriptblock]$Do) {
        if ($stopped) { Add-Result ('reduced run ' + $Letter + ': ' + $Title) 'not-run' 'an earlier check of the run failed'; return }
        try {
            $r = & $Do
            if ($r -is [array]) { $r = $r[-1] }
            Add-Result ('reduced run ' + $Letter + ': ' + $Title) $r.Status $r.Detail
        }
        catch {
            Add-Result ('reduced run ' + $Letter + ': ' + $Title) 'FAIL' ($_.Exception.Message)
            try { Save-Shot $Out ('reduced-' + $Letter + '-failed') } catch { }
            Set-Variable -Name stopped -Value $true -Scope 1
        }
    }
    try {
        Check 'A' 'launch: the toolbar and the Welcome screen; no Document Map until a file is open' {
            Start-Omriss $Exe '' $Out
            if (-not (Wait-Js 'document.querySelector("[role=toolbar]")' 30)) { throw 'no toolbar' }
            if (-not (Wait-Js 'document.querySelector("main.welcome")' 30)) { throw 'no Welcome screen' }
            if (Invoke-Cdp '!!document.querySelector("[aria-label=\"Document Map\"]")') { throw 'a Document Map is there before any file is open' }
            Save-Shot $Out 'reduced-A-launch'
            @{ Status = 'pass'; Detail = 'toolbar and Welcome screen; no Document Map until a file is open (RFC-048)' }
        }
        Check 'B' 'Ctrl+O, academic-paper.md, through the real dialog; the sections are listed' {
            Open-ThroughDialog $md
            if (-not (Wait-Js 'document.querySelector("[aria-label=\"Document Map\"]")' 30)) { throw 'no Document Map after Open' }
            if (-not (Wait-Js ('(function(){var m=document.querySelector("[aria-label=\"Document Map\"]");return m&&m.textContent.indexOf("Abstract")>=0;})()') 20)) { throw 'the Document Map does not list Abstract' }
            $title = Get-WindowTitle
            if ($title -notmatch 'academic-paper\.md') { throw ('the window title is "' + $title + '"') }
            Save-Shot $Out 'reduced-B-opened'
            @{ Status = 'pass'; Detail = ('opened through the native dialog; the Document Map lists the sections; window title "' + $title + '"') }
        }
        Check 'C' 'a word typed in a section, Ctrl+S: saved, only that word differs, nothing unsaved' {
            Click-Js (Card-Js 'Abstract') 30 'the Abstract card'
            Focus-Field $Section 30
            Send-Chord @('Ctrl', 'Home')
            Start-Sleep -Milliseconds 300
            Send-Text 'SMOKE' 40
            Start-Sleep -Seconds 1
            Send-Chord @('Ctrl', 'S')
            $t = Wait-File $md { param($x) Test-Appended $origMd $x 'SMOKE' } 30
            if ($null -eq $t) { throw 'the file does not hold the typed word once, with nothing else changed' }
            if (-not (Wait-Js '(function(){var f=document.querySelector("footer.statusbar");return f&&f.innerText.indexOf("Saved")>=0;})()' 20)) { throw ('the status does not say Saved: "' + (Status-Line) + '"') }
            Start-Sleep -Seconds 2
            if (Invoke-Cdp '!!document.querySelector("footer.statusbar .dirty")') { throw 'the dirty marker is still there after the save' }
            Save-Shot $Out 'reduced-C-saved'
            @{ Status = 'pass'; Detail = 'saved; only the typed word differs from the fixture; Saved shown; no dirty marker left' }
        }
        Check 'D' 'Esc, Ctrl+backtick, Ctrl+F, then typing: a record' {
            $notes = New-Object System.Collections.ArrayList
            function Here { return [string](Invoke-Cdp '(function(){var a=document.activeElement;var h=document.querySelector("h1.focus-title");return "focus on "+(a?a.tagName.toLowerCase()+(a.getAttribute("aria-label")?" ["+a.getAttribute("aria-label")+"]":""):"nothing")+"; heading "+(h?h.textContent.trim().substring(0,40):"none")+"; section text area "+(document.querySelector("textarea")?"open":"closed");})()') }
            Send-Chord @('Escape'); Start-Sleep -Seconds 1
            [void]$notes.Add('Esc from the section editor: ' + (Here)); Save-Shot $Out 'reduced-D1-esc'
            Send-Chord @('Ctrl', 'Backtick'); Start-Sleep -Milliseconds 1500
            [void]$notes.Add('Ctrl+backtick: ' + (Here) + '; plain file text view ' + $(if ((Page-Text) -match 'Plain file text|Plain File Text|Edit the file text') { 'seen' } else { 'not seen' }))
            Send-Chord @('Ctrl', 'Backtick'); Start-Sleep -Milliseconds 1500
            [void]$notes.Add('second Ctrl+backtick: ' + (Here))
            Send-Chord @('Ctrl', 'F'); Start-Sleep -Milliseconds 1500
            [void]$notes.Add('Ctrl+F: ' + (Here) + '; search panel ' + $(if (Invoke-Cdp '!!document.querySelector("[aria-label=\"Search\"],[role=search],.search-panel")') { 'open' } else { 'not found' }))
            Send-Text 'invariant' 40; Start-Sleep -Milliseconds 1500
            [void]$notes.Add('typing straight after Ctrl+F: ' + (Here) + '; page says "' + ((Page-Text) -replace '\s+', ' ' -replace '^(.{0,160}).*$', '$1') + '"')
            Send-Chord @('Escape'); Start-Sleep -Seconds 1
            Save-Shot $Out 'reduced-D-after'
            foreach ($n in $notes) { Write-Log ('  D: ' + $n) }
            @{ Status = 'record'; Detail = ($notes -join ' | ') }
        }
        Check 'E' 'Ctrl+O again, structured-sample.json, in the same process: both duplicate keys are rows' {
            Open-ThroughDialog $json
            if (-not (Wait-Js (Row-Js 'scale') 30)) { throw ('the JSON document has no scale entry; the page says: ' + ((Page-Text) -replace '\s+', ' ')) }
            $dups = [int](Invoke-Cdp ('Array.from(document.querySelectorAll(".dx-swdir-label")).filter(function(e){return e.textContent.trim()==="duplicate";}).length'))
            if ($dups -lt 2) { throw ('the duplicate key is shown ' + $dups + ' time(s), not twice') }
            if (-not (Invoke-Cdp ('!!(' + (Row-Js 'maintainer') + ')'))) { throw 'maintainer is not shown' }
            Save-Shot $Out 'reduced-E-json'
            @{ Status = 'pass'; Detail = ('opened in the same process; "duplicate" is ' + $dups + ' separate rows') }
        }
        Check 'F' 'scale changed to 2500, Ctrl+S, Ctrl+Z, saved again: 1e3 is back in the file; version 1.50 and offset -0 intact' {
            Click-Js (Row-Js 'scale') 30 'the scale row'
            Focus-Field 'Number' 30
            Send-Chord @('Ctrl', 'A')
            Send-Text '2500' 40
            Start-Sleep -Milliseconds 500
            Send-Chord @('Ctrl', 'S')
            $t = Wait-File $json { param($x) $x -ceq $origJson.Replace('1e3', '2500') } 30
            if ($null -eq $t) { throw ('after the save the file is not the fixture with scale 2500: ' + (Describe-Difference $origJson.Replace('1e3', '2500') (Read-Text $json))) }
            if ($t -notmatch '"version": 1\.50' -or $t -notmatch '"offset": -0,') { throw 'a canary changed: version 1.50 or offset -0' }
            Save-Shot $Out 'reduced-F-saved'
            Send-Chord @('Ctrl', 'Z'); Start-Sleep -Seconds 2
            $back = [string](Invoke-Cdp ('(function(){var e=' + (Field-Js 'Number' 'input') + ';return e?e.value:"(no field)";})()'))
            Write-Log ('  F: after Ctrl+Z the field holds "' + $back + '"')
            Send-Chord @('Ctrl', 'S')
            $t2 = Wait-File $json { param($x) $x -ceq $origJson } 30
            if ($null -eq $t2) { throw ('after Ctrl+Z and a second save the file is not the fixture again (field "' + $back + '"): ' + (Describe-Difference $origJson (Read-Text $json))) }
            Save-Shot $Out 'reduced-F-undone'
            @{ Status = 'pass'; Detail = ('saved as 2500 (one line differs; version 1.50 and offset -0 intact); Ctrl+Z, the field holds "' + $back + '"; saved again: the file is the fixture, scale 1e3') }
        }
        Check 'G' 'close and reopen both files: the saved changes are there' {
            Stop-Omriss
            Start-Omriss $Exe $md $Out
            Click-Js (Row-Js 'Abstract') 30 'the Abstract row'
            Focus-Field $Section 30
            $val = [string](Invoke-Cdp '(function(){var e=document.querySelector("textarea");return e?e.value:"";})()')
            if ($val -notmatch 'SMOKE') { throw 'the saved word is not in the reopened section' }
            $n = ([regex]::Matches((Read-Text $md), 'SMOKE')).Count
            if ($n -ne 1) { throw ('SMOKE is in the file ' + $n + ' times') }
            Save-Shot $Out 'reduced-G-md'
            Stop-Omriss
            Start-Omriss $Exe $json $Out
            Click-Js (Row-Js 'scale') 30 'the scale row'
            Focus-Field 'Number' 30
            $num = [string](Invoke-Cdp ((Field-Js 'Number' 'input') + '.value'))
            if ($num -ne '1e3') { throw ('the reopened scale reads "' + $num + '", not 1e3') }
            Save-Shot $Out 'reduced-G-json'
            Stop-Omriss
            @{ Status = 'pass'; Detail = 'both files reopen; the Markdown has the word once; the JSON scale reads 1e3 (after the undo and second save)' }
        }
        Check 'I' 'raw HTML in the preview shows as visible text, never rendered' {
            foreach ($name in 'raw-html.md', 'html_content.md') {
                Start-Omriss $Exe (Join-Path $rr $name) $Out
                if (-not (Wait-Js 'document.querySelector("[aria-label=\"Document Map\"]")' 30)) { throw ($name + ' did not open') }
                Click-Js (Js-ByExactText 'button' 'Preview') 30 'the Preview button'
                if (-not (Wait-Js 'document.querySelector(".preview-body")' 20)) { throw ('no preview body for ' + $name) }
                Start-Sleep -Seconds 2
                $title = Get-WindowTitle
                $pageTitle = [string](Invoke-Cdp 'document.title')
                if ($title -match 'XSS' -or $pageTitle -match 'XSS') { throw ('the onerror payload ran: title "' + $title + '", page title "' + $pageTitle + '"') }
                $live = [int](Invoke-Cdp 'document.querySelectorAll(".preview-body b, .preview-body em, .preview-body table, .preview-body img, .preview-body div, .preview-body script").length')
                $text = [string](Invoke-Cdp 'document.querySelector(".preview-body").textContent')
                if ($live -ne 0) { throw ($name + ': the preview holds ' + $live + ' live element(s) of the file''s markup') }
                if ($name -eq 'raw-html.md' -and ($text -notmatch '<b>bold</b>' -or $text -notmatch '<table>')) { throw ('raw-html.md: the markup is not shown as text: "' + $text + '"') }
                if ($name -eq 'html_content.md' -and $text -notmatch '<em>') { throw 'html_content.md: the <em> is not shown as text' }
                Save-Shot $Out ('reduced-I-' + $name)
                Stop-Omriss
            }
            @{ Status = 'pass'; Detail = 'raw HTML shows as visible text, not rendered (no live b, em, table, img or div in the preview); the window title never became XSS' }
        }
        if (-not $stopped) {
            $after = (Get-FileHash (Join-Path $Fix 'academic-paper.md')).Hash + (Get-FileHash (Join-Path $Fix 'structured-sample.json')).Hash + (Get-FileHash (Join-Path $Fix 'html_content.md')).Hash
            if ($after -ne $baseline) { Add-Result 'reduced run: the tracked fixtures' 'FAIL' 'a tracked fixture changed' } else { Add-Result 'reduced run: the tracked fixtures' 'pass' 'byte-identical to before the run (the run worked on copies)' }
        }
    }
    finally { try { Stop-Omriss } catch { } }
}

# -- the file dialog: open, cancel, Save As with a new name (RFC-091 3.1 item 2) ------------

function Run-Dialog {
    $label = 'file dialog'
    $dir = Join-Path $work 'dialog'
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $src = Join-Path $dir 'source.md'
    $text = "# Dialog`n`nSome words to save under another name.`n"
    Write-Bytes $src $text
    $copy = Join-Path $dir 'saved-as.md'
    if (Test-Path $copy) { Remove-Item $copy -Force }
    try {
        Start-Omriss $Exe '' $Out
        # open
        Open-ThroughDialog $src
        if (-not (Wait-Js 'document.querySelector("[aria-label=\"Document Map\"]")' 30)) { throw 'open: no Document Map after Open' }
        $t1 = Get-WindowTitle
        if ($t1 -notmatch 'source\.md') { throw ('open: the window title is "' + $t1 + '", not source.md') }
        Add-Result ($label + ': open') 'pass' ('the real dialog opened source.md; window title "' + $t1 + '"')
        # cancel
        Send-Chord @('Ctrl', 'O')
        $dlg = Wait-Dialog 30
        Save-Shot $Out 'dialog-open-shown'
        [void][Win]::SetForegroundWindow($dlg)
        Start-Sleep -Milliseconds 500
        Send-Chord @('Escape')
        if (-not (Wait-DialogGone 30)) { throw 'cancel: the dialog did not close' }
        Start-Sleep -Seconds 1
        $t2 = Get-WindowTitle
        if ($t2 -ne $t1) { throw ('cancel: the window title changed from "' + $t1 + '" to "' + $t2 + '"') }
        if ((Read-Text $src) -cne $text) { throw 'cancel: the file changed' }
        # A real cancel says nothing (RFC-089 9.8): no error line, and not the words of a dialog that never opened.
        if (Invoke-Cdp '!!document.querySelector("main .message-region .message-error, footer.statusbar .status-error")') { throw ('cancel: the page shows an error: "' + (Waiting-Words) + ' | ' + (Status-Line) + '"') }
        if ((Page-Text) -match 'could not open') { throw 'cancel: the page says the dialog could not open' }
        Add-Result ($label + ': cancel') 'pass' 'Cancel closed the dialog; the document, its title and the file are as they were'
        # Save As with a new name
        Click-Js (Js-ByExactText 'button' 'Save As\u2026') 20 'the Save As button'
        $dlg = Wait-Dialog 30
        Save-Shot $Out 'dialog-saveas-shown'
        Set-DialogFileName $dlg $copy
        Send-Chord @('Enter')
        if (-not (Wait-DialogGone 30)) { throw 'Save As: the dialog did not close' }
        $got = Wait-File $copy { param($x) $x -ceq $text } 30
        if ($null -eq $got) { throw ('Save As: the new file is missing or differs: ' + $(if (Test-Path $copy) { Describe-Difference $text (Read-Text $copy) } else { 'it does not exist' })) }
        Start-Sleep -Seconds 1
        $t3 = Get-WindowTitle
        if ($t3 -notmatch 'saved-as\.md') { throw ('Save As: the window title is "' + $t3 + '"') }
        if ((Read-Text $src) -cne $text) { throw 'Save As: the original file changed' }
        Add-Result ($label + ': Save As with a new name') 'pass' ('saved-as.md holds the same bytes; the window title became "' + $t3 + '"; the original is untouched')
        # Save As with a name typed without an extension: the dialog adds the default one, the first
        # extension of the first filter (RFC-089 9.2.4; filter_tests.rs guards the rule in the source).
        $bare = Join-Path $dir 'noext'
        foreach ($leftover in $bare, ($bare + '.md')) { if (Test-Path $leftover) { Remove-Item $leftover -Force } }
        Click-Js (Js-ByExactText 'button' 'Save As\u2026') 20 'the Save As button'
        $dlg = Wait-Dialog 30
        Set-DialogFileName $dlg $bare
        Send-Chord @('Enter')
        if (-not (Wait-DialogGone 30)) { throw 'default extension: the dialog did not close' }
        $got2 = Wait-File ($bare + '.md') { param($x) $x -ceq $text } 30
        if ($null -eq $got2) { throw ('default extension: noext.md is missing or differs; noext ' + $(if (Test-Path $bare) { 'exists without an extension' } else { 'does not exist' })) }
        Add-Result ($label + ': Save As, a name without an extension') 'pass' 'noext was saved as noext.md: the default extension is the first extension of the first filter'
    }
    catch { Add-Result $label 'FAIL' ($_.Exception.Message); try { Save-Shot $Out 'dialog-failed' } catch { } }
    finally { try { Stop-Omriss } catch { } }
}

# -- remote images wait for the reader (RFC-064 9e.7; RFC-091 3.2 item 4) --
# A document with the five image kinds. The page's network events (DevTools) are the evidence: nothing
# may be asked for while the images wait, and the remote kinds are asked for once the button is
# pressed. Port 9 has no listener on the runner: the request is made, and refused, which is all that
# is needed; a request that was only *tried* is a request that left the page.

function Run-Remote {
    $label = 'remote images'
    $dir = Join-Path $work 'remote'
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $doc = Join-Path $dir 'doc.md'
    $png = [Convert]::FromBase64String('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==')
    [IO.File]::WriteAllBytes((Join-Path $dir 'local.png'), $png)
    $md = @(
        '# Images', '',
        'An http image: ![an http image](http://127.0.0.1:9/http.png)', '',
        'An https image: ![an https image](https://127.0.0.1:9/https.png)', '',
        'A scheme-relative image: ![a scheme-relative image](//127.0.0.1:9/scheme.png)', '',
        'A backslash image: ![a backslash image](<\\\\127.0.0.1:9\backslash.png>)', '',
        'A relative image: ![a relative image](local.png)', ''
    ) -join "`n"
    Write-Bytes $doc $md
    $remote = '127\.0\.0\.1:9'
    try {
        Start-Omriss $Exe $doc $Out
        [void](Wait-Js 'document.querySelector("[aria-label=\"Document Map\"]")' 30)
        if (-not (Invoke-Cdp ('!!' + (Field-Js 'Edit section text' 'textarea')))) {
            Click-Js (Card-Js 'Images') 15 'the Images card'
        }
        if (-not (Wait-Js (Field-Js 'Edit section text' 'textarea') 30)) { throw 'the section did not open' }
        Enable-CdpNetwork
        Click-Js (Js-ByExactText 'button' 'Preview') 20 'the Preview button'
        if (-not (Wait-Js 'document.querySelector(".preview-body .remote-image")' 30)) { throw 'the preview shows no placeholder' }
        Start-Sleep -Seconds 2
        Save-Shot $Out 'remote-waiting'

        # 0. The page's head turns DNS prefetching off (RFC-064 9f.3). What the engine does on hover is not claimed.
        if (-not (Invoke-Cdp '!!document.querySelector("meta[http-equiv=\"x-dns-prefetch-control\"][content=\"off\"]")')) { throw 'the page head has no x-dns-prefetch-control: off' }
        Add-Result ($label + ': no DNS prefetch') 'pass' 'the head carries x-dns-prefetch-control: off'

        # 1. The placeholders say it in words, with each URL as text; the notice counts four and has the button.
        $page = Page-Text
        foreach ($url in 'http://127.0.0.1:9/http.png', 'https://127.0.0.1:9/https.png', '//127.0.0.1:9/scheme.png', '\\127.0.0.1:9\backslash.png') {
            if ($page.IndexOf($url) -lt 0) { throw ('the placeholder does not show ' + $url + '; the page says: ' + ($page -replace '\s+', ' ')) }
        }
        $placeholders = [int](Invoke-Cdp 'document.querySelectorAll(".preview-body .remote-image").length')
        if ($placeholders -ne 4) { throw ('expected 4 placeholders, found ' + $placeholders) }
        if ($page -notmatch 'This preview has 4 remote images that were not loaded') { throw ('the notice does not count four: ' + ($page -replace '\s+', ' ')) }
        if (-not (Invoke-Cdp '!!document.querySelector(".preview-remote-load")')) { throw 'there is no Load remote images button' }
        Add-Result ($label + ': placeholders') 'pass' 'four remote images each show "Remote image not loaded", their alt text and their URL as text; the notice counts four and offers the button'

        # 2. Nothing was asked for while they wait. Time is given for a request that is slow to start.
        Start-Sleep -Seconds 8
        $early = @(Get-NetRequests $remote)
        if ($early.Count -gt 0) { throw ('the page asked for ' + $early.Count + ' remote image(s) before the button: ' + ($early -join ' ')) }
        Add-Result ($label + ': no request while waiting') 'pass' 'no network request to the image host from the page in 10 s with the preview open'

        # 3. The button: all four kinds are then asked for. This also shows the capture can see a request at all.
        Click-Js '(document.querySelector(".preview-remote-load"))' 15 'the Load remote images button'
        if (-not (Wait-Js 'document.querySelector(".preview-remote-notice") && document.querySelector(".preview-remote-notice").innerText.indexOf("loaded for this document")>=0' 15)) { throw 'the notice did not change to say the images are loaded' }
        $late = @()
        $deadline = (Get-Date).AddSeconds(20)
        while ((Get-Date) -lt $deadline) {
            $late = @(Get-NetRequests $remote)
            if (@($late | Where-Object { $_ -match 'http\.png' }).Count -gt 0 -and @($late | Where-Object { $_ -match 'https\.png' }).Count -gt 0 -and @($late | Where-Object { $_ -match 'scheme\.png' }).Count -gt 0) { break }
            Start-Sleep -Milliseconds 500
        }
        Save-Shot $Out 'remote-loaded'
        $missing = @()
        # The backslash kind is not required: whether a WebView2 page asks for `\\host\x` is the engine's
        # own parsing, recorded below. The classifier makes it wait either way (safe by default).
        foreach ($name in 'http.png', 'https.png', 'scheme.png') {
            if (@($late | Where-Object { $_ -like ('*' + $name) }).Count -eq 0) { $missing += $name }
        }
        if ($missing.Count -gt 0) { throw ('after the button these were not asked for: ' + ($missing -join ', ') + '; the page asked for: ' + ($late -join ' ')) }
        if (Invoke-Cdp '!!document.querySelector(".preview-body .remote-image")') { throw 'a placeholder is still on the page after the button' }
        if (Invoke-Cdp '!!document.querySelector(".preview-remote-load")') { throw 'the button is still there after it was pressed' }
        Add-Result ($label + ': requests after the button') 'pass' ('the page asked for http, https and the scheme-relative image (`//host` became http://host): ' + ($late -join ' '))
        # The sentence that replaced the pressed button has focus (RFC-064 9f.2).
        if (-not (Wait-Js '!!(document.activeElement && document.activeElement.closest(".preview-remote-notice"))' 10)) { throw ('after the button the loaded sentence does not have focus; focus is on: ' + (Invoke-Cdp '(document.activeElement ? document.activeElement.tagName + "." + document.activeElement.className : "nothing")')) }
        Add-Result ($label + ': focus after the button') 'pass' 'the loaded sentence has focus'

        $backslashAsked = @($late | Where-Object { $_ -like '*backslash.png' }).Count -gt 0
        Add-Result ($label + ': the backslash image, once loaded') 'record' ('a page asked the network for the backslash image (`\\host\x`): ' + $backslashAsked + '. It waits like the others either way.')

        # 4. What a relative image shows (RFC-064 9e.8): recorded, not changed here.
        $rel = Invoke-Cdp '(function(){var i=document.querySelector(".preview-body img[src$=\"local.png\"]");if(!i)return "no img element";return "complete="+i.complete+" naturalWidth="+i.naturalWidth;})()'
        Add-Result ($label + ': a relative image, today') 'record' ('the relative image element: ' + $rel + '. Not changed by this item.')

        # 5. Back to the source and Preview again (RFC-064 9e.4, 9f.2): the choice is kept, the sentence is drawn,
        # and it does not take focus, because nothing was pressed.
        Click-Js '(document.querySelector(".preview-back"))' 15 'the Back button'
        if (-not (Wait-Js (Field-Js 'Edit section text' 'textarea') 15)) { throw 'Back did not return to the source' }
        Click-Js (Js-ByExactText 'button' 'Preview') 20 'the Preview button (again)'
        if (-not (Wait-Js 'document.querySelector(".preview-remote-notice")' 15)) { throw 'the preview did not open again' }
        Start-Sleep -Seconds 1
        if (Invoke-Cdp '!!document.querySelector(".preview-body .remote-image")') { throw 'a placeholder is back after Back and Preview' }
        if (Invoke-Cdp '!!document.querySelector(".preview-remote-load")') { throw 'the button is back after Back and Preview' }
        if ((Invoke-Cdp 'document.querySelector(".preview-remote-notice").innerText') -notmatch 'loaded for this document') { throw 'the notice does not say the images are loaded after Back and Preview' }
        if (Invoke-Cdp '!!(document.activeElement && document.activeElement.closest(".preview-remote-notice"))') { throw 'the loaded sentence took focus again with no press' }
        Add-Result ($label + ': back and preview again') 'pass' 'still loaded, no placeholder, no button, and the sentence did not take focus'

    }
    catch { Add-Result $label 'FAIL' ($_.Exception.Message); try { Save-Shot $Out 'remote-failed' } catch { } }
    finally { try { Stop-Omriss } catch { } }
}

# -- settings are never lost silently (RFC-083 10; RFC-091 3 item 5) --
# Three settings files, each started and used: one that is not TOML (the notice names settings.toml.bak,
# which holds the old bytes, still after opening a document and hiding the map; a restart has no notice),
# one with a wrong value (the notice names it; the other values stay), and one held open by another program
# while omriss starts (what is changed meanwhile is written once the lock is gone).

function Same-Bytes([byte[]]$A, [byte[]]$B) {
    if ($A.Length -ne $B.Length) { return $false }
    for ($i = 0; $i -lt $A.Length; $i++) { if ($A[$i] -ne $B[$i]) { return $false } }
    return $true
}

# RFC-083 section 15, items 1, 2, 4, 5: the Settings dialog in the real WebView2, with real clicks and keys.
# Every step reads what the user would see (the page) and what is kept (the file). A build without the
# dialog has no .settings-modal and fails at the first step.
function Run-SettingsDialog {
    $label = 'settings dialog'
    $dir = Join-Path $work 'settingsdialog'
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $doc = Join-Path $dir 'doc.md'
    # One very long line with no break a wrap could not take: it only fits on a line if the field scrolls.
    Write-Bytes $doc ("# Notes`n`n" + (('word ' * 120).TrimEnd()) + "`n")
    $recent = @()
    foreach ($n in 1, 2, 3) {
        $p = Join-Path $dir ('recent' + $n + '.md')
        Write-Bytes $p "# Recent`n"
        $recent += ("'" + $p + "'")
    }
    $start = $script:Utf8.GetBytes("language = `"en`"`nrecent_files = [ " + ($recent -join ', ') + " ]`n")
    $file = Join-Path (Join-Path $env:APPDATA 'omriss') 'settings.toml'
    $open = 'document.querySelector(".settings-modal")'
    $fits = '(function(){var e=document.querySelector("textarea.body-editor");return e.scrollWidth<=e.clientWidth+1;})()'
    try {
        Start-Omriss $Exe $doc $Out -SettingsBytes $start
        if (-not (Wait-Js 'document.querySelector("textarea.body-editor")' 60)) { throw 'no editor on the page' }
        Start-Sleep -Milliseconds 500
        # 1. By its button; Escape closes it and the focus goes back to the button.
        Click-Js '(document.querySelector("#toolbar-settings-btn"))' 20 'the settings button'
        if (-not (Wait-Js $open 15)) { throw 'the settings button did not open the dialog' }
        Save-Shot $Out 'settingsdialog-open'
        if (-not (Invoke-Cdp '!!document.querySelector(".settings-modal") && document.querySelectorAll("input[name=settings-language]").length === 3')) { throw 'the dialog does not offer the two languages and the computer' }
        Send-Chord @('Escape')
        if (-not (Wait-Js '!document.querySelector(".settings-modal")' 15)) { throw 'Escape did not close the dialog' }
        if (-not (Wait-Js 'document.activeElement && document.activeElement.id === "toolbar-settings-btn"' 10)) { throw ('the focus did not go back to the button: ' + (Invoke-Cdp 'document.activeElement ? document.activeElement.tagName + "#" + document.activeElement.id : "none"')) }
        # 2. By Quick Actions.
        Send-Chord @('Ctrl', 'P')
        if (-not (Wait-Js 'document.querySelector(".palette-list")' 15)) { throw 'no quick actions' }
        Send-Text 'Settings' 40
        Start-Sleep -Milliseconds 400
        Send-Chord @('Enter')
        if (-not (Wait-Js $open 15)) { throw 'Quick Actions did not open the dialog' }
        Add-Result ($label + ': opened') 'pass' 'the Settings button and Quick Actions open it; it offers each language and the computer''s; Escape closes it and the focus returns to the button'

        # 3. Line wrapping: on at first (the long line wraps, the field does not scroll sideways); off, it scrolls.
        if (-not (Invoke-Cdp $fits)) { throw 'the long line did not wrap at the start' }
        Click-Js '(document.querySelector("[aria-controls=settings-panel-line_wrapping]"))' 20 'the Line wrapping disclosure'
        Click-Js '(document.querySelector("#settings-wrap"))' 20 'the wrap switch'
        if (-not (Wait-Js 'document.querySelector(".app.no-wrap")' 15)) { throw 'the app did not stop wrapping' }
        Send-Chord @('Escape')
        if (-not (Wait-Js '!document.querySelector(".settings-modal")' 15)) { throw 'the dialog stayed' }
        $scrolls = Invoke-Cdp '(function(){var e=document.querySelector("textarea.body-editor");return e.scrollWidth>e.clientWidth+1;})()'
        if (-not $scrolls) { throw 'with wrapping off the long line does not scroll sideways' }
        $kept = $false
        for ($i = 0; $i -lt 20 -and -not $kept; $i++) { Start-Sleep -Milliseconds 300; $kept = ((Read-Text $file) -match 'line_wrap = false') }
        if (-not $kept) { throw ('line_wrap = false is not in the file: ' + (Read-Text $file)) }
        Add-Result ($label + ': line wrapping') 'pass' 'on, the long line wraps; off, the field scrolls sideways and the file says line_wrap = false'

        # 4. Recent files: the question says how many and that the list is cleared; yes forgets them, and says it.
        Click-Js '(document.querySelector("#toolbar-settings-btn"))' 20 'the settings button'
        if (-not (Wait-Js $open 15)) { throw 'no dialog' }
        Click-Js '(document.querySelector("[aria-controls=settings-panel-recent_files]"))' 20 'the Recent files disclosure'
        if (-not (Wait-Js 'document.querySelector("#settings-remember")' 15)) { throw 'the Recent files disclosure did not open' }
        Click-Js '(document.querySelector("#settings-remember"))' 20 'the remember switch'
        if (-not (Wait-Js 'document.querySelector(".settings-question")' 15)) { throw 'turning remembering off did not ask' }
        $ask = [string](Invoke-Cdp 'document.querySelector(".settings-question").innerText')
        if ($ask -notmatch '4 files' -or $ask -notmatch 'clears the list') { throw ('the question does not say 4 files (the 3 kept and the one opened) and that the list is cleared: ' + $ask) }
        if ((Read-Text $file) -match 'remember_recent') { throw 'something was written before the answer' }
        Save-Shot $Out 'settingsdialog-ask'
        Click-Js (Js-ByExactText 'button' 'Turn off and clear the list') 20 'the yes answer'
        if (-not (Wait-Js 'document.body.innerText.indexOf("The list is empty.") >= 0' 15)) { throw 'the dialog does not say the list is empty' }
        $kept = $false
        for ($i = 0; $i -lt 20 -and -not $kept; $i++) { Start-Sleep -Milliseconds 300; $kept = ((Read-Text $file) -match 'remember_recent = false') }
        $text = Read-Text $file
        if (-not $kept) { throw ('remember_recent = false is not in the file: ' + $text) }
        if ($text -match 'recent1') { throw ('the list is still in the file: ' + $text) }
        if (-not (Invoke-Cdp 'document.querySelector("[role=status] button") !== null')) { throw 'nothing says it can be undone' }
        Add-Result ($label + ': recent files') 'pass' 'the question says 4 files (3 kept, 1 opened) and that the list is cleared, and nothing is written before the answer; yes empties the list in the file and the dialog, and offers Undo'

        # 5. The language: used at once, kept; and a restart keeps all of it (the disclosures left open, too).
        Click-Js '(document.querySelector("input[name=settings-language][value=ja]"))' 20 'the choice of Japanese'
        if (-not (Wait-Js 'document.documentElement.getAttribute("lang") === "ja"' 15)) { throw 'the page did not change to Japanese' }
        $kept = $false
        for ($i = 0; $i -lt 20 -and -not $kept; $i++) { Start-Sleep -Milliseconds 300; $kept = ((Read-Text $file) -match 'language = "ja"') }
        if (-not $kept) { throw ('language = "ja" is not in the file: ' + (Read-Text $file)) }
        Send-Chord @('Escape')
        Stop-Omriss
        Start-Omriss $Exe $doc $Out -KeepSettings
        if (-not (Wait-Js 'document.querySelector("textarea.body-editor")' 60)) { throw 'no editor after the restart' }
        if (-not (Wait-Js 'document.documentElement.getAttribute("lang") === "ja"' 15)) { throw 'the language was not kept' }
        if (-not (Wait-Js 'document.querySelector(".app.no-wrap")' 15)) { throw 'the wrapping choice was not kept' }
        Click-Js '(document.querySelector("#toolbar-settings-btn"))' 20 'the settings button'
        if (-not (Wait-Js $open 15)) { throw 'no dialog after the restart' }
        if (-not (Wait-Js 'document.querySelector("#settings-remember") && document.querySelector("#settings-wrap")' 15)) { throw 'the disclosures left open were not open again' }
        if (-not (Invoke-Cdp 'document.querySelector("#settings-remember").getAttribute("aria-checked") === "false"')) { throw 'remembering is not off after the restart' }
        Save-Shot $Out 'settingsdialog-restart'
        Add-Result ($label + ': restart') 'pass' 'Japanese, wrapping off and remembering off are kept, and the two disclosures left open are open again'
    }
    catch { Add-Result $label 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
    finally { try { Stop-Omriss } catch { } }
}

# RFC-080 section 11.1.2, 11.2 (0.19.0 item 10, PR 2): the text size, in the real WebView2, with real clicks.
# The size scales the root, so a button (which has a size of its own from the browser unless the sheet says it
# in rem) grows with it; the place in a long text is kept; the next start opens at the size kept, from the page's
# head; a size that is not offered is a wrong value. A build without the size fails at the first step.
function Run-TextSize {
    $label = 'text size'
    $dir = Join-Path $work 'textsize'
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $md = Join-Path $dir 'long.md'
    $lines = (1..400 | ForEach-Object { 'Line ' + $_ + ' of a long section, so that the plain file text scrolls.' }) -join "`n"
    Write-Bytes $md ("# Long`n`n" + $lines + "`n")
    $file = Join-Path (Join-Path $env:APPDATA 'omriss') 'settings.toml'
    $root = 'parseFloat(getComputedStyle(document.documentElement).fontSize)'
    $button = 'parseFloat(getComputedStyle(document.querySelector("#toolbar-settings-btn")).fontSize)'
    $scroller = 'Array.from(document.querySelectorAll(".raw-source,.raw-pre")).find(function(e){return e.scrollHeight>e.clientHeight+50;})'
    $english = $script:Utf8.GetBytes("language = `"en`"`n")
    try {
        Start-Omriss $Exe $md $Out -SettingsBytes $english
        if (-not (Wait-Js 'document.querySelector("textarea.body-editor")' 60)) { throw 'no editor on the page' }
        $base = [double](Invoke-Cdp $root)
        $btn0 = [double](Invoke-Cdp $button)
        # The place in a long text, in the plain file text.
        Send-Chord @('Ctrl', 'Backtick')
        if (-not (Wait-Js 'document.querySelector(".raw-pre")' 15)) { throw 'no plain file text' }
        if (-not (Wait-Js $scroller 15)) { throw 'the long text does not scroll' }
        $before = [double](Invoke-Cdp ('(function(){var e=' + $scroller + ';e.scrollTop=600;return e.scrollTop;})()'))
        if ($before -lt 100) { throw ('the text could not be scrolled: ' + $before) }
        Click-Js '(document.querySelector("#toolbar-settings-btn"))' 20 'the settings button'
        if (-not (Wait-Js 'document.querySelector(".settings-modal")' 15)) { throw 'no settings dialog' }
        $radios = [int](Invoke-Cdp 'document.querySelectorAll("input[name=settings-text-size]").length')
        if ($radios -ne 5) { throw ('the dialog offers ' + $radios + ' text sizes, not 5') }
        Click-Js '(document.querySelector("input[name=settings-text-size][value=\"150\"]"))' 20 'the 150 % choice'
        if (-not (Wait-Js ($root + ' > ' + ($base * 1.49)) 15)) { throw ('the page did not grow: the root is still ' + (Invoke-Cdp $root) + ' px') }
        $big = [double](Invoke-Cdp $root)
        if ([Math]::Abs($big - $base * 1.5) -gt 0.2) { throw ('the root is ' + $big + ' px, not 1.5 times ' + $base) }
        $btn1 = [double](Invoke-Cdp $button)
        if ([Math]::Abs($btn1 - $btn0 * 1.5) -gt 0.2) { throw ('a button is ' + $btn1 + ' px, not 1.5 times ' + $btn0 + ': a control keeps a size of its own') }
        $after = [double](Invoke-Cdp ('(function(){return ' + $scroller + '.scrollTop;})()'))
        if ([Math]::Abs($after - $before * 1.5) -gt 3) { throw ('the place in the text was not kept: scrolled ' + $before + ' px, now ' + $after + ' px (about ' + ($before * 1.5) + ' wanted)') }
        $deadline = (Get-Date).AddSeconds(15); $kept = ''
        while ((Get-Date) -lt $deadline) { if (Test-Path $file) { $kept = Read-Text $file; if ($kept -match 'text_size = 150') { break } }; Start-Sleep -Milliseconds 300 }
        if ($kept -notmatch 'text_size = 150') { throw ('the file does not say 150: ' + $kept) }
        Add-Result ($label + ': chosen') 'pass' ('150 %: the root ' + $base + ' -> ' + $big + ' px, a button ' + $btn0 + ' -> ' + $btn1 + ' px, the place in the text ' + $before + ' -> ' + $after + ' px, and the file says text_size = 150')
        Send-Chord @('Escape')
        if (-not (Wait-Js '!document.querySelector(".settings-modal")' 15)) { throw 'the settings dialog stayed' }
        Send-Chord @('Ctrl', 'Backtick')
        Stop-Omriss

        # The next start opens at the size kept, from the page's head (no frame at 100 % first).
        Start-Omriss $Exe $md $Out -KeepSettings
        if (-not (Wait-Js 'document.querySelector("textarea.body-editor")' 60)) { throw 'no editor after the restart' }
        $head = [string](Invoke-Cdp '(document.getElementById("text-size")||{}).textContent||""')
        if ($head -notmatch '150%') { throw ('the head does not set the size: ' + $head) }
        $again = [double](Invoke-Cdp $root)
        if ([Math]::Abs($again - $base * 1.5) -gt 0.2) { throw ('the next start opens at ' + $again + ' px, not ' + ($base * 1.5)) }
        # Before any script has run: the inline size the script sets is taken off for a moment, so that only the head and the sheet
        # draw the root (RFC-080 section 13 item 5). A sheet that wrote a size of its own after the head would draw 100 % here.
        $first = [double](Invoke-Cdp '(function(){var r=document.documentElement;var a=r.style.getPropertyValue("--root-size");var b=r.style.fontSize;r.style.removeProperty("--root-size");r.style.fontSize="";var px=parseFloat(getComputedStyle(r).fontSize);if(a)r.style.setProperty("--root-size",a);if(b)r.style.fontSize=b;return px;})()')
        if ([Math]::Abs($first - $base * 1.5) -gt 0.2) { throw ('the first paint is at ' + $first + ' px (the head and the sheet alone), not ' + ($base * 1.5)) }
        Add-Result ($label + ': next start') 'pass' ('opens at the kept size: the root ' + $again + ' px, and ' + $first + ' px with no script, set in the head: ' + $head)

        # What fits at 125, 150, 175 and 200 % (every size but the normal one), in the default window (1080 x 720) and where an operating
        # system factor of 1.5 puts it (720 x 480), in the page the user looks at and in the dialog.
        foreach ($pct in 125, 150, 175, 200) {
            # Each size starts in the default window: the one before ended in the small one, where a larger size may have moved a button away.
            $r = New-Object Win+RECT
            [void][Win]::GetWindowRect($script:Hwnd, [ref]$r)
            [void][Win]::MoveWindow($script:Hwnd, $r.Left, $r.Top, 1080, 720, $true)
            Start-Sleep -Seconds 2
            Open-Settings
            Click-Js ('(document.querySelector("input[name=settings-text-size][value=\"' + $pct + '\"]"))') 20 ('the ' + $pct + ' % choice')
            if (-not (Wait-Js ($root + ' > ' + ($base * $pct / 100 - 0.2)) 15)) { throw ('the page is not at ' + $pct + ' %') }
            foreach ($win in @(1080, 720), @(720, 480)) {
                $r = New-Object Win+RECT
                [void][Win]::GetWindowRect($script:Hwnd, [ref]$r)
                [void][Win]::MoveWindow($script:Hwnd, $r.Left, $r.Top, $win[0], $win[1], $true)
                Start-Sleep -Seconds 2
                Test-Fits ('settings-' + $pct + '-' + $win[0] + 'x' + $win[1])
            }
            Send-Chord @('Escape')
            if (-not (Wait-Js '!document.querySelector(".settings-modal")' 15)) { throw 'the settings dialog stayed' }
            foreach ($win in @(1080, 720), @(720, 480)) {
                $r = New-Object Win+RECT
                [void][Win]::GetWindowRect($script:Hwnd, [ref]$r)
                [void][Win]::MoveWindow($script:Hwnd, $r.Left, $r.Top, $win[0], $win[1], $true)
                Start-Sleep -Seconds 2
                Test-Fits ('writing-' + $pct + '-' + $win[0] + 'x' + $win[1])
            }
        }
        Stop-Omriss

        # A size that is not offered is a wrong value: the page is at 100 %, the notice names it, the file keeps it.
        Start-Omriss $Exe $md $Out -SettingsBytes ($script:Utf8.GetBytes("language = `"en`"`ntext_size = 180`n"))
        if (-not (Wait-Js 'document.querySelector(".settings-notice")' 30)) { throw 'no notice for a size that is not offered' }
        $said = [string](Invoke-Cdp 'document.querySelector(".settings-notice").innerText')
        if ($said -notmatch 'text size') { throw ('the notice does not name the text size: ' + $said) }
        $wrong = [double](Invoke-Cdp $root)
        if ([Math]::Abs($wrong - $base) -gt 0.2) { throw ('a size that is not offered was used: the root is ' + $wrong + ' px, 100 % is ' + $base) }
        Stop-Omriss
        $kept = Read-Text $file
        if ($kept -notmatch 'text_size = 180') { throw ('the file does not keep what it said: ' + $kept) }
        Add-Result ($label + ': not offered') 'pass' ('180 %: the page is at 100 % (' + $wrong + ' px), the notice names the text size, the file keeps text_size = 180')
    }
    catch { Add-Result $label 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
    finally { try { Stop-Omriss } catch { } }
}

# RFC-083 section 15, items 6 and 7: Open recent, and the window's size, in the real WebView2, with real clicks.
# A build without them has no #toolbar-open-recent-btn, and fails at the first step.
function Run-OpenRecent {
    $label = 'open recent'
    $dir = Join-Path $work 'openrecent'
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $files = @{}
    foreach ($n in 'alpha', 'beta', 'gamma') {
        $files[$n] = Join-Path $dir ($n + '.md')
        Write-Bytes $files[$n] ('# ' + $n + "`n`n" + $n + " file text`n")
    }
    $file = Join-Path (Join-Path $env:APPDATA 'omriss') 'settings.toml'
    $modal = 'document.querySelector(".open-recent-modal")'
    $row = { param($name) 'Array.from(document.querySelectorAll(".open-recent-modal .recent-item")).filter(function(e){return e.innerText.indexOf("' + $name + '.md")>=0;})[0]' }
    try {
        $start = $script:Utf8.GetBytes("language = `"en`"`nrecent_files = [ '" + $files['beta'] + "', '" + $files['gamma'] + "' ]`n")
        Start-Omriss $Exe $files['alpha'] $Out -SettingsBytes $start
        if (-not (Wait-Js 'document.querySelector("textarea.body-editor")' 60)) { throw 'no editor on the page' }
        # 1. The button; the list; Escape; the focus goes back.
        Click-Js '(document.querySelector("#toolbar-open-recent-btn"))' 20 'the Open recent button'
        if (-not (Wait-Js $modal 15)) { throw 'the Open recent button did not open the list' }
        $rows = [int](Invoke-Cdp 'document.querySelectorAll(".open-recent-modal .recent-item").length')
        if ($rows -ne 3) { throw ('the list has ' + $rows + ' files, not the 3 (the open one and the two kept): ' + (Invoke-Cdp 'document.querySelector(".open-recent-modal").innerText')) }
        if (-not (Invoke-Cdp ('document.querySelector(".open-recent-modal").innerText.indexOf("' + ($dir -replace '\\', '\\') + '") >= 0'))) { throw 'the folder is not written out' }
        Save-Shot $Out 'openrecent-list'
        Send-Chord @('Escape')
        if (-not (Wait-Js '!document.querySelector(".open-recent-modal")' 15)) { throw 'Escape did not close the list' }
        if (-not (Wait-Js 'document.activeElement && document.activeElement.id === "toolbar-open-recent-btn"' 10)) { throw 'the focus did not go back to the button' }
        # 2. Quick Actions.
        Send-Chord @('Ctrl', 'P')
        if (-not (Wait-Js 'document.querySelector(".palette-list")' 15)) { throw 'no quick actions' }
        Send-Text 'Open recent' 40
        Start-Sleep -Milliseconds 400
        Send-Chord @('Enter')
        if (-not (Wait-Js $modal 15)) { throw 'Quick Actions did not open the list' }
        # 3. Choosing a file opens it.
        Click-Js ('(' + (& $row 'beta') + ')') 20 'the row of beta.md'
        if (-not (Wait-Js '!document.querySelector(".open-recent-modal")' 15)) { throw 'the list stayed after a file was chosen' }
        if (-not (Wait-Js 'document.querySelector("textarea.body-editor") && document.querySelector("textarea.body-editor").value.indexOf("beta file text") >= 0' 20)) { throw ('beta.md did not open: ' + (Invoke-Cdp 'document.title')) }
        Add-Result ($label + ': the list') 'pass' 'the button and Quick Actions open one list of 3 files with their folders; Escape closes it and the focus returns; choosing beta.md opens it'
        Stop-Omriss

        # 4. Nothing to show, and remembering off: said in words, never gone.
        Start-Omriss $Exe '' $Out -SettingsBytes ($script:Utf8.GetBytes("language = `"en`"`n"))
        if (-not (Wait-Js 'document.querySelector("#toolbar-open-recent-btn")' 60)) { throw 'no toolbar on the welcome page' }
        Click-Js '(document.querySelector("#toolbar-open-recent-btn"))' 20 'the Open recent button'
        if (-not (Wait-Js $modal 15)) { throw 'no list on the welcome page' }
        if (-not (Invoke-Cdp 'document.querySelector(".open-recent-modal").innerText.indexOf("No recent files.") >= 0')) { throw ('an empty list does not say so: ' + (Invoke-Cdp 'document.querySelector(".open-recent-modal").innerText')) }
        Stop-Omriss
        $off = $script:Utf8.GetBytes("language = `"en`"`nremember_recent = false`nrecent_files = [ '" + $files['beta'] + "' ]`n")
        Start-Omriss $Exe $files['alpha'] $Out -SettingsBytes $off
        if (-not (Wait-Js 'document.querySelector("textarea.body-editor")' 60)) { throw 'no editor on the page' }
        Click-Js '(document.querySelector("#toolbar-open-recent-btn"))' 20 'the Open recent button'
        if (-not (Wait-Js $modal 15)) { throw 'no list' }
        $said = [string](Invoke-Cdp 'document.querySelector(".open-recent-modal").innerText')
        if ($said -notmatch 'Recent files are not remembered' -or $said -match 'beta') { throw ('remembering off is not said, or a kept list is shown: ' + $said) }
        Click-Js (Js-ByExactText 'button' 'Open Settings') 20 'the way to Settings'
        if (-not (Wait-Js 'document.querySelector(".settings-modal") && document.querySelector("#settings-remember")' 15)) { throw 'the way to Settings did not show its switch' }
        if (-not (Invoke-Cdp 'document.querySelector("#settings-remember").getAttribute("aria-checked") === "false"')) { throw 'the switch does not say off' }
        Add-Result ($label + ': nothing to show') 'pass' 'an empty list says "No recent files."; with remembering off it says so, does not show the list the file holds, and leads to Settings with its switch'
        Stop-Omriss

        # 5. The window's size: resized, closed with WM_CLOSE (as the close button), and the next start opens at it.
        Start-Omriss $Exe $files['alpha'] $Out -KeepWindow
        if (-not (Wait-Js 'document.querySelector("textarea.body-editor")' 60)) { throw 'no editor on the page' }
        $r = New-Object Win+RECT
        [void][Win]::GetWindowRect($script:Hwnd, [ref]$r)
        [void][Win]::MoveWindow($script:Hwnd, $r.Left, $r.Top, 980, 660, $true)
        Start-Sleep -Seconds 2
        $now = [string](Invoke-Cdp 'innerWidth + "x" + innerHeight')
        Stop-Omriss
        if (-not (Test-Path $file)) { throw 'no settings file after the window was resized and closed' }
        $text = Read-Text $file
        if ($text -notmatch 'window_size = \[(\d+), (\d+)\]') { throw ('the settings do not hold the window size: ' + $text) }
        $w = [int]$Matches[1]; $h = [int]$Matches[2]
        if ("$w" + 'x' + "$h" -ne $now) { throw ('the size kept (' + $w + 'x' + $h + ') is not the size the page had (' + $now + ')') }
        Start-Omriss $Exe $files['alpha'] $Out -KeepSettings -KeepWindow
        if (-not (Wait-Js 'document.querySelector("textarea.body-editor")' 60)) { throw 'no editor after the restart' }
        $again = [string](Invoke-Cdp 'innerWidth + "x" + innerHeight')
        if ($again -ne $now) { throw ('the next start opens at ' + $again + ', not at ' + $now) }
        Add-Result ($label + ': the window size') 'pass' ('resized (the page ' + $now + '), closed, kept as window_size = [' + $w + ', ' + $h + '], and the next start opens at ' + $again)
        Stop-Omriss

        # 6. The window held to the monitor, maximized or not, and minimized (RFC-083 section 16, items 3 to 5): a kept
        #    size far larger than any monitor is held, and **nothing is written** for the window as it was started,
        #    held or minimized. The settings file is byte for byte what it was.
        $screen = [Windows.Forms.Screen]::PrimaryScreen.Bounds
        $cases = @(
            @{ name = 'held to the monitor'; toml = "window_size = [4000, 3000]`n"; act = 'none' },
            @{ name = 'maximized and held'; toml = "window_size = [4000, 3000]`nwindow_maximized = true`n"; act = 'none' },
            @{ name = 'minimized'; toml = "window_size = [900, 600]`nwindow_maximized = true`n"; act = 'minimize' }
        )
        foreach ($case in $cases) {
            $bytes = $script:Utf8.GetBytes("language = `"en`"`n" + $case.toml)
            Start-Omriss $Exe '' $Out -SettingsBytes $bytes -KeepWindow -KeepShown
            if (-not (Wait-Js 'document.querySelector("#toolbar-open-recent-btn")' 60)) { throw ($case.name + ': no toolbar on the welcome page') }
            Start-Sleep -Seconds 3
            $page = [string](Invoke-Cdp 'innerWidth + "x" + innerHeight')
            $pw, $ph = $page.Split('x') | ForEach-Object { [int]$_ }
            if ($case.act -eq 'minimize') { [void][Win]::ShowWindow($script:Hwnd, 6); Start-Sleep -Seconds 3 }
            elseif ($case.name -eq 'held to the monitor' -and ($pw -gt $screen.Width -or $ph -gt $screen.Height)) { throw ('held to the monitor: the page is ' + $page + ' on a monitor of ' + $screen.Width + 'x' + $screen.Height) }
            Stop-Omriss
            if (-not (Same-Bytes ([IO.File]::ReadAllBytes($file)) $bytes)) { throw ($case.name + ': the settings file was written: ' + (Read-Text $file)) }
            Add-Result ($label + ': ' + $case.name) 'pass' ('the page was ' + $page + ' on a monitor of ' + $screen.Width + 'x' + $screen.Height + '; closed; the settings file is byte for byte what it was')
        }
        # A maximized window that was kept larger than the monitor comes back, un-maximized, no larger than the monitor.
        $bytes = $script:Utf8.GetBytes("language = `"en`"`nwindow_size = [4000, 3000]`nwindow_maximized = true`n")
        Start-Omriss $Exe '' $Out -SettingsBytes $bytes -KeepWindow -KeepShown
        if (-not (Wait-Js 'document.querySelector("#toolbar-open-recent-btn")' 60)) { throw 'no toolbar on the welcome page (restore)' }
        Start-Sleep -Seconds 3
        [void][Win]::ShowWindow($script:Hwnd, 9)
        Start-Sleep -Seconds 2
        $r2 = New-Object Win+RECT
        [void][Win]::GetWindowRect($script:Hwnd, [ref]$r2)
        $ow = $r2.Right - $r2.Left; $oh = $r2.Bottom - $r2.Top
        if ($ow -gt ($screen.Width + 40) -or $oh -gt ($screen.Height + 40)) { throw ('the window came back from maximized at ' + $ow + 'x' + $oh + ', larger than the monitor ' + $screen.Width + 'x' + $screen.Height) }
        # Held means the size it was kept at, 4000x3000, limited to the monitor: the page is exactly the monitor's size. A window that
        # was not held comes back at whatever size Windows gives it, which is within the bound above and is another size.
        $inner = [string](Invoke-Cdp 'innerWidth + "x" + innerHeight')
        if ($inner -ne ($screen.Width.ToString() + 'x' + $screen.Height.ToString())) { throw ('the window came back from maximized with a page of ' + $inner + ', not the monitor''s ' + $screen.Width + 'x' + $screen.Height + ' it was kept at, held') }
        Add-Result ($label + ': the size a maximized window comes back to') 'pass' ('un-maximized at ' + $ow + 'x' + $oh + ' (the window, with its frame), the page ' + $inner + ': the size it was kept at, held to the monitor of ' + $screen.Width + 'x' + $screen.Height)
    }
    catch { Add-Result $label 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
    finally { try { Stop-Omriss } catch { } }
}

function Run-Settings {
    $label = 'settings'
    $dir = Join-Path $work 'settings'
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $doc = Join-Path $dir 'doc.md'
    Write-Bytes $doc "# Notes`n`nSome words.`n"
    $conf = Join-Path $env:APPDATA 'omriss'
    $file = Join-Path $conf 'settings.toml'
    $bak = $file + '.bak'
    # Not TOML, and not text either (a stray 0xFF).
    $damaged = [byte[]](@($script:Utf8.GetBytes("recent_files = [ `"/mine.md`" `n[[[ not toml ")) + @(0xFF, 0x0A))
    try {
        # 1. A file that is not TOML.
        Start-Omriss $Exe $doc $Out -SettingsBytes $damaged
        if (-not (Wait-Js 'document.querySelector(".settings-notice")' 30)) { throw 'no notice about the settings on the page' }
        Save-Shot $Out 'settings-damaged-notice'
        $page = Page-Text
        if ($page -notmatch 'could not be read, so omriss is using its starting settings') { throw ('the notice is not in words: ' + ($page -replace '\s+', ' ')) }
        if ($page.IndexOf('settings.toml.bak') -lt 0) { throw 'the notice does not give the path of the kept file' }
        if (-not (Test-Path $bak)) { throw 'the old file was not kept as settings.toml.bak' }
        if (-not (Same-Bytes ([IO.File]::ReadAllBytes($bak)) $damaged)) { throw '.bak does not hold the damaged bytes' }
        $now = Read-Text $file
        if ($now -notmatch 'recent_files' -or $now -match '\[\[\[') { throw ('the new settings file is not a fresh one: ' + $now) }
        Add-Result ($label + ': a file that is not TOML') 'pass' 'the notice names the kept file; settings.toml.bak holds the damaged bytes exactly; the new settings.toml is whole TOML'

        # Hiding the map is the other write that used to destroy it.
        Click-Js (Js-ByExactText 'button' 'Hide') 20 'the Hide button'
        if (-not (Wait-Js 'document.querySelector(".body.map-hidden")' 15)) { throw 'the map did not hide' }
        Start-Sleep -Seconds 1
        if (-not (Same-Bytes ([IO.File]::ReadAllBytes($bak)) $damaged)) { throw '.bak changed after the document was opened and the map hidden' }
        if ((Read-Text $file) -notmatch 'document_map_visible = false') { throw ('hiding the map was not saved: ' + (Read-Text $file)) }
        Add-Result ($label + ': opening a document and hiding the map') 'pass' '.bak still holds the damaged bytes; the choice was saved in the new file'

        Click-Js '(document.querySelector(".settings-notice-dismiss"))' 15 'the Dismiss button'
        if (-not (Wait-Js '!document.querySelector(".settings-notice")' 15)) { throw 'the notice stayed after Dismiss' }
        Stop-Omriss
        Start-Omriss $Exe $doc $Out -KeepSettings
        [void](Wait-Js 'document.querySelector("[aria-label=\"Document Map\"]") || document.querySelector(".body")' 30)
        Start-Sleep -Seconds 3
        if (Invoke-Cdp '!!document.querySelector(".settings-notice")') { throw 'the notice came back after a restart' }
        if (-not (Invoke-Cdp '!!document.querySelector(".body.map-hidden")')) { throw 'the map is shown again after a restart: the choice was not remembered' }
        Add-Result ($label + ': restart') 'pass' 'no notice; the map is still hidden'
        Stop-Omriss

        # 2. TOML with a wrong value, a language the user chose, and a key from a newer omriss.
        $repaired = $script:Utf8.GetBytes("text_size = `"huge`"`nline_wrap = false`nlanguage = `"ja`"`nfuture_key = `"from a newer omriss`"`n")
        Start-Omriss $Exe $doc $Out -SettingsBytes $repaired
        if (-not (Wait-Js 'document.querySelector(".settings-notice")' 30)) { throw 'no notice for a wrong value' }
        # The language the file chose (Japanese) is the one in use, whatever the computer's is; the notice
        # names the text size in it (U+6587 U+5B57 U+306E U+5927 U+304D U+3055).
        if (-not (Invoke-Cdp 'document.querySelector(".settings-notice").innerText.indexOf("\u6587\u5b57\u306e\u5927\u304d\u3055")>=0')) { throw ('the notice does not name the text size in Japanese: ' + (Invoke-Cdp 'document.querySelector(".settings-notice").innerText')) }
        Save-Shot $Out 'settings-repaired-notice'
        Click-Js (Js-ByExactText 'button' '\u96a0\u3059') 20 'the Hide button (in Japanese)'
        if (-not (Wait-Js 'document.querySelector(".body.map-hidden")' 15)) { throw 'the map did not hide' }
        Start-Sleep -Seconds 1
        $after = Read-Text $file
        # The wrong value stays in the file as written (RFC-083 11.2): a newer omriss may have written it.
        foreach ($kept in 'line_wrap = false', 'language = "ja"', 'future_key = "from a newer omriss"', 'text_size = "huge"') {
            if ($after.IndexOf($kept) -lt 0) { throw ('after the two actions the file lacks "' + $kept + '": ' + $after) }
        }
        Add-Result ($label + ': one wrong value') 'pass' 'the notice names the text size in the language the file chose; every other value and the unknown key are kept; the wrong one stays in the file as written'

        # 3. A file another program holds open (FileShare.None) while omriss starts (RFC-083 12.2, 13.2, 13.5). While it is held, the
        # document given on the command line is opened and the map is hidden. Checked: the notice's words; once the lock is gone, that the
        # NEXT change writes the file with the earlier open in its recent list (a change that nothing later replaces) and the values it held;
        # that the notice becomes the one about the next start; and that the screen does not switch to the file's language. Not checked here:
        # that nothing was written or moved while locked (the lock makes the system refuse that, whatever omriss tries; unit tests hold it).
        Stop-Omriss
        $mine = $script:Utf8.GetBytes("text_size = 125`nrecent_files = [ `"/mine.md`" ]`nlanguage = `"ja`"`n")
        Reset-Profile $mine $false
        $lock = [IO.File]::Open($file, [IO.FileMode]::Open, [IO.FileAccess]::ReadWrite, [IO.FileShare]::None)
        try {
            Start-Omriss $Exe $doc $Out -KeepSettings
            if (-not (Wait-Js 'document.querySelector(".settings-notice")' 30)) { throw 'no notice for a file that could not be read' }
            Save-Shot $Out 'settings-locked-notice'
            $page = Page-Text
            if ($page -notmatch 'could not be read, so omriss left it as it is and is using its starting settings') { throw ('the notice for a file that could not be read is not the true one: ' + ($page -replace '\s+', ' ')) }
            if ($page -notmatch 'What you change is used now and saved when omriss can read the file again') { throw ('the notice does not say that what is changed waits: ' + ($page -replace '\s+', ' ')) }
            if ($page -match 'could not set it aside') { throw 'a file that could not be read is said to be "not set aside"' }
            if ($page -match 'this session') { throw 'the notice says that nothing is saved in this session' }
            # The document is on the page: its open has been made, and the file is still held.
            if (-not (Wait-Js 'document.querySelector(".body-editor")' 30)) { throw 'the document did not open while the file could not be read' }
            Click-Js (Js-ByExactText 'button' 'Hide') 20 'the Hide button'
            if (-not (Wait-Js 'document.querySelector(".body.map-hidden")' 15)) { throw 'the map did not hide while the file could not be read' }
        }
        finally { $lock.Dispose() }
        # The lock is gone: the next change is written, with what was changed before it.
        Click-Js 'document.querySelector(".map-strip")' 20 'the map strip (show the map)'
        if (-not (Wait-Js '!document.querySelector(".body.map-hidden")' 15)) { throw 'the map did not show' }
        $written = $false
        for ($i = 0; $i -lt 30 -and -not $written; $i++) { Start-Sleep -Milliseconds 500; $written = ((Read-Text $file) -match 'document_map_visible = true') }
        if (-not $written) { throw ('the change after the lock was not written: ' + (Read-Text $file)) }
        $now = Read-Text $file
        # doc.md was opened while the file was held, and nothing after it opens a file.
        foreach ($kept in 'text_size = 125', '/mine.md', 'language = "ja"', 'doc.md') {
            if ($now.IndexOf($kept) -lt 0) { throw ('after the write the file lacks "' + $kept + '": ' + $now) }
        }
        if (-not (Wait-Js 'document.body.innerText.indexOf("omriss can read your settings file again and saved your change to it") >= 0' 15)) { throw ('the notice does not say the file is read again: ' + ((Page-Text) -replace '\s+', ' ')) }
        $page = Page-Text
        if ($page -notmatch 'The other settings in it are kept and are used the next time omriss starts') { throw ('the notice does not say when the other settings are used: ' + ($page -replace '\s+', ' ')) }
        if ($page -match 'could not be read') { throw 'the notice that the file could not be read stayed after it was read' }
        if (-not (Invoke-Cdp ('!!' + (Js-ByExactText 'button' 'Hide')))) { throw 'the screen changed language without being asked' }
        Add-Result ($label + ': a file held open') 'pass' 'with settings.toml held open (FileShare.None) the notice says the file was left; the document opens and the map hides; once the lock is gone the next change writes the file with that open in its recent list and the values it held, the notice becomes the one about the next start, and the screen stays English'
    }
    catch { Add-Result $label 'FAIL' ($_.Exception.Message); try { Save-Shot $Out 'settings-failed' } catch { } }
    finally { try { Stop-Omriss } catch { } }
}

# -- keys follow the letter printed on the key (RFC-081 8; RFC-091 3.2 item 6) --
# With a layout loaded that moves the letters, the key that prints Z undoes and the key that prints Y
# redoes. The keys are sent as hardware sends them: a scan code (which key it is) and the virtual key the
# layout makes of it. The page's own keydown log says what the page was told; if the layout did not take
# effect for the page, the result is a record, not a pass.

function Get-FieldValue { return [string](Invoke-Cdp ('(function(){var e=' + (Field-Js $Section 'textarea') + ';return e?e.value:"no field";})()')) }

function Send-PhysicalChord([uint16]$Vk, [uint16]$Scan) {
    [Win]::Key(0x11, $false); Start-Sleep -Milliseconds 30
    [Win]::KeyOfScan($Vk, $Scan, $false); Start-Sleep -Milliseconds 30
    [Win]::KeyOfScan($Vk, $Scan, $true); Start-Sleep -Milliseconds 30
    [Win]::Key(0x11, $true)
    Start-Sleep -Milliseconds 700
}

function Test-Layout([string]$Name, [string]$Klid, [uint16[]]$Undo, [uint16[]]$Redo, [string[]]$Sees, [bool]$Ime) {
    $label = ('layout ' + $Name + ': the key printing Z undoes, the key printing Y redoes')
    $dir = Join-Path $work ('layout-' + $Name)
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $doc = Join-Path $dir 'doc.md'
    Write-Bytes $doc "# One`n`nstart`n"
    try {
        Start-Omriss $Exe $doc $Out
        if ($Ime) { Enable-JapaneseIme; Start-Sleep -Seconds 1 }
        $got = [Win]::ChangeLayout($script:Hwnd, $Klid)
        $target = [Win]::FindChildHandle($script:Hwnd, 'Chrome_RenderWidgetHostHWND')
        if ($target -ne [IntPtr]::Zero) { [void][Win]::ChangeLayout($target, $Klid) }
        Write-Log ('keyboard layout of the window after the switch: ' + [Win]::LayoutOf($script:Hwnd) + ' (' + $got + ')')
        Start-Sleep -Seconds 1
        # RFC-081 9.6: the layout is confirmed when the window's own layout ends in the language asked for.
        # Only a layout that cannot be confirmed is a `record`; one that is confirmed and whose page sees
        # another key is a FAIL, and so is the US control, which must always be confirmed.
        # The layout that counts is the one of the thread that takes the keys, the page's own window; the
        # top-level window's thread is not it (a run showed it one switch behind while the page already
        # saw the new layout's keys). Both are logged.
        $keyWindow = $(if ($target -ne [IntPtr]::Zero) { $target } else { $script:Hwnd })
        $deadline = (Get-Date).AddSeconds(3)
        while ((Get-Date) -lt $deadline -and -not ([Win]::LayoutOf($keyWindow)).EndsWith($Klid.Substring(4), [StringComparison]::OrdinalIgnoreCase)) { Start-Sleep -Milliseconds 200 }
        $layoutNow = [Win]::LayoutOf($keyWindow)
        $confirmed = $layoutNow.EndsWith($Klid.Substring(4), [StringComparison]::OrdinalIgnoreCase)
        Write-Log ('keyboard layout of the window that takes the keys: ' + $layoutNow + ' (the top-level window: ' + [Win]::LayoutOf($script:Hwnd) + '); asked for ' + $Klid + '; confirmed: ' + $confirmed)
        if (-not $confirmed -and $Name -ceq 'US') { throw ('the US layout, the control, could not be confirmed: the window that takes the keys has layout ' + $layoutNow) }
        # The click that focuses the field is not what is under test. After the input method is
        # switched on, one click can go to its window; it is tried again, and each try is logged.
        for ($try = 1; $try -le 3; $try++) {
            try { Focus-Field $Section 60; break }
            catch { Write-Log ('focusing the field, try ' + $try + ': ' + $_.Exception.Message); if ($try -eq 3) { throw }; Start-Sleep -Seconds 2 }
        }
        [void](Invoke-Cdp 'window.__k=[];addEventListener("keydown",function(e){window.__k.push(e.key+"/"+e.code+(e.ctrlKey?"+ctrl":""));},true);"ok"')
        $before = Get-FieldValue
        Send-Text 'ab' 60
        Start-Sleep -Milliseconds 600
        $typed = Get-FieldValue
        if ($typed -ceq $before) { throw 'typing did not reach the field' }
        Send-PhysicalChord $Undo[0] $Undo[1]
        $afterUndo = Get-FieldValue
        $seen = [string](Invoke-Cdp 'JSON.stringify(window.__k)')
        Write-Log ('the page saw: ' + $seen)
        Save-Shot $Out ('layout-' + $Name)
        if ($seen -notmatch [regex]::Escape($Sees[0])) {
            if ($confirmed) { throw ('the layout is confirmed (the window that takes the keys has ' + $layoutNow + ') and Ctrl + the key at scan ' + $Undo[1] + ' was seen as ' + $seen + ', not ' + $Sees[0]) }
            Add-Result $label 'record' ('the layout could not be confirmed (the window that takes the keys has ' + $layoutNow + ', not one ending ' + $Klid.Substring(4) + '): Ctrl + the key at scan ' + $Undo[1] + ' was seen as ' + $seen)
            return
        }
        if ($afterUndo -cne $before) { throw ('Ctrl + the key printing Z (' + $Sees[0] + ') did not undo: the field holds ' + ($afterUndo -replace "`n", '\n') + ', not ' + ($before -replace "`n", '\n')) }
        Send-PhysicalChord $Redo[0] $Redo[1]
        $afterRedo = Get-FieldValue
        $seenAll = [string](Invoke-Cdp 'JSON.stringify(window.__k)')
        if ($seenAll -notmatch [regex]::Escape($Sees[1])) { throw ('Ctrl + the key at scan ' + $Redo[1] + ' was seen as ' + $seenAll + ', not ' + $Sees[1]) }
        if ($afterRedo -cne $typed) { throw ('Ctrl + the key printing Y (' + $Sees[1] + ') did not redo: the field holds ' + ($afterRedo -replace "`n", '\n') + ', not ' + ($typed -replace "`n", '\n')) }
        Add-Result $label 'pass' ('the page saw ' + $Sees[0] + ' and ' + $Sees[1] + '; Undo took the typing back and Redo brought it back; the window that takes the keys has layout ' + $layoutNow)
    }
    catch { Add-Result $label 'FAIL' ($_.Exception.Message); try { Save-Shot $Out ('layout-' + $Name + '-failed') } catch { } }
    finally { try { Stop-Omriss } catch { } }
}

function Run-Layouts {
    # US (the control: the harness's own path), German QWERTZ, French AZERTY, Japanese.
    Test-Layout 'US' '00000409' @(0x5A, 0x2C) @(0x59, 0x15) @('z/KeyZ+ctrl', 'y/KeyY+ctrl') $false
    Test-Layout 'German-QWERTZ' '00000407' @(0x5A, 0x15) @(0x59, 0x2C) @('z/KeyY+ctrl', 'y/KeyZ+ctrl') $false
    Test-Layout 'French-AZERTY' '0000040C' @(0x5A, 0x11) @(0x59, 0x15) @('z/KeyW+ctrl', 'y/KeyY+ctrl') $false
    Test-Layout 'Japanese' '00000411' @(0x5A, 0x2C) @(0x59, 0x15) @('z/KeyZ+ctrl', 'y/KeyY+ctrl') $true
    # RFC-081 12.4: the keys the study decided, on all five layouts.
    Run-DecidedKeys
}

# -- RFC-081 12.1, 12.4: the keys the study decided, on the five layouts, judged ------------------------
# Each decided key is sent as the layout makes it (the key that prints the character, with the Shift the
# layout needs; the physical 0 key for Ctrl+0), and what the application does is read from the page. A layout
# on which a key of the set does not do its job is a FAIL: the text size keys are a set or none (12.1).
$script:DecidedArea = '(function(){var a=document.activeElement;if(!a)return "none";var m=a.closest("[data-focus-area]");if(m)return m.getAttribute("data-focus-area");return (a.closest("[data-focus-primary]")||a.hasAttribute("data-focus-primary"))?"writing":"none";})()'
$script:DecidedSize = 'parseFloat(getComputedStyle(document.documentElement).fontSize)'

# One key, one result. $Expect is a script block that waits for what the key must do and returns '' when it did
# it, or the sentence of what was seen instead.
function Decided-Row([string]$Layout, [string]$Key, [string]$What, $Chord, [string]$Klid, [scriptblock]$Expect) {
    $label = ('decided key on ' + $Layout + ': ' + $Key + ' ' + $What)
    try {
        $keys = Get-ChordKeys $Chord $Klid
        if ($keys.Why) { throw ('the key cannot be sent: ' + $keys.Why) }
        Send-StudyChord $keys $false
        $seen = [string](& $Expect)
        if ($seen) { throw ($Key + ' ' + $seen) }
        Add-Result $label 'pass' ('sent ' + $(if ($keys.Direct) { 'vk 0x{0:X}' -f $keys.Vk } else { 'vk 0x{0:X} scan 0x{1:X}' -f $keys.Vk, $keys.Scan }) + ' mods ' + $(if ($keys.Ctrl) { 'C' }) + $(if ($keys.Shift) { 'S' }) + $(if ($keys.Alt) { 'A' }) + '; it did what it is for')
    }
    catch { Add-Result $label 'FAIL' $_.Exception.Message }
}

function Wait-Area([string]$Area) {
    if (Wait-Js ($script:DecidedArea + '==="' + $Area + '"') 6) { return '' }
    return ('did not put the keyboard in the ' + $Area + '; it is in the ' + [string](Invoke-Cdp $script:DecidedArea))
}

function Wait-Size([double]$Wanted) {
    $deadline = (Get-Date).AddSeconds(6)
    $now = 0.0
    while ((Get-Date) -lt $deadline) {
        $now = [double](Invoke-Cdp $script:DecidedSize)
        if ([Math]::Abs($now - $Wanted) -lt 0.6) { return '' }
        Start-Sleep -Milliseconds 300
    }
    return ('left the text at ' + $now + ' px, not ' + $Wanted)
}

function Test-DecidedKeys([string]$Name, [string]$Klid, [bool]$Ime) {
    try {
        $confirmed = Start-StudyApp $Klid $Ime $false
        if (-not $confirmed) {
            if ($Name -ceq 'US') { throw 'the US layout, the control, could not be confirmed' }
            Add-Result ('decided keys on ' + $Name) 'record' 'the layout could not be confirmed on the window that takes the keys'
            return
        }
        Focus-Field $Section 60
        $s0 = [double](Invoke-Cdp $script:DecidedSize)
        $f1 = @{ Name = 'F1'; Vk = 0x70 }; $f6 = @{ Name = 'F6'; Vk = 0x75 }; $sf6 = @{ Name = 'Shift+F6'; Vk = 0x75; Shift = $true }; $f9 = @{ Name = 'F9'; Vk = 0x78 }
        $comma = @{ Name = 'Ctrl+,'; Char = ',' }; $plus = @{ Name = 'Ctrl++'; Char = '+' }; $equal = @{ Name = 'Ctrl+='; Char = '=' }
        $minus = @{ Name = 'Ctrl+-'; Char = '-' }; $zero = @{ Name = 'Ctrl+0'; Vk = 0x30; Scan = 0x0B }

        Decided-Row $Name 'F1' 'opens Quick Actions at the keys that work here' $f1 $Klid { if (Wait-Js 'document.querySelector(".palette-keys-here")' 6) { '' } else { 'did not open Quick Actions at Keys here' } }
        Send-Chord @('Escape'); Start-Sleep -Milliseconds 500
        Focus-Field $Section 60
        Decided-Row $Name 'F6' 'moves on from the Writing Area to the toolbar' $f6 $Klid { Wait-Area 'toolbar' }
        Decided-Row $Name 'F6' 'moves on from the toolbar to the Document Map' $f6 $Klid { Wait-Area 'map' }
        Decided-Row $Name 'Shift+F6' 'moves back from the Document Map to the toolbar' $sf6 $Klid { Wait-Area 'toolbar' }
        Decided-Row $Name 'Shift+F6' 'moves back from the toolbar round to the Writing Area' $sf6 $Klid { Wait-Area 'writing' }
        Decided-Row $Name 'F9' 'hides the Document Map' $f9 $Klid { if (Wait-Js '!document.querySelector("[data-focus-area=map]")' 6) { '' } else { 'did not hide the Document Map' } }
        Decided-Row $Name 'F9' 'shows it again' $f9 $Klid { if (Wait-Js 'document.querySelector("[data-focus-area=map]")' 6) { '' } else { 'did not show the Document Map' } }
        # Hiding the map while the keyboard is in it puts the keyboard in the Writing Area.
        Decided-Row $Name 'F6' 'to the toolbar, again' $f6 $Klid { Wait-Area 'toolbar' }
        Decided-Row $Name 'F6' 'to the Document Map, again' $f6 $Klid { Wait-Area 'map' }
        Decided-Row $Name 'F9' 'hides the map from inside it, and the keyboard goes to the Writing Area' $f9 $Klid { Wait-Area 'writing' }
        Decided-Row $Name 'F9' 'shows the map again' $f9 $Klid { if (Wait-Js 'document.querySelector("[data-focus-area=map]")' 6) { '' } else { 'did not show the Document Map' } }
        Focus-Field $Section 60
        Decided-Row $Name 'Ctrl+,' 'opens Settings' $comma $Klid { if (Wait-Js 'document.querySelector(".settings-modal")' 6) { '' } else { 'did not open Settings' } }
        Send-Chord @('Escape'); Start-Sleep -Milliseconds 600
        Focus-Field $Section 60
        # The text size: a set of three. 100 % is the start; each press is one step; Ctrl+0 is the way back.
        Decided-Row $Name 'Ctrl++' 'makes the text larger' $plus $Klid { Wait-Size ($s0 * 1.25) }
        Decided-Row $Name 'Ctrl+-' 'makes it smaller again' $minus $Klid { Wait-Size $s0 }
        Decided-Row $Name 'Ctrl++' 'makes the text larger, again' $plus $Klid { Wait-Size ($s0 * 1.25) }
        Decided-Row $Name 'Ctrl+0' 'puts the text back to the normal size' $zero $Klid { Wait-Size $s0 }
        # Ctrl+= is Ctrl++ without Shift on a keyboard that prints = unshifted; where = needs Shift or AltGr (German)
        # the same key does not reach the page (RFC-081 11.3), and Ctrl++ is the key there.
        $eq = Get-ChordKeys $equal $Klid
        if ($eq.Why -or $eq.Shift -or $eq.Alt) {
            Add-Result ('decided key on ' + $Name + ': Ctrl+= makes the text larger') 'record' ('not judged: this layout prints = only with Shift or AltGr (' + $(if ($eq.Why) { $eq.Why } else { 'shift ' + $eq.Shift + ' alt ' + $eq.Alt }) + '), and Ctrl++ is the key there')
        }
        else {
            Decided-Row $Name 'Ctrl+=' 'makes the text larger' $equal $Klid { Wait-Size ($s0 * 1.25) }
            Decided-Row $Name 'Ctrl+0' 'puts the text back, after Ctrl+=' $zero $Klid { Wait-Size $s0 }
        }
        Save-Shot $Out ('decided-' + $Name)
    }
    catch { Add-Result ('decided keys on ' + $Name) 'FAIL' $_.Exception.Message; try { Save-Shot $Out ('decided-' + $Name + '-failed') } catch { } }
    finally { try { Stop-Omriss } catch { } }
}

function Run-DecidedKeys {
    $dir = Join-Path $work 'decided'
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $script:StudyDoc = Join-Path $dir 'keys.md'
    Write-Bytes $script:StudyDoc ("# Keys`n`nSome text for the keys to act on.`n`n## A section`n`nmore`n")
    Test-DecidedKeys 'US' '00000409' $false
    Test-DecidedKeys 'German-QWERTZ' '00000407' $false
    Test-DecidedKeys 'French-AZERTY' '0000040C' $false
    Test-DecidedKeys 'Japanese-JIS' '00000411' $true
    Test-DecidedKeys 'Arabic' '00000401' $false
}

# -- RFC-081 9.5: do Ctrl+F and Ctrl+P reach the WebView's own find bar and print dialog? ------------
# Measured, recorded, never pass or fail: the architect decides what a chord that runs a command does with the
# WebView's default. For each chord, from the page and from the section's text field: the keydown as the page
# sees it and whether it is defaultPrevented once every handler has run; what the window has before and
# after (every top-level window of the process tree, visible or not, with its class and title); whether the
# page still has focus; and a screenshot. Escape closes whatever opened, and the windows are listed again.
function Get-WindowSet { return @([Win]::TopWindows([uint32[]](Get-Tree $script:App.Id)) | ForEach-Object { $f = $_.Split('|', 4); $f[1] + '|' + $f[2] + '|' + $f[3] }) }

function Measure-KeyDefault([string]$Letter, [string]$Where) {
    $label = ('measurement: Ctrl+' + $Letter + ' from ' + $Where)
    try {
        if ($Where -eq 'the text field') { Focus-Field $Section 60 }
        else { [void](Invoke-Cdp 'document.activeElement && document.activeElement.blur(); "ok"'); Click-Js 'document.querySelector("[aria-label=\"Document Map\"]")' 8 'the Document Map'; Start-Sleep -Milliseconds 500 }
        [void](Invoke-Cdp 'window.__d=[];addEventListener("keydown",function(e){window.__d.push(e.key+"/"+e.code+(e.ctrlKey?"+ctrl":"")+" defaultPrevented="+e.defaultPrevented);},false);"ok"')
        $before = Get-WindowSet
        Send-Chord @('Ctrl', $Letter)
        Start-Sleep -Milliseconds 1500
        $seen = [string](Invoke-Cdp 'JSON.stringify(window.__d)')
        $focus = [string](Invoke-Cdp '"hasFocus=" + document.hasFocus() + " active=" + (document.activeElement ? document.activeElement.tagName : "none")')
        $after = Get-WindowSet
        $new = @($after | Where-Object { $before -notcontains $_ })
        Save-Shot $Out ('keydefault-' + $Letter + '-' + ($Where -replace ' ', '-'))
        # RFC-081 section 10: nothing is prevented because nothing appears; a window that does appear (a print
        # dialog, a find window) is a FAIL, so a later WebView2 that shows one cannot go unnoticed.
        Add-Result $label $(if ($new.Count) { 'FAIL' } else { 'pass' }) ('the page saw ' + $seen + '; ' + $focus + '; windows before ' + $before.Count + ', after ' + $after.Count + '; new: ' + $(if ($new.Count) { $new -join ' ; ' } else { '(none)' }))
        Send-Chord @('Escape'); Start-Sleep -Milliseconds 700
        $closed = @(Get-WindowSet | Where-Object { $before -notcontains $_ })
        Write-Log ('after Escape, windows that were not there before: ' + $(if ($closed.Count) { $closed -join ' ; ' } else { '(none)' }))
    }
    catch { Add-Result $label 'record' ('could not be measured: ' + $_.Exception.Message) }
}

function Run-KeyDefaults {
    $dir = Join-Path $work 'keydefaults'
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $file = Join-Path $dir 'keys.md'
    Write-Bytes $file ("# Keys`n`nSome text to find and to print.`n")
    foreach ($where in 'the page', 'the text field') {
        foreach ($letter in 'F', 'P') {
            try {
                Start-Omriss $Exe $file $Out
                Look-At-Page
                Measure-KeyDefault $letter $where
            }
            catch { Add-Result ('measurement: Ctrl+' + $letter + ' from ' + $where) 'record' ('could not be measured: ' + $_.Exception.Message) }
            finally { try { Stop-Omriss } catch { } }
        }
    }
}

# -- RFC-081 11.3: the key study (item 11, PR 1) ----------------------------------------------------------
# For each candidate chord and each existing one, what the page is told: key, code and modifiers, whether
# a handler prevented the default, what appeared (omriss's own panels, a new window, a zoom). Under five
# layouts (QWERTY, QWERTZ, AZERTY, JIS, Arabic), from the page and from the text field; with Sticky Keys
# on and every modifier pressed on its own before the key; and with the Japanese input method idle and
# composing. Nothing here passes or fails: the architect decides each row from what was seen.
#
# A chord is named by what it prints. The key that prints it is looked up in the layout (VkKeyScanEx), with
# the Shift or AltGr the layout needs; a character no key of the layout prints is recorded as that.

$script:KeyStudy = @(
    @{ Name = 'F1'; Vk = 0x70 }, @{ Name = 'F6'; Vk = 0x75 }, @{ Name = 'Shift+F6'; Vk = 0x75; Shift = $true }, @{ Name = 'F9'; Vk = 0x78 },
    @{ Name = 'Ctrl+/'; Char = '/' }, @{ Name = 'Ctrl+?'; Char = '?' }, @{ Name = 'Ctrl+='; Char = '=' }, @{ Name = 'Ctrl++'; Char = '+' },
    @{ Name = 'Ctrl+-'; Char = '-' }, @{ Name = 'Ctrl+0'; Char = '0' }, @{ Name = 'Ctrl+\'; Char = '\' }, @{ Name = 'Ctrl+B'; Char = 'b' },
    @{ Name = 'Ctrl+,'; Char = ',' }, @{ Name = 'Ctrl+P'; Char = 'p' }, @{ Name = 'Ctrl+Shift+P'; Char = 'p'; Shift = $true }, @{ Name = 'Ctrl+`'; Char = '`' }
)

# The keys to press for a chord under a layout, or $null (and why) when no key prints it.
function Get-ChordKeys($Chord, [string]$Klid) {
    $keys = [pscustomobject]@{ Ctrl = $false; Shift = $false; Alt = $false; Direct = $false; Vk = 0; Scan = 0; Why = '' }
    if ($Chord.ContainsKey('Shift')) { $keys.Shift = $true }
    # A physical key by its scan code (Ctrl+0 is the 0 key whatever it prints: RFC-081 12.2).
    if ($Chord.ContainsKey('Scan')) { $keys.Ctrl = $true; $keys.Vk = $Chord.Vk; $keys.Scan = $Chord.Scan; return $keys }
    if (-not $Chord.ContainsKey('Char')) { $keys.Direct = $true; $keys.Vk = $Chord.Vk; return $keys }
    $keys.Ctrl = $true
    $found = [Win]::KeyFor([char]$Chord.Char, $Klid)
    if ($found -eq 'none' -or $found -eq 'layout not loaded') { $keys.Why = ('no key prints ' + $Chord.Char + ' with this layout (' + $found + ')'); return $keys }
    $f = $found.Split(',')
    $keys.Vk = [int]$f[0]; $keys.Scan = [int]$f[1]
    $state = [int]$f[2]
    if (($state -band 1) -ne 0) { $keys.Shift = $true }
    if (($state -band 4) -ne 0) { $keys.Alt = $true }
    return $keys
}

function Send-StudyChord($Keys, [bool]$Sequential) {
    $mods = @()
    if ($Keys.Ctrl) { $mods += $(if ($script:StudyLeft) { 0xA2 } else { 0x11 }) }
    if ($Keys.Shift) { $mods += $(if ($script:StudyLeft) { 0xA0 } else { 0x10 }) }
    if ($Keys.Alt) { $mods += $(if ($script:StudyLeft) { 0xA4 } else { 0x12 }) }
    foreach ($m in $mods) {
        [Win]::Key([uint16]$m, $false); Start-Sleep -Milliseconds 30
        if ($Sequential) { [Win]::Key([uint16]$m, $true); Start-Sleep -Milliseconds 200 }
    }
    if ($Keys.Direct) { [Win]::Key([uint16]$Keys.Vk, $false); Start-Sleep -Milliseconds 30; [Win]::Key([uint16]$Keys.Vk, $true) }
    else { [Win]::KeyOfScan([uint16]$Keys.Vk, [uint16]$Keys.Scan, $false); Start-Sleep -Milliseconds 30; [Win]::KeyOfScan([uint16]$Keys.Vk, [uint16]$Keys.Scan, $true) }
    Start-Sleep -Milliseconds 30
    if (-not $Sequential) { [array]::Reverse($mods); foreach ($m in $mods) { [Win]::Key([uint16]$m, $true); Start-Sleep -Milliseconds 20 } }
    Start-Sleep -Milliseconds 700
}

$script:StudyLeft = $false
$script:StudyRestart = $false
$script:StudyJs = @'
window.__e=[];window.__m=1;window.__c=0;addEventListener('keydown',function(e){window.__e.push(e);},true);addEventListener('compositionstart',function(){window.__c=1;},true);addEventListener('compositionend',function(){window.__c=0;},true);'ok'
'@
$script:StudyRead = @'
JSON.stringify(window.__e.filter(function(e){return ['Control','Shift','Alt','Meta'].indexOf(e.key)<0;}).map(function(e){return e.key+'|'+e.code+'|'+(e.ctrlKey?'C':'')+(e.shiftKey?'S':'')+(e.altKey?'A':'')+(e.metaKey?'M':'')+(e.isComposing?'I':'')+(e.defaultPrevented?'P':'');}))
'@
$script:StudyState = @'
JSON.stringify({w:innerWidth,d:devicePixelRatio,m:!!window.__m,c:window.__c,ui:['.palette-list','.search-input','.preview-body','.raw-pre','.modal-overlay','.settings-modal'].filter(function(s){return document.querySelector(s);}).join(',')})
'@

# The page, ready: the layout asked for, confirmed on the window that takes the keys (as Test-Layout does).
function Start-StudyApp([string]$Klid, [bool]$Ime, [bool]$ImeOn) {
    Start-Omriss $Exe $script:StudyDoc $Out
    if ($Ime) { Enable-JapaneseIme; Start-Sleep -Seconds 1 }
    [void][Win]::ChangeLayout($script:Hwnd, $Klid)
    $target = [Win]::FindChildHandle($script:Hwnd, 'Chrome_RenderWidgetHostHWND')
    if ($target -ne [IntPtr]::Zero) { [void][Win]::ChangeLayout($target, $Klid) }
    Start-Sleep -Seconds 1
    $keyWindow = $(if ($target -ne [IntPtr]::Zero) { $target } else { $script:Hwnd })
    $deadline = (Get-Date).AddSeconds(3)
    while ((Get-Date) -lt $deadline -and -not ([Win]::LayoutOf($keyWindow)).EndsWith($Klid.Substring(4), [StringComparison]::OrdinalIgnoreCase)) { Start-Sleep -Milliseconds 200 }
    $now = [Win]::LayoutOf($keyWindow)
    $confirmed = $now.EndsWith($Klid.Substring(4), [StringComparison]::OrdinalIgnoreCase)
    Write-Log ('study: layout asked for ' + $Klid + ', the window that takes the keys has ' + $now + '; confirmed: ' + $confirmed)
    [void](Wait-Js 'document.querySelector("textarea")' 30)
    [void](Invoke-Cdp $script:StudyJs)
    if ($ImeOn) {
        Focus-Field $Section 60
        [Win]::Key(0x16, $false); [Win]::Key(0x16, $true)     # VK_IME_ON
        Start-Sleep -Milliseconds 700
    }
    return $confirmed
}

function Test-StudyEditor { return ((Invoke-Cdp '!!document.querySelector("textarea")') -eq $true) }

# One chord, from one place. Adds one record; says whether the editor is still there to go on with.
function Measure-StudyChord($Chord, [string]$Klid, [string]$Condition, [string]$Where, [bool]$Sequential, [bool]$Composing) {
    $label = ('keys: ' + $Condition + ' ' + $Where + ' ' + $Chord.Name)
    $keys = Get-ChordKeys $Chord $Klid
    if ($keys.Why) { Add-Result $label 'record' ('not sent; ' + $keys.Why); return }
    if ($Where -eq 'field') { Focus-Field $Section 60 }
    else { [void](Invoke-Cdp 'document.activeElement && document.activeElement.blur(); "ok"'); Click-Js 'document.querySelector("[aria-label=\"Document Map\"]")' 8 'the Document Map'; Start-Sleep -Milliseconds 300 }
    if ($Composing) { Send-Text 'ka' 60; Start-Sleep -Milliseconds 500 }
    [void](Invoke-Cdp 'window.__e=[];"ok"')
    $s0 = (Invoke-Cdp $script:StudyState) | ConvertFrom-Json
    $comp = $(if ($Composing) { '; composition active before ' + [bool]$s0.c } else { '' })
    $w0 = Get-WindowSet
    $sent = ('vk ' + $(if ($keys.Direct) { '0x{0:X}' -f $keys.Vk } else { '0x{0:X} scan 0x{1:X}' -f $keys.Vk, $keys.Scan }) + ' mods ' + $(if ($keys.Ctrl) { 'C' }) + $(if ($keys.Shift) { 'S' }) + $(if ($keys.Alt) { 'A' }))
    Send-StudyChord $keys $Sequential
    $seen = [string](Invoke-Cdp $script:StudyRead)
    $s1 = (Invoke-Cdp $script:StudyState) | ConvertFrom-Json
    $w1 = Get-WindowSet
    $new = @($w1 | Where-Object { $w0 -notcontains $_ })
    Add-Result $label 'record' ('sent ' + $sent + '; seen ' + $seen + '; ui ' + $(if ($s1.ui) { $s1.ui } else { '(none)' }) + '; width ' + $s0.w + ' to ' + $s1.w + '; ratio ' + $s0.d + ' to ' + $s1.d + '; page kept ' + $s1.m + '; new windows ' + $(if ($new.Count) { $new -join ' ; ' } else { '(none)' }) + $comp)
    # Back to the editor, whatever the chord opened.
    for ($i = 0; $i -lt 3 -and ((Invoke-Cdp $script:StudyState | ConvertFrom-Json).ui); $i++) { Send-Chord @('Escape'); Start-Sleep -Milliseconds 400 }
    if ($Composing) { Send-Chord @('Escape'); Start-Sleep -Milliseconds 200; Send-Chord @('Escape'); Start-Sleep -Milliseconds 200 }
    # What the chord opened, or a composition, may leave the next one without the editor: start again, as after a failure.
    $script:StudyRestart = ($Composing -or [bool]((Invoke-Cdp $script:StudyState | ConvertFrom-Json).ui) -or -not (Test-StudyEditor))
}

function Invoke-StudyRun([string]$Condition, [string]$Klid, [bool]$Ime, [bool]$Sequential, [bool]$Composing, [string[]]$Wheres) {
    $imeOn = $Condition -like 'IME-*'
    foreach ($chord in $script:KeyStudy) {
        foreach ($where in $Wheres) {
            try {
                if (-not (Test-StudyEditor)) { throw 'the editor is not on the page' }
                $script:StudyRestart = $false
                Measure-StudyChord $chord $Klid $Condition $where $Sequential $Composing
                if ($script:StudyRestart) {
                    try { Stop-Omriss } catch { }
                    [void](Start-StudyApp $Klid $Ime $imeOn)
                }
            }
            catch {
                Add-Result ('keys: ' + $Condition + ' ' + $where + ' ' + $chord.Name) 'record' ('could not be measured: ' + $_.Exception.Message)
                # What a chord opened may have taken the page out of reach: start again, in the same layout.
                try { Stop-Omriss } catch { }
                try { [void](Start-StudyApp $Klid $Ime $imeOn) } catch { Write-Log ('study: could not start again: ' + $_.Exception.Message); return }
            }
        }
    }
}

function Run-KeyStudy {
    $dir = Join-Path $work 'keystudy'
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $script:StudyDoc = Join-Path $dir 'keys.md'
    Write-Bytes $script:StudyDoc ("# Keys`n`nSome text for the keys to act on.`n`n## A section`n`nmore`n")
    $layouts = @(@('US', '00000409', $false), @('German-QWERTZ', '00000407', $false), @('French-AZERTY', '0000040C', $false), @('Japanese-JIS', '00000411', $true), @('Arabic', '00000401', $false))
    foreach ($l in $layouts) {
        try {
            $confirmed = Start-StudyApp $l[1] $l[2] $false
            Add-Result ('keys: ' + $l[0] + ' layout') 'record' ('asked for ' + $l[1] + '; confirmed on the window that takes the keys: ' + $confirmed)
            Invoke-StudyRun $l[0] $l[1] $l[2] $false $false @('page', 'field')
        }
        catch { Add-Result ('keys: ' + $l[0] + ' layout') 'record' ('could not be measured: ' + $_.Exception.Message) }
        finally { try { Stop-Omriss } catch { } }
    }
    # Sticky Keys: every modifier pressed on its own, then the key. The US layout.
    try {
        $before = [Win]::GetSticky()
        $on = [Win]::SetSticky($true)
        Add-Result 'keys: Sticky Keys setting' 'record' ('before ' + $before + '; switched on: ' + $on + '; now ' + [Win]::GetSticky())
        [void](Start-StudyApp '00000409' $false $false)
        # The control: one tap of Ctrl, then ask the system whether it holds Ctrl. With Sticky Keys at work it does.
        [Win]::Key(0xA2, $false); Start-Sleep -Milliseconds 50; [Win]::Key(0xA2, $true); Start-Sleep -Milliseconds 300
        $held = [Win]::Held(0x11)
        [Win]::Key(0xA2, $false); Start-Sleep -Milliseconds 50; [Win]::Key(0xA2, $true); Start-Sleep -Milliseconds 300
        Add-Result 'keys: Sticky Keys control' 'record' ('after one tap of Ctrl the system says: ' + $held + '; after a second tap: ' + [Win]::Held(0x11))
        Invoke-StudyRun 'Sticky' '00000409' $false $true $false @('field')
        # The same with the left-hand modifier keys by name, as a keyboard sends them.
        $script:StudyLeft = $true
        Invoke-StudyRun 'Sticky-left' '00000409' $false $true $false @('field')
    }
    catch { Add-Result 'keys: Sticky Keys setting' 'record' ('could not be measured: ' + $_.Exception.Message) }
    finally { $script:StudyLeft = $false; try { Stop-Omriss } catch { }; [void][Win]::SetSticky($false) }
    # The Japanese input method, switched on: idle, and with a word being composed. The Japanese layout.
    try {
        [void](Start-StudyApp '00000411' $true $true)
        Invoke-StudyRun 'IME-idle' '00000411' $true $false $false @('field')
        Invoke-StudyRun 'IME-composing' '00000411' $true $false $true @('field')
    }
    catch { Add-Result 'keys: input method' 'record' ('could not be measured: ' + $_.Exception.Message) }
    finally { try { Stop-Omriss } catch { } }
}

# -- the two measurements for RFC-080 and the contrast themes (RFC-091 3.1 items 3 and 4) --
# Results recorded for the architect, not pass or fail. They change the runner's settings and put them
# back, so this item runs last.

function Measure-Page([string]$Label) {
    $j = Invoke-Cdp '(function(){var b=getComputedStyle(document.body).fontSize;var t=document.querySelector("textarea");var tt=t?getComputedStyle(t).fontSize:"(no text area)";var h=document.querySelector("h1,h2");return JSON.stringify({body:b,textarea:tt,heading:h?getComputedStyle(h).fontSize:"(none)",dpr:window.devicePixelRatio,forced:matchMedia("(forced-colors: active)").matches,contrast:matchMedia("(prefers-contrast: more)").matches,dark:matchMedia("(prefers-color-scheme: dark)").matches});})()'
    return ($j | ConvertFrom-Json)
}

# The page with the file open: waits for the Document Map, opens the first card if there is one, and says what is on the page.
# -- RFC-080 section 11.1.4, 11.1.6: the colors ----------------------------------------------------------
# A palette's token, as crates/app/assets/style.css writes it, as the rgb() the page computes.
function Palette-Rgb([string]$Palette, [string]$Token) {
    $css = [IO.File]::ReadAllText((Join-Path $PSScriptRoot '..\..\crates\app\assets\style.css'))
    if ($Palette -eq 'dark') { $head = ':root, [data-colors="dark"]' } else { $head = "`n" + '[data-colors="' + $Palette + '"]' }
    $at = $css.IndexOf($head, [StringComparison]::Ordinal)
    if ($at -lt 0) { throw ('style.css has no palette ' + $Palette) }
    $open = $css.IndexOf('{', $at)
    $block = $css.Substring($open, $css.IndexOf('}', $open) - $open)
    if ($block -notmatch ('--' + $Token + ':\s*#([0-9a-fA-F]{2})([0-9a-fA-F]{2})([0-9a-fA-F]{2})')) { throw ('palette ' + $Palette + ' has no --' + $Token) }
    return ('rgb(' + [Convert]::ToInt32($Matches[1], 16) + ', ' + [Convert]::ToInt32($Matches[2], 16) + ', ' + [Convert]::ToInt32($Matches[3], 16) + ')')
}

# Every computed color of the page that is not a system color, as JSON: [count, first ten]. Under a contrast
# theme the page draws no colors of its own (what is drawn is Canvas, CanvasText, ButtonFace, ...).
$script:AuditColors = '(function(){var names=["Canvas","CanvasText","ButtonFace","ButtonText","Field","FieldText","Highlight","HighlightText","LinkText","VisitedText","ActiveText","GrayText","Mark","MarkText"];var probe=document.createElement("span");document.body.appendChild(probe);var ok={};names.forEach(function(n){probe.style.color=n;ok[getComputedStyle(probe).color]=n;});probe.remove();var bad=[];var seen=0;Array.from(document.querySelectorAll("body, body *")).forEach(function(e){var s=getComputedStyle(e);if(s.display==="none")return;seen++;var tag=e.tagName.toLowerCase()+(e.className&&typeof e.className==="string"?"."+e.className.split(" ")[0]:"");var chk=function(what,v){if(!v||v==="transparent")return;var m=/^rgba?\((\d+), (\d+), (\d+)(?:, ([\d.]+))?\)$/.exec(v);if(m&&m[4]!==undefined&&parseFloat(m[4])===0)return;var key=m?"rgb("+m[1]+", "+m[2]+", "+m[3]+")":v;if(!ok[key])bad.push(tag+" "+what+" "+v);};chk("color",s.color);chk("background-color",s.backgroundColor);if(e instanceof SVGElement){chk("fill",s.fill);}["Top","Right","Bottom","Left"].forEach(function(side){if(parseFloat(s["border"+side+"Width"])>0&&s["border"+side+"Style"]!=="none")chk("border-"+side.toLowerCase(),s["border"+side+"Color"]);});});return JSON.stringify({seen:seen,count:bad.length,first:bad.slice(0,10)});})()'

function Run-Colors {
    $label = 'colors'
    $dir = Join-Path $work 'colors'
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $md = Join-Path $dir 'colors.md'
    Write-Bytes $md ("# Colors`n`nSome words to look at.`n")
    $file = Join-Path (Join-Path $env:APPDATA 'omriss') 'settings.toml'
    $english = $script:Utf8.GetBytes("language = `"en`"`n")
    $bg = 'getComputedStyle(document.body).backgroundColor'
    $fg = 'getComputedStyle(document.body).color'
    try {
        # Chosen in the dialog: the page says it, draws it, and the file keeps it.
        Start-Omriss $Exe $md $Out -SettingsBytes $english
        if (-not (Wait-Js 'document.querySelector("textarea.body-editor")' 60)) { throw 'no editor on the page' }
        Click-Js '(document.querySelector("#toolbar-settings-btn"))' 20 'the settings button'
        if (-not (Wait-Js 'document.querySelector(".settings-modal")' 15)) { throw 'no settings dialog' }
        $radios = [int](Invoke-Cdp 'document.querySelectorAll("input[name=settings-colors]").length')
        if ($radios -ne 5) { throw ('the dialog offers ' + $radios + ' choices of colors, not 5') }
        $computer = [string](Invoke-Cdp 'document.querySelector(".settings-swatch[data-colors=computer]").textContent')
        if ($computer -notmatch 'currently: ') { throw ('the computer''s choice does not say what it is now: ' + $computer) }
        $said = @()
        foreach ($p in 'dark-high', 'light-high', 'light', 'dark') {
            Click-Js ('(document.querySelector("input[name=settings-colors][value=\"' + $p + '\"]"))') 20 ('the ' + $p + ' choice')
            $want = Palette-Rgb $p 'bg'
            if (-not (Wait-Js ('document.documentElement.dataset.colors==="' + $p + '"&&' + $bg + '==="' + $want + '"') 15)) { throw ($p + ': the page says ' + (Invoke-Cdp 'document.documentElement.dataset.colors') + ' and draws ' + (Invoke-Cdp $bg) + ', not ' + $want) }
            $wantText = Palette-Rgb $p 'text'
            $gotText = [string](Invoke-Cdp $fg)
            if ($gotText -ne $wantText) { throw ($p + ': the text is ' + $gotText + ', not ' + $wantText) }
            $deadline = (Get-Date).AddSeconds(15); $kept = ''
            while ((Get-Date) -lt $deadline) { if (Test-Path $file) { $kept = Read-Text $file; if ($kept -match ('colors = "' + $p + '"')) { break } }; Start-Sleep -Milliseconds 300 }
            if ($kept -notmatch ('colors = "' + $p + '"')) { throw ($p + ': the file does not say so: ' + $kept) }
            $said += ($p + ' ' + $want)
        }
        Add-Result ($label + ': chosen') 'pass' ('each palette is said on the page, drawn (background, text from style.css) and kept in the file: ' + ($said -join '; '))
        Click-Js '(document.querySelector("input[name=settings-colors][value=\"dark-high\"]"))' 20 'dark high contrast'
        if (-not (Wait-Js 'document.documentElement.dataset.colors==="dark-high"' 15)) { throw 'dark-high not set again' }
        Send-Chord @('Escape')
        if (-not (Wait-Js '!document.querySelector(".settings-modal")' 15)) { throw 'the settings dialog stayed' }
        Stop-Omriss

        # The next start opens in the palette kept, from the page's head.
        Start-Omriss $Exe $md $Out -KeepSettings
        if (-not (Wait-Js 'document.querySelector("textarea.body-editor")' 60)) { throw 'no editor after the restart' }
        $now = [string](Invoke-Cdp 'document.documentElement.dataset.colors')
        $drawn = [string](Invoke-Cdp $bg)
        if ($now -ne 'dark-high' -or $drawn -ne (Palette-Rgb 'dark-high' 'bg')) { throw ('the next start opens in ' + $now + ' drawing ' + $drawn) }
        Add-Result ($label + ': next start') 'pass' ('opens in the palette kept: ' + $now + ', background ' + $drawn)
        Stop-Omriss

        # No choice: the computer's, which follows the system's own settings (the page asks, the style sheet follows).
        Start-Omriss $Exe $md $Out -SettingsBytes $english
        if (-not (Wait-Js 'document.querySelector("textarea.body-editor")' 60)) { throw 'no editor with no choice' }
        $attr = [string](Invoke-Cdp 'document.documentElement.dataset.colors')
        if ($attr -ne 'computer') { throw ('with no choice the page says ' + $attr + ', not computer') }
        Add-Result ($label + ': the computer') 'pass' ('with no choice the page says computer and draws ' + (Invoke-Cdp $bg))
    }
    catch { Add-Result $label 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
    finally { try { Stop-Omriss } catch { } }

    # The four classic contrast themes: the page draws no colors of its own, and the focus is seen.
    $themeDir = Join-Path $env:SystemRoot 'Resources\Ease of Access Themes'
    $present = @()
    try { $present = @(Get-ChildItem -Path $themeDir -Filter '*.theme' -ErrorAction Stop | ForEach-Object { $_.Name }) } catch { }
    $dark = $script:Utf8.GetBytes("language = `"en`"`ncolors = `"dark-high`"`n")
    $light = $script:Utf8.GetBytes("language = `"en`"`ncolors = `"light`"`n")
    foreach ($t in @(@('High Contrast 1', 'hc1.theme'), @('High Contrast 2', 'hc2.theme'), @('High Contrast Black', 'hcblack.theme'), @('High Contrast White', 'hcwhite.theme'))) {
        $tl = ('contrast theme ' + $t[0])
        if ($present -notcontains $t[1]) { Add-Result $tl 'FAIL' ('the runner has no ' + $t[1] + ' (it has: ' + ($present -join ', ') + ')'); continue }
        try {
            Start-Process -FilePath (Join-Path $themeDir $t[1])
            Start-Sleep -Seconds 12
            Get-Process -Name SystemSettings -ErrorAction SilentlyContinue | ForEach-Object { try { $_.Kill() } catch { } }
            # A palette is chosen: under the theme it must give way (a build that draws its own colors fails here).
            foreach ($settings in @(@('dark-high', $dark), @('light', $light))) {
                Start-Omriss $Exe $md $Out -SettingsBytes $settings[1]
                if (-not (Wait-Js 'document.querySelector("textarea.body-editor")' 60)) { throw 'no editor on the page' }
                if (-not (Wait-Js 'matchMedia("(forced-colors: active)").matches' 20)) { throw 'the theme did not force colors (forced-colors is not active)' }
                # In every view (RFC-080 section 13 item 8), not the editor only: Settings, the Preview and the overview too.
                $script:Seen = @()
                $palette = $settings[0]
                $theme = $t[0]
                Each-View {
                    param($view)
                    $a = (Invoke-Cdp $script:AuditColors) | ConvertFrom-Json
                    if ($a.seen -lt 10) { throw ($view + ': only ' + $a.seen + ' elements were looked at') }
                    if ($a.count -ne 0) { throw ($theme + ', ' + $palette + ' chosen, ' + $view + ': ' + $a.count + ' computed colors are not system colors, e.g. ' + ($a.first -join '; ')) }
                    $script:Seen += ($view + ' ' + $a.seen)
                }
                $a = [pscustomobject]@{ seen = ($script:Seen -join ' / ') }
                # Back in the Writing Area, for the focus.
                Click-Js '(document.querySelector(".card-title"))' 20 'a card, back to its section'
                if (-not (Wait-Js 'document.querySelector("textarea.body-editor")' 15)) { throw 'no editor to come back to' }
                # The focus: a key moves it to a control, which is seen (an outline of 2 px or more, in a system color).
                Send-Chord @('Tab')
                Start-Sleep -Milliseconds 400
                $ring = (Invoke-Cdp '(function(){var e=document.activeElement;if(!e||e===document.body)return JSON.stringify({none:true});var s=getComputedStyle(e);var p=document.createElement("span");document.body.appendChild(p);p.style.color="Highlight";var h=getComputedStyle(p).color;p.remove();return JSON.stringify({tag:e.tagName+"#"+e.id,style:s.outlineStyle,width:parseFloat(s.outlineWidth),color:s.outlineColor,highlight:h});})()') | ConvertFrom-Json
                if ($ring.PSObject.Properties['none']) { throw 'a key did not move the focus to a control' }
                if ($ring.style -eq 'none' -or $ring.width -lt 2) { throw ('the focus is not seen on ' + $ring.tag + ': outline ' + $ring.style + ' ' + $ring.width + ' px') }
                if ($ring.color -ne $ring.highlight) { throw ('the focus ring on ' + $ring.tag + ' is ' + $ring.color + ', not the theme''s Highlight ' + $ring.highlight) }
                Add-Result ($tl + ': ' + $settings[0] + ' chosen') 'pass' ('forced colors active; ' + $a.seen + ' elements, every computed color a system color; the focus on ' + $ring.tag + ' is a ' + $ring.width + ' px ' + $ring.style + ' ' + $ring.color + ' (Highlight)')
                Stop-Omriss
            }
        }
        catch { Add-Result $tl 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
        finally { try { Stop-Omriss } catch { } }
    }
    try { $aero = Join-Path $env:SystemRoot 'Resources\Themes\aero.theme'; if (Test-Path $aero) { Start-Process -FilePath $aero; Start-Sleep -Seconds 8; Get-Process -Name SystemSettings -ErrorAction SilentlyContinue | ForEach-Object { try { $_.Kill() } catch { } } } } catch { }
    Add-Result 'contrast themes of Windows 11' 'record' 'Aquatic, Desert, Dusk and Night sky are not on the runner (only the four classic themes are); they are not checked here'
}

# -- RFC-080 section 5.1, 5.5 (PR 4): the font for writing and the line spacing ---------------------
function Run-Writing {
    $label = 'writing'
    $dir = Join-Path $work 'writing'
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $md = Join-Path $dir 'writing.md'
    $lines = (1..30 | ForEach-Object { 'Line ' + $_ + ' of the writing.' }) -join "`n"
    Write-Bytes $md ("# Writing`n`n" + $lines + "`n")
    $file = Join-Path (Join-Path $env:APPDATA 'omriss') 'settings.toml'
    $english = $script:Utf8.GetBytes("language = `"en`"`n")
    $editor = 'document.querySelector("textarea.body-editor")'
    $family = ('getComputedStyle(' + $editor + ').fontFamily')
    $lineh = ('parseFloat(getComputedStyle(' + $editor + ').lineHeight)')
    $size = ('parseFloat(getComputedStyle(' + $editor + ').fontSize)')
    try {
        Start-Omriss $Exe $md $Out -SettingsBytes $english
        if (-not (Wait-Js $editor 60)) { throw 'no editor on the page' }
        $f0 = [string](Invoke-Cdp $family)
        $h0 = [double](Invoke-Cdp $lineh)
        $s0 = [double](Invoke-Cdp $size)
        if ($f0 -notmatch 'monospace') { throw ('the writing does not start in the monospace stack: ' + $f0) }
        if ([Math]::Abs($h0 - $s0 * 1.6) -gt 0.2) { throw ('the line height is ' + $h0 + ' px at a font of ' + $s0 + ' px, not 1.6 times') }
        Click-Js '(document.querySelector("#toolbar-settings-btn"))' 20 'the settings button'
        if (-not (Wait-Js 'document.querySelector(".settings-modal")' 15)) { throw 'no settings dialog' }
        if ([int](Invoke-Cdp 'document.querySelectorAll("input[name=settings-font]").length') -ne 0) { throw 'the font is shown before its disclosure is opened' }
        Click-Js '(document.querySelector("[aria-controls=settings-panel-display]"))' 20 'the Display disclosure'
        if (-not (Wait-Js 'document.querySelectorAll("input[name=settings-font]").length===3&&document.querySelectorAll("input[name=settings-spacing]").length===3' 15)) { throw 'the Display disclosure does not offer 3 fonts and 3 spacings' }
        Click-Js '(document.querySelector("input[name=settings-font][value=\"serif\"]"))' 20 'the serif choice'
        if (-not (Wait-Js ('document.documentElement.dataset.writingFont==="serif"&&/Iowan|Palatino|Georgia|Mincho|serif/.test(' + $family + ')&&!/monospace/.test(' + $family + ')') 15)) { throw ('serif: the writing is in ' + (Invoke-Cdp $family) + ' and the root says ' + (Invoke-Cdp 'document.documentElement.dataset.writingFont')) }
        # The place in the text is kept when the spacing changes (RFC-080 section 13 item 6): half way down stays half way down.
        # The browser's own scroll anchoring would keep the place by itself and hide whether the page does: it is off for the field.
        [void](Invoke-Cdp ('(function(){var e=' + $editor + ';e.style.overflowAnchor="none";e.scrollTop=e.scrollHeight/2;return 1;})()'))
        Start-Sleep -Milliseconds 400
        $place0 = [double](Invoke-Cdp ('(function(){var e=' + $editor + ';return e.scrollTop/e.scrollHeight;})()'))
        if ($place0 -lt 0.05) { throw ('the writing did not scroll (the place is ' + $place0 + ')') }
        Click-Js '(document.querySelector("input[name=settings-spacing][value=\"loose\"]"))' 20 'the loose choice'
        if (-not (Wait-Js ($lineh + ' > ' + ($h0 * 1.4)) 15)) { throw ('loose: the line height is still ' + (Invoke-Cdp $lineh) + ' px') }
        $h1 = [double](Invoke-Cdp $lineh)
        $s1 = [double](Invoke-Cdp $size)
        if ([Math]::Abs($h1 - $s1 * 1.6 * 1.5) -gt 0.3) { throw ('loose: the line height is ' + $h1 + ' px at ' + $s1 + ' px, not 1.6 * 1.5 times') }
        $deadline = (Get-Date).AddSeconds(15); $kept = ''
        while ((Get-Date) -lt $deadline) { if (Test-Path $file) { $kept = Read-Text $file; if ($kept -match 'writing_font = "serif"' -and $kept -match 'line_spacing = "loose"') { break } }; Start-Sleep -Milliseconds 300 }
        if ($kept -notmatch 'writing_font = "serif"' -or $kept -notmatch 'line_spacing = "loose"') { throw ('the file does not say serif and loose: ' + $kept) }
        Start-Sleep -Milliseconds 500
        $place1 = [double](Invoke-Cdp ('(function(){var e=' + $editor + ';return e.scrollTop/e.scrollHeight;})()'))
        if ([Math]::Abs($place1 - $place0) -gt 0.03) { throw ('the place in the text was ' + $place0 + ' of it and is ' + $place1 + ' after the spacing changed') }
        Add-Result ($label + ': the place') 'pass' ('half way down the text (' + $place0 + ') stays at ' + $place1 + ' when the spacing becomes loose')
        $f1 = [string](Invoke-Cdp $family)
        Add-Result ($label + ': chosen') 'pass' ('serif, loose: the writing ' + $f0 + ' -> ' + $f1 + '; the line height ' + $h0 + ' -> ' + $h1 + ' px (1.5 times); the file says writing_font = "serif" and line_spacing = "loose"')
        # The two fonts and the spacing are in each place the writing is: the plain file text too.
        Send-Chord @('Escape')
        if (-not (Wait-Js '!document.querySelector(".settings-modal")' 15)) { throw 'the settings dialog stayed' }
        Send-Chord @('Ctrl', 'Backtick')
        if (-not (Wait-Js 'document.querySelector(".raw-code")' 15)) { throw 'no plain file text' }
        $rawFamily = [string](Invoke-Cdp 'getComputedStyle(document.querySelector(".raw-code")).fontFamily')
        $rawSize = [double](Invoke-Cdp 'parseFloat(getComputedStyle(document.querySelector(".raw-code")).fontSize)')
        $rawLine = [double](Invoke-Cdp 'parseFloat(getComputedStyle(document.querySelector(".raw-code")).lineHeight)')
        if ($rawFamily -match 'monospace' -or $rawFamily -ne $f1) { throw ('the plain file text is in ' + $rawFamily + ', the writing in ' + $f1) }
        if ([Math]::Abs($rawLine - $rawSize * 1.65 * 1.5) -gt 0.3) { throw ('the plain file text has a line height of ' + $rawLine + ' px at ' + $rawSize + ' px, not 1.65 * 1.5 times') }
        Add-Result ($label + ': plain file text') 'pass' ('follows the font (' + $rawFamily + ') and the spacing (' + $rawLine + ' px at ' + $rawSize + ' px)')
        Send-Chord @('Ctrl', 'Backtick')
        # The caret returns where it was (RFC-080 section 13 item 7): after the Preview, and after the plain file text.
        if (-not (Wait-Js $editor 15)) { throw 'no editor to put the caret in' }
        [void](Invoke-Cdp ('(function(){var e=' + $editor + ';e.focus();e.setSelectionRange(5, 9);e.dispatchEvent(new Event("keyup", {bubbles:true}));return 1;})()'))
        Start-Sleep -Milliseconds 300
        $at = '(function(){var e=document.querySelector("textarea.body-editor");return e.selectionStart + "," + e.selectionEnd;})()'
        Click-Js '(document.querySelector(".btn-preview"))' 20 'the Preview button'
        if (-not (Wait-Js 'document.querySelector(".preview-body")' 15)) { throw 'no preview' }
        Click-Js '(document.querySelector(".preview-back"))' 20 'the button back from the preview'
        if (-not (Wait-Js $editor 15)) { throw 'the preview stayed' }
        Start-Sleep -Milliseconds 400
        $afterPreview = [string](Invoke-Cdp $at)
        if ($afterPreview -ne '5,9') { throw ('after the Preview the caret is at ' + $afterPreview + ', not 5,9') }
        Send-Chord @('Ctrl', 'Backtick')
        if (-not (Wait-Js 'document.querySelector(".raw-code")' 15)) { throw 'no plain file text (caret)' }
        Send-Chord @('Ctrl', 'Backtick')
        if (-not (Wait-Js $editor 15)) { throw 'the plain file text stayed' }
        Start-Sleep -Milliseconds 400
        $afterRaw = [string](Invoke-Cdp $at)
        if ($afterRaw -ne '5,9') { throw ('after the plain file text the caret is at ' + $afterRaw + ', not 5,9') }
        Add-Result ($label + ': the caret') 'pass' 'the selection 5 to 9 is where it was after the Preview and after the plain file text'
        Stop-Omriss

        # The next start opens in them, from the page's head.
        Start-Omriss $Exe $md $Out -KeepSettings
        if (-not (Wait-Js $editor 60)) { throw 'no editor after the restart' }
        $now = [string](Invoke-Cdp 'document.documentElement.dataset.writingFont + "/" + document.documentElement.dataset.lineSpacing')
        if ($now -ne 'serif/loose') { throw ('the next start opens in ' + $now) }
        $h2 = [double](Invoke-Cdp $lineh)
        if ([Math]::Abs($h2 - $h1) -gt 0.3) { throw ('the next start has a line height of ' + $h2 + ' px, not ' + $h1) }
        Add-Result ($label + ': next start') 'pass' ('opens in ' + $now + ', line height ' + $h2 + ' px')
        # Where it fits: the writing in each font at each spacing, in the default window and where a factor of 1.5 puts it.
        foreach ($font in 'sans', 'serif', 'mono') {
            foreach ($spacing in 'normal', 'loose') {
                Click-Js '(document.querySelector("#toolbar-settings-btn"))' 20 'the settings button'
                if (-not (Wait-Js 'document.querySelector(".settings-modal")' 15)) { throw 'no settings dialog' }
                if (-not (Wait-Js 'document.querySelector("input[name=settings-font]")' 5)) { Click-Js '(document.querySelector("[aria-controls=settings-panel-display]"))' 20 'the Display disclosure' }
                Click-Js ('(document.querySelector("input[name=settings-font][value=\"' + $font + '\"]"))') 20 ('the ' + $font + ' choice')
                Click-Js ('(document.querySelector("input[name=settings-spacing][value=\"' + $spacing + '\"]"))') 20 ('the ' + $spacing + ' choice')
                foreach ($win in @(1080, 720), @(720, 480)) {
                    $r = New-Object Win+RECT
                    [void][Win]::GetWindowRect($script:Hwnd, [ref]$r)
                    [void][Win]::MoveWindow($script:Hwnd, $r.Left, $r.Top, $win[0], $win[1], $true)
                    Start-Sleep -Seconds 2
                    Test-Fits ('settings-' + $font + '-' + $spacing + '-' + $win[0] + 'x' + $win[1])
                }
                Send-Chord @('Escape')
                if (-not (Wait-Js '!document.querySelector(".settings-modal")' 15)) { throw 'the settings dialog stayed' }
                foreach ($win in @(1080, 720), @(720, 480)) {
                    $r = New-Object Win+RECT
                    [void][Win]::GetWindowRect($script:Hwnd, [ref]$r)
                    [void][Win]::MoveWindow($script:Hwnd, $r.Left, $r.Top, $win[0], $win[1], $true)
                    Start-Sleep -Seconds 2
                    Test-Fits ('writing-' + $font + '-' + $spacing + '-' + $win[0] + 'x' + $win[1])
                }
            }
        }
        Stop-Omriss

        # A name this build does not have is a wrong value: the writing is as it always was, and the file is not touched.
        $wrong = $script:Utf8.GetBytes("language = `"en`"`nwriting_font = `"comic`"`nline_spacing = 2`n")
        Start-Omriss $Exe $md $Out -SettingsBytes $wrong
        if (-not (Wait-Js $editor 60)) { throw 'no editor with wrong values' }
        $now = [string](Invoke-Cdp 'document.documentElement.dataset.writingFont + "/" + document.documentElement.dataset.lineSpacing')
        if ($now -ne 'mono/normal') { throw ('wrong values: the page is in ' + $now) }
        if (-not (Wait-Js 'document.body.innerText.indexOf("could not be read")>=0&&document.body.innerText.indexOf("font for writing")>=0&&document.body.innerText.indexOf("line spacing")>=0' 15)) { throw ('the notice does not name the font and the spacing: ' + (Invoke-Cdp 'document.body.innerText.substring(0,400)')) }
        $text = Read-Text $file
        if ($text -notmatch 'writing_font = "comic"' -or $text -notmatch 'line_spacing = 2') { throw ('the file does not keep what it said: ' + $text) }
        Add-Result ($label + ': wrong values') 'pass' 'the page is in mono/normal, the notice names the font for writing and the line spacing, and the file keeps them as written'
    }
    catch { Add-Result $label 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
    finally { try { Stop-Omriss } catch { } }
}

# RFC-080 section 13 item 8: the audits look at more than the editor. Each view is opened, `Body` is run on it (with the
# view's name), and the view is left again: the Writing Area, Settings open, the Preview, and the overview. A view that
# cannot be reached is a failure of the check, not a view skipped.
function Each-View([scriptblock]$Body) {
    & $Body 'the Writing Area'
    Click-Js '(document.querySelector("#toolbar-settings-btn"))' 20 'the settings button'
    if (-not (Wait-Js 'document.querySelector(".settings-modal")' 15)) { throw 'no settings dialog' }
    Start-Sleep -Milliseconds 500
    & $Body 'Settings'
    Send-Chord @('Escape')
    if (-not (Wait-Js '!document.querySelector(".settings-modal")' 15)) { throw 'the settings dialog stayed' }
    Click-Js '(document.querySelector(".btn-preview"))' 20 'the Preview button'
    if (-not (Wait-Js 'document.querySelector(".preview-body")' 15)) { throw 'no preview' }
    Start-Sleep -Milliseconds 500
    & $Body 'the Preview'
    Click-Js '(document.querySelector(".preview-back"))' 20 'the button back from the preview'
    if (-not (Wait-Js 'document.querySelector(".body-editor")' 15)) { throw 'the preview stayed' }
    for ($i = 0; $i -lt 3 -and -not (Invoke-Cdp '!!document.querySelector(".overview-cards")'); $i++) {
        Click-Js '(document.querySelector(".breadcrumb-up"))' 20 'Up'
        Start-Sleep -Milliseconds 700
    }
    if (-not (Wait-Js 'document.querySelector(".overview-cards")' 15)) { throw 'no overview' }
    Start-Sleep -Milliseconds 500
    & $Body 'the overview'
}

# RFC-080 section 5.4 (PR 5): the clarity rules, as the page is drawn. Words beside the icons, nothing decorated, nothing small,
# grey only where it is named, a notice that needs the reader that can be dismissed.
function Run-Clarity {
    $label = 'clarity'
    $dir = Join-Path $work 'clarity'
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $md = Join-Path $dir 'clarity.md'
    Write-Bytes $md ("# Clarity`n`nSome text.`n`n## Inside`n`nMore text.`n")
    $english = $script:Utf8.GetBytes("language = `"en`"`n")
    try {
        Start-Omriss $Exe $md $Out -SettingsBytes $english
        Focus-Field $Section 90
        # Rule 2: the Search and the Up buttons say what they are in words, not in a picture and a tooltip.
        $search = [string](Invoke-Cdp '(document.querySelector(".toolbar-icon-btn")||{}).innerText||""')
        if ($search -notmatch 'Search') { throw ('the search button says "' + $search + '"') }
        $settings = [string](Invoke-Cdp '(document.querySelector("#toolbar-settings-btn")||{}).innerText||""')
        if ($settings -notmatch 'Settings') { throw ('the settings button says "' + $settings + '"') }
        $up = [string](Invoke-Cdp '(document.querySelector(".breadcrumb-up")||{}).innerText||"none"')
        if ($up -ne 'none' -and $up -notmatch 'Up') { throw ('the up button says "' + $up + '"') }
        # Rules 4 and 7, in every view (RFC-080 section 13 item 8): the Writing Area, Settings, the Preview and the overview.
        # Rule 4: nothing informational is italic, in capitals or below 0.875 of the base size (the document's own emphasis is its author's).
        # Rule 7: every control is a target of at least 32 px (growing with the text size).
        $least = [double](Invoke-Cdp '32 * parseFloat(getComputedStyle(document.documentElement).fontSize) / 16')
        $script:Viewed = @()
        Each-View {
            param($view)
            $bad = [string](Invoke-Cdp '(() => { const out = []; const floor = 0.875 * parseFloat(getComputedStyle(document.body).fontSize) - 0.01; for (const el of document.querySelectorAll("#main *, .modal-overlay *")) { if (el.closest(".preview-body")) continue; const own = Array.from(el.childNodes).some((n) => n.nodeType === 3 && n.textContent.trim()); if (!own) continue; const cs = getComputedStyle(el); const why = []; if (cs.fontStyle === "italic") why.push("italic"); if (cs.textTransform === "uppercase") why.push("capitals"); if (parseFloat(cs.fontSize) < floor) why.push(cs.fontSize); if (why.length) out.push((el.className || el.tagName) + " " + why.join(" ")); } return out.slice(0, 12).join("; "); })()')
            if ($bad -ne '') { throw ($view + ': decorated or small text: ' + $bad) }
            $few = [string](Invoke-Cdp ('(() => { const out = []; for (const c of document.querySelectorAll("#main button, #main input:not([type=hidden]), #main select, #main [role=button], #main [role=menuitem], .modal-overlay button, .modal-overlay input:not([type=hidden]), .modal-overlay select, .modal-overlay [role=button], .modal-overlay [role=menuitem]")) { const el = c.closest("label") || c; const r = el.getBoundingClientRect(); if (r.width && (r.width < ' + $least + ' - 0.5 || r.height < ' + $least + ' - 0.5)) out.push((el.className || el.tagName) + " " + Math.round(r.width) + "x" + Math.round(r.height)); } return out.slice(0, 12).join("; "); })()'))
            if ($few -ne '') { throw ($view + ': a target under ' + $least + ' px: ' + $few) }
            # Rule 9 (RFC-079 section 9 item 1): the interface's own words never stand in a place that says lang="" (the
            # user's text, of no known language). Such a place has no placeholder, aria-label, aria-description or alt; and
            # a field of it (input, textarea) is named by aria-labelledby, pointing at an element that has words and is not
            # itself under lang="".
            $words = [string](Invoke-Cdp '(() => { const out = []; for (const el of document.querySelectorAll("#main *, .modal-overlay *")) { if (!el.closest("[lang=\"\"]")) continue; const name = el.className || el.tagName; for (const a of ["placeholder", "aria-label", "aria-description", "alt"]) { if (el.getAttribute(a)) out.push(name + " has " + a); } if ((el.tagName === "INPUT" || el.tagName === "TEXTAREA") && el.getAttribute("lang") === "") { const ids = (el.getAttribute("aria-labelledby") || "").split(" ").filter(Boolean); if (!ids.length) out.push(name + " has no aria-labelledby"); for (const id of ids) { const n = document.getElementById(id); if (!n || !n.textContent.trim() || n.closest("[lang=\"\"]")) out.push(name + ": the name " + id + " is missing, empty or under lang=empty"); } } } return out.slice(0, 12).join("; "); })()')
            if ($words -ne '') { throw ($view + ': the interface''s words under a language unknown: ' + $words) }
            $fields = [int](Invoke-Cdp 'document.querySelectorAll("#main [lang=\"\"], .modal-overlay [lang=\"\"]").length')
            $seen = [int](Invoke-Cdp 'document.querySelectorAll("#main button, .modal-overlay button").length')
            if ($seen -lt 1) { throw ($view + ': no control was looked at') }
            $script:Viewed += ($view + ' (' + $seen + ' buttons, ' + $fields + ' places of the user''s text)')
        }
        Add-Result ($label + ': words, text and targets') 'pass' ('Search says "' + ($search -replace '\s+', ' ') + '", Settings says "' + ($settings -replace '\s+', ' ') + '", Up says "' + ($up -replace '\s+', ' ') + '"; no italic, capitals or small text; every control at least ' + $least + ' px; the interface''s words never under a language unknown, in every view: ' + ($script:Viewed -join ', '))
    }
    catch { Add-Result $label 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
    finally { try { Stop-Omriss } catch { } }
}

# RFC-079 section 10: a field never loses the words a sighted reader had. An empty section shows its hint in the field, in the
# interface's language, outside every lang="" element and aria-hidden; it goes when something is typed and comes back when the
# field is empty again; it takes no click. The Search box and the title field of the split dialog show their name as a label.
function Run-Hints {
    $label = 'hints'
    $dir = Join-Path $work 'hints'
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $md = Join-Path $dir 'hints.md'
    Write-Bytes $md ("# Hints`n")
    $english = $script:Utf8.GetBytes("language = `"en`"`n")
    $state = '(function(){var h=document.querySelector(".field-hint");if(!h)return "none";var r=h.getBoundingClientRect();var e=document.querySelector("textarea.body-editor").getBoundingClientRect();return h.getAttribute("aria-hidden")+"|"+h.getAttribute("data-words-for")+"|"+h.textContent+"|"+(r.width>0&&r.height>0)+"|"+(r.left>=e.left&&r.top>=e.top&&r.right<=e.right&&r.bottom<=e.bottom)+"|"+(h.closest("[lang=\"\"]")?"under":"free");})()'
    try {
        Start-Omriss $Exe $md $Out -SettingsBytes $english
        if (-not (Wait-Js 'document.querySelector("textarea.body-editor")' 60)) { throw 'no editor on the page' }
        if (-not (Wait-Js 'document.querySelector(".field-hint")' 15)) { throw 'an empty section shows no hint' }
        $seen = [string](Invoke-Cdp $state)
        if ($seen -notmatch '^true\|name-body-editor\|Write the body of this section.*\|true\|true\|free$') { throw ('the hint of an empty section is: ' + $seen) }
        # It does not look like typed text: the interface's font, not the writing font, and the muted color.
        $look = [string](Invoke-Cdp '(function(){var h=document.querySelector(".field-hint");var e=document.querySelector("textarea.body-editor");var t=document.createElement("span");t.style.color="var(--muted)";document.body.appendChild(t);var muted=getComputedStyle(t).color;t.remove();var c=getComputedStyle(h);return (c.fontFamily===getComputedStyle(document.body).fontFamily)+"|"+(c.fontFamily!==getComputedStyle(e).fontFamily)+"|"+(c.color===muted);})()')
        if ($look -ne 'true|true|true') { throw ('the hint looks like typed text (interface font, not the writing font, muted color): ' + $look) }
        # It takes no click: the field is clicked where the hint stands, and has the focus.
        Focus-Field $Section 30
        Send-Text 'a' 30
        if (-not (Wait-Js '!document.querySelector(".field-hint")' 15)) { throw 'the hint stays after a character is typed' }
        Send-Chord @('Back')
        if (-not (Wait-Js '!!document.querySelector(".field-hint")' 15)) { throw 'the hint does not come back when the field is empty again' }
        Add-Result ($label + ': empty section') 'pass' ('the hint is shown over the empty field (' + $seen + '), is gone after a character, and back after Backspace; the field took the click')
        # The Search box says its name once: the visible heading names the field, and there is no label above it as well.
        Send-Chord @('Ctrl', 'F')
        if (-not (Wait-Js 'document.querySelector("#search-heading")' 15)) { throw 'no search panel' }
        $name = [string](Invoke-Cdp '(function(){var h=document.getElementById("search-heading");var i=document.querySelector(".search-input");var r=h.getBoundingClientRect();return h.tagName+"|"+h.textContent+"|"+(r.width>0&&r.height>0)+"|"+i.getAttribute("aria-labelledby")+"|"+document.querySelectorAll(".search-overlay .field-label").length+"|"+document.querySelectorAll(".search-overlay .visually-hidden").length;})()')
        if ($name -notmatch '^H2\|Search\|true\|search-heading\|0\|0$') { throw ('the Search box name is: ' + $name) }
        Add-Result ($label + ': Search') 'pass' ('the Search box is named by its visible heading, once, with no label above it (' + $name + ')')
        Send-Chord @('Escape')
    }
    catch { Add-Result $label 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
    finally { try { Stop-Omriss } catch { } }
}

# RFC-080 section 5.4a (item 10, PR 6): the pictures beside the words of the buttons, as the page is drawn. A picture is
# the FIRST thing in its button, before the word; it is hidden from a screen reader and cannot take the focus; it is drawn
# in the color of the word beside it (fill = color: so it follows every palette and every contrast theme); and it is sized
# in em (1.25 times the button's font size). A button the table gives none has no picture at all.
function Run-Icons {
    $label = 'icons'
    $dir = Join-Path $work 'icons'
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $md = Join-Path $dir 'icons.md'
    Write-Bytes $md ("# Icons`n`nSome text.`n`n## Inside`n`nMore text.`n")
    $english = $script:Utf8.GetBytes("language = `"en`"`n")
    try {
        Start-Omriss $Exe $md $Out -SettingsBytes $english
        Focus-Field $Section 90
        # Every button on the page, with what its pictures are; and how many svg there are in all.
        $js = '(function(){var out=[];Array.prototype.forEach.call(document.querySelectorAll("button"),function(b){var word=(b.innerText||"").replace(/\s+/g," ").replace(/[\u2026]|\.\.\./g,"").trim();var icons=b.querySelectorAll("svg");var s=icons[0];var cs=s?getComputedStyle(s):null;var bs=getComputedStyle(b);out.push({word:word,n:icons.length,cls:s?s.getAttribute("class"):"",first:!!(s&&b.firstElementChild===s),hidden:s?s.getAttribute("aria-hidden"):"",focusable:s?s.getAttribute("focusable"):"",fill:cs?cs.fill:"",color:bs.color,w:s?parseFloat(cs.width):0,fs:parseFloat(bs.fontSize)});});return JSON.stringify({buttons:out,svgs:document.querySelectorAll("svg").length});})()'
        $page = [string](Invoke-Cdp $js) | ConvertFrom-Json
        $buttons = @($page.buttons)
        $words = @($buttons | ForEach-Object { $_.word })
        $drawn = 0
        $checked = @()
        foreach ($b in $buttons) {
            if ($b.n -eq 0) { continue }
            $drawn += $b.n
            if ($b.n -ne 1) { throw ('"' + $b.word + '" has ' + $b.n + ' pictures, not 1') }
            if ($b.cls -ne 'icon') { throw ('the picture of "' + $b.word + '" is not an icon (class "' + $b.cls + '")') }
            if (-not $b.first) { throw ('the picture of "' + $b.word + '" is not the first thing in its button') }
            if ($b.hidden -ne 'true' -or $b.focusable -ne 'false') { throw ('the picture of "' + $b.word + '" is not hidden from a screen reader and out of the focus order: aria-hidden=' + $b.hidden + ', focusable=' + $b.focusable) }
            if ($b.fill -ne $b.color) { throw ('the picture of "' + $b.word + '" is drawn in ' + $b.fill + ', not in the color of its word, ' + $b.color) }
            if ([Math]::Abs($b.w - 1.25 * $b.fs) -gt 0.6) { throw ('the picture of "' + $b.word + '" is ' + $b.w + ' px, not 1.25 em of ' + $b.fs + ' px') }
            $checked += $b.word
        }
        # The buttons the page always has, and the ones the table gives a picture.
        foreach ($want in @('Open', 'Save', 'Undo', 'Redo', 'Search', 'Settings')) {
            if (-not ($words -contains $want)) { throw ('no button says "' + $want + '"; the buttons say: ' + ($words -join ' | ')) }
            if (-not ($checked -contains $want)) { throw ('"' + $want + '" has no picture, and the table gives it one') }
        }
        # The ones it gives none (each is there or not, by the state of the page; where one is there it has no picture).
        foreach ($b in $buttons) {
            if ($b.word -in @('Open recent', 'Save As', 'Back', 'Forward', 'Quick Actions') -and $b.n -ne 0) { throw ('"' + $b.word + '" has a picture, and the table gives it none') }
        }
        if (-not ($words -contains 'Quick Actions')) { throw ('no button says "Quick Actions"; the buttons say: ' + ($words -join ' | ')) }
        if ($page.svgs -ne $drawn) { throw ('the page has ' + $page.svgs + ' svg, and ' + $drawn + ' of them are the pictures beside a word: one is somewhere else') }
        Add-Result ($label + ': beside the words') 'pass' ($drawn.ToString() + ' pictures (' + ($checked -join ', ') + '), each first in its button before the word, hidden from a screen reader, in the color of the word, 1.25 em; Quick Actions has none; no other svg is on the page')
    }
    catch { Add-Result $label 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
    finally { try { Stop-Omriss } catch { } }
}

# RFC-081 section 3.3, 3.3a (item 11, PR 2): Quick Actions as the help utility, as the page is drawn.
function Run-QuickActions {
    $label = 'quick actions'
    $dir = Join-Path $work 'quickactions'
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $md = Join-Path $dir 'quick.md'
    Write-Bytes $md ("# Quick`n`nSome text.`n`n## Inside`n`nMore text.`n")
    $english = $script:Utf8.GetBytes("language = `"en`"`n")
    try {
        Start-Omriss $Exe '' $Out -SettingsBytes $english
        if (-not (Wait-Js 'document.querySelector(".welcome")' 60)) { throw 'no welcome screen' }
        $hint = [string](Invoke-Cdp '(document.querySelector(".welcome-quick-actions")||{}).innerText||"none"')
        if ($hint -notmatch 'press Ctrl\+P to find any action') { throw ('the welcome page says "' + $hint + '"') }
        Add-Result ($label + ': welcome line') 'pass' ('the welcome page says: ' + $hint)
        Stop-Omriss

        Start-Omriss $Exe $md $Out -SettingsBytes $english
        Focus-Field $Section 90
        $door = [string](Invoke-Cdp '(document.querySelector("#toolbar-quick-actions-btn")||{}).innerText||"none"')
        if ($door -notmatch 'Quick Actions') { throw ('the toolbar button says "' + $door + '"') }
        $keys = [string](Invoke-Cdp '[].map.call(document.querySelectorAll("header.toolbar button[aria-keyshortcuts]"), function(b){ return b.innerText.trim().split(/\s+/).slice(-1)[0] + "=" + b.getAttribute("aria-keyshortcuts"); }).join(" ")')
        foreach ($want in 'Save=Control+S', 'Undo=Control+Z', 'Search=Control+F', 'Actions=Control+P') { if ($keys -notmatch [regex]::Escape($want)) { throw ('aria-keyshortcuts: no ' + $want + ' in: ' + $keys) } }
        Click-Js '(document.querySelector("#toolbar-quick-actions-btn"))' 20 'the Quick Actions button'
        if (-not (Wait-Js 'document.querySelector(".palette-overlay")' 15)) { throw 'the button did not open Quick Actions' }
        $facts = [string](Invoke-Cdp '(function(){ var items = document.querySelectorAll(".palette-item"); var noDesc = [].filter.call(items, function(i){ var d = i.querySelector(".palette-desc"); return !d || !d.innerText.trim(); }).length; var undo = [].find.call(items, function(i){ return /Take back the last change/.test(i.innerText); }); return JSON.stringify({ rows: items.length, noDesc: noDesc, undoOff: undo ? undo.getAttribute("aria-disabled") : "missing", undoWhy: undo ? ((undo.querySelector(".palette-why")||{}).innerText||"") : "", keysHere: !!document.querySelector(".palette-keys-here"), role: document.querySelectorAll(".palette-keys-here [role=option], .palette-keys-here button").length, footer: (document.querySelector(".palette-footer")||{}).innerText||"" }); })()') | ConvertFrom-Json
        if ($facts.rows -lt 17) { throw ('only ' + $facts.rows + ' actions are listed') }
        if ($facts.noDesc -ne 0) { throw ([string]$facts.noDesc + ' actions have no line saying what they do') }
        if ($facts.undoOff -ne 'true' -or $facts.undoWhy -notmatch 'nothing to undo') { throw ('Undo is not dimmed with its reason: ' + $facts.undoOff + ' / ' + $facts.undoWhy) }
        if (-not $facts.keysHere -or $facts.role -ne 0) { throw 'Keys here is missing, or it is made of controls' }
        if ($facts.footer -notmatch 'Enter run' -or $facts.footer -notmatch 'Ctrl\+P') { throw ('the footer says: ' + $facts.footer) }
        Add-Result ($label + ': the list') 'pass' ([string]$facts.rows + ' actions, each with its line; Undo dimmed with: ' + $facts.undoWhy + '; Keys here is information; footer: ' + $facts.footer)
        foreach ($win in @(1080, 720), @(720, 480)) {
            $r = New-Object Win+RECT
            [void][Win]::GetWindowRect($script:Hwnd, [ref]$r)
            [void][Win]::MoveWindow($script:Hwnd, $r.Left, $r.Top, $win[0], $win[1], $true)
            Start-Sleep -Seconds 2
            Test-Fits ('quick-actions-' + $win[0] + 'x' + $win[1])
        }
        Click-Js '([].find.call(document.querySelectorAll(".palette-item"), function(i){ return /every keyboard shortcut/.test(i.innerText); }))' 20 'the All keyboard shortcuts row'
        if (-not (Wait-Js 'document.querySelectorAll(".palette-keycap").length > 10 && /The Document Map/.test(document.querySelector(".palette-list").innerText)' 15)) { throw 'the keys were not listed' }
        Send-Chord @('Escape')
        if (-not (Wait-Js '!document.querySelector(".palette-overlay")' 15)) { throw 'Esc did not close Quick Actions' }
        Add-Result ($label + ': all keyboard shortcuts') 'pass' 'the row lists every key by area, and Esc closes Quick Actions'
    }
    catch { Add-Result $label 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
    finally { try { Stop-Omriss } catch { } }
}

function Look-At-Page {
    [void](Wait-Js 'document.querySelector("[aria-label=\"Document Map\"]")' 30)
    $text = ((Page-Text) -replace '\s+', ' ')
    Write-Log ('  page: ' + $text.Substring(0, [Math]::Min(200, $text.Length)))
    try { Click-Js '(document.querySelector(".child-card"))' 8 'the first card'; Start-Sleep -Seconds 1 } catch { Write-Log '  no card to open' }
}

function Run-Measure {
    $dir = Join-Path $work 'measure'
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $file = Join-Path $dir 'measure.md'
    Write-Bytes $file ("# Measure`n`nSome text to measure.`n")
    $regPath = 'HKCU:\SOFTWARE\Microsoft\Accessibility'
    $had = $null
    try { $had = (Get-ItemProperty -Path $regPath -Name TextScaleFactor -ErrorAction Stop).TextScaleFactor } catch { }
    # text size: set Windows' text scale, launch, read the computed font sizes
    foreach ($scale in 100, 150) {
        $label = ('text size at ' + $scale + ' %')
        try {
            if (-not (Test-Path $regPath)) { New-Item -Path $regPath -Force | Out-Null }
            New-ItemProperty -Path $regPath -Name TextScaleFactor -PropertyType DWord -Value $scale -Force | Out-Null
            Start-Sleep -Seconds 2
            Start-Omriss $Exe $file $Out
            Look-At-Page
            $m = Measure-Page $label
            Save-Shot $Out ('measure-text-' + $scale)
            Add-Result ('measurement: ' + $label) 'record' ('computed font-size: body ' + $m.body + ', section text ' + $m.textarea + ', heading ' + $m.heading + '; devicePixelRatio ' + $m.dpr)
        }
        catch { Add-Result ('measurement: ' + $label) 'record' ('could not be measured: ' + $_.Exception.Message) }
        finally { try { Stop-Omriss } catch { } }
    }
    if ($null -ne $had) { New-ItemProperty -Path $regPath -Name TextScaleFactor -PropertyType DWord -Value $had -Force | Out-Null } else { Remove-ItemProperty -Path $regPath -Name TextScaleFactor -ErrorAction SilentlyContinue }
    # contrast themes: the four of Windows 11, or what the runner has
    $themeDir = Join-Path $env:SystemRoot 'Resources\Ease of Access Themes'
    $present = @()
    try { $present = @(Get-ChildItem -Path $themeDir -Filter '*.theme' -ErrorAction Stop | ForEach-Object { $_.Name }) } catch { }
    Write-Log ('contrast themes on this runner (' + $themeDir + '): ' + ($present -join ', '))
    $wanted = @(@('Aquatic', 'aquatic.theme'), @('Desert', 'desert.theme'), @('Dusk', 'dusk.theme'), @('Night sky', 'nightsky.theme'), @('High Contrast 1', 'hc1.theme'), @('High Contrast 2', 'hc2.theme'), @('High Contrast Black', 'hcblack.theme'), @('High Contrast White', 'hcwhite.theme'))
    foreach ($t in $wanted) {
        $label = ('contrast theme ' + $t[0])
        if ($present -notcontains $t[1]) { Add-Result ('screenshot: ' + $label) 'record' ('the runner has no ' + $t[1] + ' (it has: ' + ($present -join ', ') + '); not taken'); continue }
        try {
            Start-Process -FilePath (Join-Path $themeDir $t[1])
            Start-Sleep -Seconds 12
            Get-Process -Name SystemSettings -ErrorAction SilentlyContinue | ForEach-Object { try { $_.Kill() } catch { } }
            Start-Omriss $Exe $file $Out
            Look-At-Page
            $m = Measure-Page $label
            Start-Sleep -Seconds 1
            Save-Shot $Out ('theme-' + ($t[0] -replace ' ', '-'))
            Add-Result ('screenshot: ' + $label) 'record' ('forced-colors: active is ' + $m.forced + '; prefers-contrast: more is ' + $m.contrast + '; screenshot theme-' + ($t[0] -replace ' ', '-') + '.png')
        }
        catch { Add-Result ('screenshot: ' + $label) 'record' ('could not be taken: ' + $_.Exception.Message) }
        finally { try { Stop-Omriss } catch { } }
    }
    try { $aero = Join-Path $env:SystemRoot 'Resources\Themes\aero.theme'; if (Test-Path $aero) { Start-Process -FilePath $aero; Start-Sleep -Seconds 8; Get-Process -Name SystemSettings -ErrorAction SilentlyContinue | ForEach-Object { try { $_.Kill() } catch { } } } } catch { }
    # forced colors on their own: the classic high-contrast switch, whatever the themes did
    try {
        Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class Hc
{
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    public struct HIGHCONTRAST { public uint cbSize; public uint dwFlags; public string lpszDefaultScheme; }
    [DllImport("user32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    static extern bool SystemParametersInfo(uint action, uint param, ref HIGHCONTRAST hc, uint flags);
    public static string Set(bool on)
    {
        HIGHCONTRAST hc = new HIGHCONTRAST();
        hc.cbSize = (uint)Marshal.SizeOf(typeof(HIGHCONTRAST));
        hc.dwFlags = on ? 1u : 0u;
        hc.lpszDefaultScheme = on ? "High Contrast Black" : null;
        bool ok = SystemParametersInfo(0x0043, hc.cbSize, ref hc, 3);
        return "ok=" + ok;
    }
}
'@
        Write-Log ('high contrast on: ' + [Hc]::Set($true))
        Start-Sleep -Seconds 3
        Start-Omriss $Exe $file $Out
        Look-At-Page
        $m = Measure-Page 'high contrast'
        Save-Shot $Out 'theme-high-contrast-black'
        Add-Result 'measurement: forced colors under a contrast theme' 'record' ('with the classic High Contrast Black switched on: forced-colors: active is ' + $m.forced + '; prefers-contrast: more is ' + $m.contrast)
    }
    catch { Add-Result 'measurement: forced colors under a contrast theme' 'record' ('could not be measured: ' + $_.Exception.Message) }
    finally { try { Stop-Omriss } catch { }; try { Write-Log ('high contrast off: ' + [Hc]::Set($false)) } catch { } }
}

# -- RFC-093 section 4.7: a save does not hold the window ---------------------

# How long the window's thread goes without answering, read from outside: the window is sent WM_NULL (answered only when
# the thread that owns it is in its message loop) and asked its name through UI Automation (the same thread answers), over and
# over for $Seconds. The gap is the longest time between two answers. Returns the longest gap in milliseconds for each.
function Measure-WindowGaps([int]$Seconds) {
    $root = [Windows.Automation.AutomationElement]::FromHandle($script:Hwnd)
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $lastPing = 0.0; $lastUia = 0.0; $worstPing = 0.0; $worstUia = 0.0
    while ($clock.Elapsed.TotalSeconds -lt $Seconds) {
        [void][Win]::Ping($script:Hwnd, 10000)
        $now = $clock.Elapsed.TotalMilliseconds
        if (($now - $lastPing) -gt $worstPing) { $worstPing = $now - $lastPing }
        $lastPing = $now
        try { [void]$root.Current.Name } catch { }
        $now = $clock.Elapsed.TotalMilliseconds
        if (($now - $lastUia) -gt $worstUia) { $worstUia = $now - $lastUia }
        $lastUia = $now
        Start-Sleep -Milliseconds 10
    }
    return @([int]$worstPing, [int]$worstUia)
}

# A drag over the Document Map with the real mouse: the button goes down on row $From, the pointer moves in steps to the
# `$Zone` ('before', 'into', 'after') of row $To, and then `$End` happens: 'release' (the button goes up), or 'escape' (Esc,
# then the button goes up). Rows are the page's `.dx-swdir-row` elements, in the order of the Map.
function Invoke-MapDrag([int]$From, [int]$To, [string]$Zone, [string]$End) {
    $host_ = [Win]::FindChild($script:Hwnd, 'Chrome_RenderWidgetHostHWND')
    if (-not $host_) { throw 'no WebView2 window to drag in' }
    $rc = $host_.Split(',') | ForEach-Object { [int]$_ }
    $need = [Math]::Max($From, $To)
    $list = @()
    $until = (Get-Date).AddSeconds(20)
    while ((Get-Date) -lt $until) {
        $rows = Invoke-Cdp '(function(){return JSON.stringify(Array.from(document.querySelectorAll(".dx-swdir-row")).map(function(e){var r=e.getBoundingClientRect();return {x:r.left,y:r.top,w:r.width,h:r.height};}));})()'
        # (Windows PowerShell 5.1 hands a JSON array on as one object, in a pipe and in @(): foreach takes it apart.)
        $parsed = ConvertFrom-Json -InputObject $rows
        $list = @()
        foreach ($e in $parsed) { $list += $e }
        if ($list.Count -ge $need) { break }
        Start-Sleep -Milliseconds 400
    }
    if ($list.Count -lt $need) {
        $what = Invoke-Cdp '(function(){var t=document.querySelector(".document-map-tree");return JSON.stringify({tree:!!t,cls:t?t.className:"",rows:document.querySelectorAll(".dx-swdir-row").length,labels:Array.from(document.querySelectorAll(".dx-swdir-label")).map(function(e){return e.textContent.trim();}),html:t?t.innerHTML.slice(0,600):""});})()'
        throw ('the Map has ' + $list.Count + ' rows, not ' + $need + ' (the page: ' + $what + ')')
    }
    $dpr = [double](Invoke-Cdp 'window.devicePixelRatio')
    $a = $list[$From - 1]; $b = $list[$To - 1]
    $x1 = [int]($rc[0] + ($a.x + 40) * $dpr); $y1 = [int]($rc[1] + ($a.y + $a.h / 2) * $dpr)
    $x2 = [int]($rc[0] + ($b.x + 40) * $dpr)
    switch ($Zone) {
        'before' { $y2 = [int]($rc[1] + ($b.y + 3) * $dpr) }
        'after' { $y2 = [int]($rc[1] + ($b.y + $b.h - 3) * $dpr) }
        default { $y2 = [int]($rc[1] + ($b.y + $b.h / 2) * $dpr) }
    }
    [Win]::MoveTo($x1, $y1); Start-Sleep -Milliseconds 300
    [Win]::Button($true); Start-Sleep -Milliseconds 300
    for ($i = 1; $i -le 8; $i++) {
        [Win]::MoveTo([int]($x1 + ($x2 - $x1) * $i / 8), [int]($y1 + ($y2 - $y1) * $i / 8))
        Start-Sleep -Milliseconds 60
    }
    Start-Sleep -Milliseconds 400
    if ($End -eq 'escape') { Send-Chord @('Escape'); Start-Sleep -Milliseconds 400 }
    [Win]::Button($false)
    Start-Sleep -Milliseconds 800
}

function Run-MapDrop {
    $dir = Join-Path $work 'mapdrop'
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $file = Join-Path $dir 'mapdrop.md'
    $three = "# One`n`nfirst`n`n# Two`n`nsecond`n`n# Three`n`nthird`n"
    $nested = "# A`n`nalpha`n`n## B`n`nbeta`n`n# C`n`ngamma`n"
    function Open-Fresh([string]$Text) {
        Write-Bytes $file $Text
        Start-Omriss $Exe $file $Out
        if (-not (Wait-Js 'document.querySelectorAll(".dx-swdir-row").length >= 2' 60)) { throw 'the Document Map has no rows' }
        Start-Sleep -Seconds 1
    }
    function Saved-Text { Send-Chord @('Ctrl', 'S'); Start-Sleep -Milliseconds 1500; return (Read-Text $file) }
    # 1. A drop moves the section: One goes after Three.
    $label = 'map drop: dragging One below Three moves it, in the file'
    try {
        Open-Fresh $three
        Invoke-MapDrag 1 3 'after' 'release'
        $said = Status-Line
        $got = Saved-Text
        Save-Shot $Out 'mapdrop-after'
        $want = "# Two`n`nsecond`n`n# Three`n`nthird`n# One`n`nfirst`n`n"
        if ($got -cne $want) { Add-Result $label 'FAIL' ('the saved file is ' + $got.Replace("`n", '|') + ' (wanted ' + $want.Replace("`n", '|') + '); the status line says: ' + $said) }
        elseif ($said -notmatch 'Moved') { Add-Result $label 'FAIL' ('the file is right but the status line says: ' + $said) }
        else { Add-Result $label 'pass' ('the file has One after Three; the status line says: ' + $said.Trim()) }
    }
    catch { Add-Result $label 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
    finally { try { Stop-Omriss } catch { } }
    # 2. A section dropped on its own child is refused, with the reason.
    $label = 'map drop: a section dropped inside its own child is refused, and says why'
    try {
        Open-Fresh $nested
        Invoke-MapDrag 1 2 'into' 'release'
        [void](Wait-Js '(function(){var r=document.querySelector("main .message-region");return !!r && r.innerText.indexOf("descendant")>=0;})()' 10)
        $said = ((Waiting-Words) + ' | ' + (Status-Line))
        $got = Saved-Text
        if ($got -cne $nested) { Add-Result $label 'FAIL' ('the file changed: ' + $got.Replace("`n", '|')) }
        elseif ($said -notmatch 'descendant') { Add-Result $label 'FAIL' ('nothing moved, but the page does not say why (the message region and the status line read: ' + $said + ')') }
        else { Add-Result $label 'pass' ('nothing moved; the page says (the message region, then the status line): ' + $said.Trim()) }
    }
    catch { Add-Result $label 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
    finally { try { Stop-Omriss } catch { } }
    # 3. Esc cancels a drag.
    $label = 'map drop: Esc cancels a drag'
    try {
        Open-Fresh $three
        Invoke-MapDrag 1 3 'after' 'escape'
        $said = Status-Line
        $got = Saved-Text
        if ($got -cne $three) { Add-Result $label 'FAIL' ('the file changed: ' + $got.Replace("`n", '|')) }
        elseif ($said -notmatch 'cancelled') { Add-Result $label 'FAIL' ('nothing moved, but the status line does not say so: ' + $said) }
        else { Add-Result $label 'pass' ('nothing moved; the status line says: ' + $said.Trim()) }
    }
    catch { Add-Result $label 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
    finally { try { Stop-Omriss } catch { } }
}

# How long the application takes to answer one click that only it can answer: `$Press` (a JS expression for the element) is
# pressed with the mouse (SendInput), and the page is read until `$Becomes` is true. The page is a process of its own and
# goes on drawing while the application's thread is held, and the window's message pump goes on answering (32 ms through a
# save that held the application); what a person waits for is the application's answer.
function Measure-RoundTrip([string]$Press, [string]$Becomes) {
    $host_ = [Win]::FindChild($script:Hwnd, 'Chrome_RenderWidgetHostHWND')
    if (-not $host_) { throw 'no WebView2 window to click into' }
    $rc = $host_.Split(',') | ForEach-Object { [int]$_ }
    # The clock starts before the page is asked where the element is: while the application is held the page is held too (its
    # events are answered by the application, one at a time), and a person who waits, waits for that as well.
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $r = Get-JsRect $Press
    if (-not $r -or $r.w -le 0) { throw ('nothing to press: ' + $Press) }
    $px = [int]($rc[0] + $r.cx * $r.dpr)
    $py = [int]($rc[1] + $r.cy * $r.dpr)
    [Win]::Click($px, $py)
    while ($clock.Elapsed.TotalSeconds -lt 20) {
        try { if ((Invoke-Cdp ('!!(' + $Becomes + ')')) -eq $true) { return [int]$clock.Elapsed.TotalMilliseconds } } catch { }
        Start-Sleep -Milliseconds 5
    }
    return 20000
}

# The build to check is one whose every save stops this long after its fsync (the workflow's slow-save-ms; patched in before
# the build). The application must answer through it: a click that opens a section's menu is answered in under 250 ms. Then a
# close during a save: the process ends after the save, the file is whole and no temporary file is left beside it.
# RFC-080 section 15.1 item 1: the toolbar's thresholds, as the style sheet writes them (one rule a line): 'en:3' or 'ja:3' to rem.
function Get-ToolbarThresholds {
    $css = [IO.File]::ReadAllText((Join-Path $PSScriptRoot '..\..\crates\app\assets\style.css'))
    $found = @{}
    $pattern = '(?m)^@container toolbar \(max-width: ([0-9.]+)rem\) \{ \.toolbar\[data-text-size\]:not\(\[data-text-size="100"\]\):lang\(([a-z]+)\) \[data-leaves="([0-9]+)"\]'
    foreach ($m in [regex]::Matches($css, $pattern)) {
        $found[$m.Groups[2].Value + ':' + $m.Groups[3].Value] = [double]::Parse($m.Groups[1].Value, [Globalization.CultureInfo]::InvariantCulture)
    }
    return $found
}

# One start of the application with `language` and `text_size`, a document with unsaved changes (the toolbar's marker is
# shown, and the thresholds count its room), and what the toolbar is in the real WebView2.
function Test-Toolbar([string]$Tag, [int]$Percent, $Thresholds, [string]$RowsJs, [string]$WidthsJs) {
    $label = ('toolbar: ' + $Tag + ' at ' + $Percent + ' %')
    $md = Join-Path (Join-Path $work 'toolbar') 'toolbar.md'
    Start-Omriss $Exe $md $Out -SettingsBytes ($script:Utf8.GetBytes("language = `"$Tag`"`ntext_size = $Percent`n"))
    if (-not (Wait-Js 'document.querySelector(".toolbar")' 60)) { throw 'no toolbar on the page' }
    # The first toolbar this check can read (RFC-080 section 15.3): it draws its own gate, so a window that opens at a size above 100 %
    # is already one row, and says the size itself. No wait, no typing: nothing has had time to run after the first render.
    $opening = (([string](Invoke-Cdp ('JSON.stringify({ rows: (' + $RowsJs + ').rows, gate: document.querySelector(".toolbar").getAttribute("data-text-size") })'))) | ConvertFrom-Json)
    $bad = @()
    if ([string]$opening.gate -ne [string]$Percent) { $bad += ('the first toolbar draws the gate "' + $opening.gate + '", not "' + $Percent + '"') }
    if ($Percent -gt 100 -and [int]$opening.rows -ne 1) { $bad += ('the first toolbar this check could read has ' + $opening.rows + ' rows, not 1') }
    # The text field is named in the language of the interface: "Edit section text" in Japanese is built from code points (ASCII file).
    $field = $Section
    if ($Tag -eq 'ja') { $field = (-join ([char[]](0x30BB, 0x30AF, 0x30B7, 0x30E7, 0x30F3, 0x30C6, 0x30AD, 0x30B9, 0x30C8, 0x3092, 0x7DE8, 0x96C6))) }
    Focus-Field $field 90
    Send-Text 'x' 40
    if (-not (Wait-Js 'document.querySelector(".dirty-indicator")' 15)) { throw 'no unsaved marker after typing' }
    Start-Sleep -Milliseconds 800
    $rows = (([string](Invoke-Cdp ('JSON.stringify(' + $RowsJs + ')'))) | ConvertFrom-Json)
    $widths = (([string](Invoke-Cdp ('JSON.stringify(' + $WidthsJs + ')'))) | ConvertFrom-Json)
    Save-Shot $Out ('toolbar-' + $Tag + '-' + $Percent)
    $root = [double]$widths.root
    $inner = [double]$rows.vw
    $numbers = @($rows.numbers | ForEach-Object { [int]$_ })
    $detail = ('window ' + $inner + ' px = ' + [math]::Round($inner / $root, 1) + ' rem; toolbar ' + $rows.barWidth + ' px; root ' + $root + ' px; ' + [int]$rows.rows + ' row(s); buttons left (places in the order of leaving): ' + ($numbers -join ','))
    # Above 100 % the toolbar is one row (RFC-080 section 15.2); at 100 % it is today's: every button, and a second row where it must.
    if ($Percent -gt 100 -and [int]$rows.rows -ne 1) { $bad += ($rows.rows.ToString() + ' rows, not 1') }
    # The toolbar is judged in its own terms (RFC-080 section 15.4): the reading is taken from its left edge, so where the page is scrolled to
    # is not in it; Quick Actions' button is inside its box, and the box is the window's width.
    $barWidth = [double]$rows.barWidth
    if ([double]$rows.qaWidth -eq 0 -or [double]$rows.qaLeft -lt 0 -or [double]$rows.qaRight -gt ($barWidth + 0.5)) { $bad += ('Quick Actions is at ' + $rows.qaLeft + '..' + $rows.qaRight + ' in a toolbar ' + $barWidth + ' wide') }
    if ([math]::Abs($barWidth - $inner) -gt 0.5) { $bad += ('the toolbar is ' + $barWidth + ' wide in a window ' + $inner + ' wide') }
    if ([double]$rows.across -gt 1) { $bad += ('the toolbar scrolls sideways by ' + $rows.across) }
    if ($numbers.Count -gt 0) {
        $first = $numbers[0]
        if ($Percent -eq 100) { $first = 1 }
        $tail = @($first..10)
        if (($numbers -join ',') -ne ($tail -join ',')) { $bad += ('the buttons left are ' + ($numbers -join ',') + ', not ' + $(if ($Percent -eq 100) { 'all ten, as today' } else { 'the end of the order' })) }
    }
    elseif ($Percent -eq 100) { $bad += 'no button is left at 100 %' }
    # The thresholds against what WebView2 and this machine's fonts need: the margin is for exactly this.
    $least = 1000.0
    $wide = @($widths.widths | ForEach-Object { [double]$_ })
    for ($n = 1; $n -le 10; $n++) {
        $key = $Tag + ':' + $n
        if (-not $Thresholds.ContainsKey($key)) { $bad += ('no threshold for ' + $key); continue }
        $margin = $Thresholds[$key] - $wide[$n - 1]
        if ($margin -lt $least) { $least = $margin }
        if ($margin -lt 0) { $bad += ('button ' + $n + ' goes at ' + $Thresholds[$key] + ' rem, but WebView2 needs ' + $wide[$n - 1] + ' rem to hold it') }
    }
    $detail = $detail + '; the least margin of a threshold over what WebView2 needs: ' + [math]::Round($least, 2) + ' rem; needs (rem) with 0..10 gone: ' + (($wide | ForEach-Object { [math]::Round($_, 2) }) -join ' ')
    # Quick Actions lists the toolbar first, in the toolbar's order, whichever buttons have left.
    Click-Js '(document.querySelector("#toolbar-quick-actions-btn"))' 20 'the Quick Actions button'
    if (-not (Wait-Js 'document.querySelector(".palette-overlay")' 15)) { throw 'the button did not open Quick Actions' }
    $palette = (([string](Invoke-Cdp 'JSON.stringify({ heading: (document.querySelector(".palette-group")||{}).innerText||"none", titles: Array.from(document.querySelectorAll(".palette-item .palette-title")).slice(0, 10).map(function(e){return e.textContent.trim();}), buttons: Array.from(document.querySelectorAll("header.toolbar button[data-leaves]")).map(function(b){return b.textContent.trim();}), places: Array.from(document.querySelectorAll("header.toolbar button[data-leaves]")).map(function(b){return b.getAttribute("data-leaves");}) })')) | ConvertFrom-Json)
    Save-Shot $Out ('toolbar-' + $Tag + '-' + $Percent + '-quickactions')
    $heading = 'Toolbar'
    if ($Tag -eq 'ja') { $heading = ([string][char]0x30C4 + [char]0x30FC + [char]0x30EB + [char]0x30D0 + [char]0x30FC) }
    if ($palette.heading -cne $heading) { $bad += ('the first group of Quick Actions is "' + $palette.heading + '", not "' + $heading + '"') }
    $titles = @($palette.titles)
    $buttons = @($palette.buttons)
    if ($buttons.Count -ne 10 -or $titles.Count -ne 10) { $bad += ('Quick Actions shows ' + $titles.Count + ' of the toolbar''s commands first, the toolbar has ' + $buttons.Count + ' buttons') }
    else { for ($i = 0; $i -lt 10; $i++) { if ($titles[$i] -cne $buttons[$i]) { $bad += ('Quick Actions row ' + ($i + 1) + ' is "' + $titles[$i] + '", the toolbar''s button is "' + $buttons[$i] + '"') } } }
    Send-Chord @('Escape')
    if ($bad.Count -eq 0) { Add-Result $label 'pass' ($detail + '; Quick Actions starts with the Toolbar group: ' + ($titles -join ', ')) }
    else { Add-Result $label 'FAIL' (($bad -join ' ; ') + ' [' + $detail + ']') }
    Stop-Omriss
}

# RFC-080 section 15.2: focus is never lost to a toolbar button that leaves. The real WebView2 and the real window: the window is made
# narrower (a text size above 100 % takes buttons away by the toolbar's width), and focus must be on Quick Actions' button, both
# when the focused button leaves and when a dialog it opened closes after its button has left.
function Test-ToolbarFocus {
    $md = Join-Path (Join-Path $work 'toolbar') 'toolbar.md'
    $quick = 'document.activeElement && document.activeElement.id === "toolbar-quick-actions-btn"'
    $now = '(document.activeElement ? (document.activeElement.id || document.activeElement.tagName) : "none")'
    $gone = { param($sel) ('document.querySelector("' + $sel + '").getClientRects().length === 0') }
    function Move-Window([int]$Width) {
        $r = New-Object Win+RECT
        [void][Win]::GetWindowRect($script:Hwnd, [ref]$r)
        [void][Win]::MoveWindow($script:Hwnd, $r.Left, $r.Top, $Width, 700, $true)
        Start-Sleep -Milliseconds 800
    }
    # 1. The focused button leaves: Search, at 125 %, in a window that is made narrower.
    $label = 'toolbar: the focused button leaves, focus goes to Quick Actions'
    Start-Omriss $Exe $md $Out -SettingsBytes ($script:Utf8.GetBytes("language = `"en`"`ntext_size = 125`n"))
    if (-not (Wait-Js 'document.querySelector(".toolbar")' 60)) { throw 'no toolbar on the page' }
    Move-Window 1000
    $search = '[data-leaves=\"6\"]'
    if (-not (Wait-Js ('!(' + (& $gone $search) + ')') 15)) { throw 'Search is not in the toolbar at 125 % in a window of 1000' }
    $put = [string](Invoke-Cdp ('(function(){ var b = document.querySelector("' + $search + '"); b.focus(); return document.activeElement === b; })()'))
    if ($put -ne 'True') { throw 'Search did not take the focus' }
    Move-Window 800
    $bad = @()
    if (-not (Wait-Js (& $gone $search) 15)) { $bad += 'Search did not leave in a window of 800 at 125 %' }
    elseif (-not (Wait-Js $quick 10)) { $bad += ('Search left and focus is on ' + [string](Invoke-Cdp $now) + ', not on Quick Actions') }
    Save-Shot $Out 'toolbar-focus-left'
    Stop-Omriss
    if ($bad.Count -eq 0) { Add-Result $label 'pass' 'Search at 125 %, window 1000 -> 800: focus on Quick Actions' } else { Add-Result $label 'FAIL' ($bad -join ' ; ') }
    # 2. A dialog opened from Settings closes after Settings has left (150 %, the window made narrow while the dialog is open).
    $label = 'toolbar: a return to a button that has left goes to Quick Actions'
    Start-Omriss $Exe $md $Out -SettingsBytes ($script:Utf8.GetBytes("language = `"en`"`ntext_size = 150`n"))
    if (-not (Wait-Js 'document.querySelector(".toolbar")' 60)) { throw 'no toolbar on the page' }
    Move-Window 1000
    $settings = '#toolbar-settings-btn'
    Click-Js '(document.querySelector("#toolbar-settings-btn"))' 20 'the settings button'
    if (-not (Wait-Js 'document.querySelector(".settings-modal")' 15)) { throw 'no settings dialog' }
    Move-Window 480
    $bad = @()
    if (-not (Wait-Js (& $gone $settings) 15)) { $bad += 'Settings did not leave in a window of 480 at 150 %' }
    Send-Chord @('Escape')
    if (-not (Wait-Js '!document.querySelector(".settings-modal")' 15)) { throw 'the settings dialog stayed' }
    if ($bad.Count -eq 0 -and -not (Wait-Js $quick 10)) { $bad += ('the dialog closed and focus is on ' + [string](Invoke-Cdp $now) + ', not on Quick Actions') }
    Save-Shot $Out 'toolbar-focus-return'
    Stop-Omriss
    if ($bad.Count -eq 0) { Add-Result $label 'pass' 'Settings at 150 %, window 1000 -> 480, dialog closed: focus on Quick Actions' } else { Add-Result $label 'FAIL' ($bad -join ' ; ') }
}

function Run-Toolbar {
    $dir = Join-Path $work 'toolbar'
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    Write-Bytes (Join-Path $dir 'toolbar.md') ("# " + $Section + "`n`nbody`n")
    $rowsJs = [IO.File]::ReadAllText((Join-Path $PSScriptRoot '..\..\crates\app\src\tests\layout_check\toolbar_rows.js'))
    $widthsJs = [IO.File]::ReadAllText((Join-Path $PSScriptRoot '..\..\crates\app\src\tests\layout_check\toolbar_widths.js'))
    $thresholds = Get-ToolbarThresholds
    try {
        if ($thresholds.Count -ne 20) { throw ('the style sheet has ' + $thresholds.Count + ' toolbar thresholds, not 20') }
        # The default window at the sizes that are offered, in both languages: Japanese at 100 % is already wider than the
        # window (RFC-080 section 15), English is at 125 %.
        foreach ($case in @(@('en', 100), @('ja', 100), @('en', 150), @('ja', 150))) {
            try { Test-Toolbar $case[0] $case[1] $thresholds $rowsJs $widthsJs }
            catch { Add-Result ('toolbar: ' + $case[0] + ' at ' + $case[1] + ' %') 'FAIL' ('the check itself stopped: ' + $_.Exception.Message); try { Stop-Omriss } catch { } }
        }
    }
    catch { Add-Result 'toolbar' 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
    try { Test-ToolbarFocus }
    catch { Add-Result 'toolbar: focus' 'FAIL' ('the check itself stopped: ' + $_.Exception.Message); try { Stop-Omriss } catch { } }
}

# RFC-080 section 15.5 (PR 1e), a gate since section 15.14 (PR 4): does the page of the real application slide sideways, or is it wider than its
# window, at a text size that is offered, with Wrap long lines on and off and a long line typed? It must not: each reading is judged.
# The window is the one it opens in, then made 864, 720 and 540 wide (the default window at an operating system factor of 1.25 and 1.5, and
# the smallest window of the layout check). Each reading is page_scroll.js: where the page is scrolled to, how wide it is, the toolbar's
# box, the field's own scroll, and what has the focus. The page is NOT scrolled to its start first: the point is where it is.
function Run-WidePage {
    $dir = Join-Path $work 'widepage'
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $file = Join-Path $dir 'wide.md'
    $words = 'lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore. '
    Write-Bytes $file ("# Wide`n`n" + ($words * 60) + "`n")
    $readJs = [IO.File]::ReadAllText((Join-Path $PSScriptRoot '..\..\crates\app\src\tests\layout_check\page_scroll.js'))
    $sizes = @(@(0, 0), @(864, 576), @(720, 480), @(540, 360))
    foreach ($tag in 'en', 'ja') {
        $field = $Section
        if ($tag -eq 'ja') { $field = (-join ([char[]](0x30BB, 0x30AF, 0x30B7, 0x30E7, 0x30F3, 0x30C6, 0x30AD, 0x30B9, 0x30C8, 0x3092, 0x7DE8, 0x96C6))) }
        foreach ($percent in 100, 125, 150, 175, 200) {
            foreach ($wrap in $true, $false) {
                $label = ('widepage: ' + $tag + ' at ' + $percent + ' %, Wrap long lines ' + $(if ($wrap) { 'on' } else { 'off' }))
                try {
                    $settings = "language = `"$tag`"`ntext_size = $percent`nline_wrap = " + $(if ($wrap) { 'true' } else { 'false' }) + "`n"
                    Start-Omriss $Exe $file $Out -SettingsBytes ($script:Utf8.GetBytes($settings))
                    if (-not (Wait-Js 'document.querySelector(".toolbar")' 60)) { throw 'no toolbar on the page' }
                    Focus-Field $field 90
                    $fault = Get-SizeFault $percent
                    if ($fault -ne '') { throw $fault }
                    # The long line: the caret goes to the end of the text (on the line after it), up, and to the end of the long line; letters are typed there.
                    Send-Chord @('Ctrl', 'End')
                    Send-Chord @('Up')
                    Send-Chord @('End')
                    Send-Text 'xxxxxxxxxxxxxxxxxxxx' 20
                    Start-Sleep -Milliseconds 800
                    foreach ($size in $sizes) {
                        if ($size[0] -gt 0) {
                            $r = New-Object Win+RECT
                            [void][Win]::GetWindowRect($script:Hwnd, [ref]$r)
                            [void][Win]::MoveWindow($script:Hwnd, $r.Left, $r.Top, $size[0], $size[1], $true)
                            Start-Sleep -Milliseconds 1000
                        }
                        $page = (([string](Invoke-Cdp ('JSON.stringify(' + $readJs + ')'))) | ConvertFrom-Json)
                        $found = (([string](Invoke-Cdp $Measure)) | ConvertFrom-Json)
                        $name = ('widepage-' + $tag + '-' + $percent + $(if ($wrap) { '-wrap' } else { '-nowrap' }) + '-' + $page.vw)
                        Save-Shot $Out $name
                        $sideways = ([double]$page.htmlScrollW -gt ([double]$page.vw + 1)) -or ([double]$page.scrollX -ne 0)
                        $field_ = 'no field'
                        if ($page.field) { $field_ = ('field scrollLeft ' + $page.field.scrollLeft + ' of ' + $page.field.scrollWidth + ' (box ' + $page.field.clientWidth + ')') }
                        $detail = ('window ' + $page.vw + 'x' + $page.vh + '; sideways ' + $(if ($sideways) { 'YES' } else { 'no' }) + '; scrollX ' + $page.scrollX + '; page ' + $page.htmlScrollW + ' (html client ' + $page.htmlClientW + ', body ' + $page.bodyScrollW + ', #main ' + $page.mainScrollW + '); overflow-x ' + ($page.overflowX -join '/') + '; body holds ' + (@($page.bodyHolds) -join ', ') + '; toolbar ' + ($page.bar -join '..') + '; Quick Actions ' + ($page.quick -join '..') + '; ' + $field_ + '; focus ' + $page.active + '; past the window: ' + (@($page.past) -join ', ') + '; findings: ' + @($found.findings).Count + ' ' + ((@($found.findings) | Select-Object -First 3) -join ' | '))
                        # The gate (RFC-080 section 15.14): the page is as wide as the window, and is not scrolled sideways.
                        Add-Result ($label + ', window ' + $page.vw) $(if ($sideways) { 'FAIL' } else { 'pass' }) $detail
                    }
                }
                catch { Add-Result $label 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
                finally { try { Stop-Omriss } catch { } }
            }
        }
    }
}

function Run-SaveGap {
    $dir = Join-Path $work 'savegap'
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $file = Join-Path $dir 'savegap.md'
    $label = 'a save does not hold the window'
    # A section's actions button opens its menu: the application's own answer, with nothing written to a disk (hiding the Map
    # remembers the choice in the settings file, which the slowed build holds too).
    $button = 'document.querySelector(".row-menu-btn")'
    $opened = 'document.querySelector(".row-menu")'
    $closed = '!document.querySelector(".row-menu")'
    try {
        Write-Bytes $file ("# Save`n`nbody`n")
        Start-Omriss $Exe $file $Out
        Focus-Field $Section 90
        Start-Sleep -Seconds 2
        Send-Chord @('Ctrl', 'End')
        Start-Sleep -Milliseconds 300
        Send-Text 'x' 40
        Start-Sleep -Seconds 1
        # No save: how long the answer takes on this machine.
        $control = Measure-RoundTrip $button $opened
        [void](Measure-RoundTrip $button $closed)
        Write-Log ('no save: the click is answered in {0} ms' -f $control)
        Start-Sleep -Milliseconds 500
        # The save starts when the key reaches the application, a little after it is sent, and the slowed build holds it for
        # a few seconds: the menu is opened and closed, again and again, for 4 s from the key, and the slowest answer counts.
        $sinceKey = [Diagnostics.Stopwatch]::StartNew()
        Send-Chord @('Ctrl', 'S')
        $during = 0
        $asked = 0
        while ($sinceKey.Elapsed.TotalSeconds -lt 4) {
            $a = Measure-RoundTrip $button $opened
            $b = Measure-RoundTrip $button $closed
            $asked += 2
            $during = [Math]::Max($during, [Math]::Max($a, $b))
            if ($a -ge 100 -or $b -ge 100 -or $asked -le 2) { Write-Log ('  at {0} ms from the key: answered in {1} and {2} ms' -f [int]$sinceKey.Elapsed.TotalMilliseconds, $a, $b) }
        }
        Write-Log ('during a save: the slowest of {0} clicks was answered in {1} ms' -f $asked, $during)
        $gaps = Measure-WindowGaps 1
        Write-Log ('during a save: the window pump and UI Automation, longest gap {0} ms and {1} ms (not gating)' -f $gaps[0], $gaps[1])
        $text = Wait-File $file { param($t) $t.Contains('x') } 30
        Save-Shot $Out 'savegap'
        if ($null -eq $text) { Add-Result $label 'FAIL' 'the file never held the typed text'; return }
        if ($during -ge 250) {
            Add-Result $label 'FAIL' ('the application answered a click {0} ms after it, during a save (with no save {1} ms); it must be under 250' -f $during, $control)
        }
        else {
            Add-Result $label 'pass' ('a click was answered in {0} ms during a save (with no save {1} ms); the file holds the text' -f $during, $control)
        }
    }
    catch { Add-Result $label 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
    finally { try { Stop-Omriss } catch { } }

    # A settings write (RFC-093 section 4.6): hiding the Document Map remembers the choice in the settings file, which the
    # slowed build holds as it holds a save. The Map is hidden and shown again and again for 4 s; the slowest answer
    # counts, and the file ends holding the choice that was made last.
    $label = 'a settings write does not hold the window'
    try {
        Write-Bytes $file ("# Save`n`nbody`n")
        $conf = Join-Path (Join-Path $env:APPDATA 'omriss') 'settings.toml'
        Start-Omriss $Exe $file $Out
        Start-Sleep -Seconds 3
        $hideBtn = 'document.querySelector(".document-map-hide")'
        $stripEl = 'document.querySelector(".map-strip")'
        $sinceFirst = [Diagnostics.Stopwatch]::StartNew()
        $slowest = 0
        $asked = 0
        while ($sinceFirst.Elapsed.TotalSeconds -lt 4) {
            $a = Measure-RoundTrip $hideBtn $stripEl
            $b = Measure-RoundTrip $stripEl $hideBtn
            $asked += 2
            $slowest = [Math]::Max($slowest, [Math]::Max($a, $b))
            if ($a -ge 100 -or $b -ge 100 -or $asked -le 2) { Write-Log ('  at {0} ms: hidden in {1} ms, shown in {2} ms' -f [int]$sinceFirst.Elapsed.TotalMilliseconds, $a, $b) }
        }
        Write-Log ('during settings writes: the slowest of {0} clicks was answered in {1} ms' -f $asked, $slowest)
        # An even number of clicks: the Map is shown, and the file must say so when the writes are over.
        $held = Wait-File $conf { param($x) $x.Contains('document_map_visible = true') } 40
        Save-Shot $Out 'settingswrite'
        if ($null -eq $held) { Add-Result $label 'FAIL' 'the settings file never said the Map is shown, which is what was chosen last' }
        elseif ($slowest -ge 250) { Add-Result $label 'FAIL' ('the application answered a click {0} ms after it, while the settings file was being written; it must be under 250' -f $slowest) }
        else { Add-Result $label 'pass' ('the slowest of {0} clicks was answered in {1} ms while the settings file was written, and the file holds the last choice' -f $asked, $slowest) }
    }
    catch { Add-Result $label 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
    finally { try { Stop-Omriss } catch { } }

    # A close during a save.
    $label = 'a close during a save leaves the file whole'
    try {
        Write-Bytes $file ("# Save`n`nbody`n")
        Start-Omriss $Exe $file $Out
        Focus-Field $Section 90
        Start-Sleep -Seconds 2
        Send-Chord @('Ctrl', 'End')
        Start-Sleep -Milliseconds 300
        Send-Text 'z' 40
        Start-Sleep -Seconds 1
        Send-Chord @('Ctrl', 'S')
        Start-Sleep -Milliseconds 700
        $closing = [Diagnostics.Stopwatch]::StartNew()
        $app = $script:App
        [void][Win]::PostMessage($script:Hwnd, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)
        $ended = $app.WaitForExit(40000)
        $waited = [int]$closing.Elapsed.TotalMilliseconds
        if (-not $ended) { Add-Result $label 'FAIL' 'omriss did not end within 40 s of the close'; return }
        $bytes = Read-Text $file
        $left = @(Get-ChildItem -Path $dir -Force | Where-Object { $_.Name -ne 'savegap.md' } | ForEach-Object { $_.Name })
        if (-not $bytes.Contains('z')) { Add-Result $label 'FAIL' ('the file does not hold the text typed before the save (it holds: ' + $bytes.Replace("`n", '|') + '); the close ended the process ' + $waited + ' ms after') }
        elseif ($left.Count -gt 0) { Add-Result $label 'FAIL' ('a file was left beside the saved one: ' + ($left -join ', ')) }
        else { Add-Result $label 'pass' ('the process ended ' + $waited + ' ms after the close; the file holds the text, whole, and nothing else is in its folder') }
    }
    catch { Add-Result $label 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
    finally { try { Stop-Omriss } catch { } }
}

# RFC-080 section 15.1 item 3 (PR 2): the Document Map as a panel in a narrow window, in the real WebView2 with the real mouse and keys.
# "200 % in the default window": at an operating system factor of 2 the default window (1062 px) is 531 CSS px wide, which is what a window of 531
# px is at 1, and the page lays out in CSS pixels, so the window is made 531 wide (and 360 high, the smallest cell of the layout check, halved).
# Wide (1062): the Map is a column, as it was. Narrow (531): the Map is closed and its strip is there; the strip opens it as a panel (the Writing
# Area's field does not move or shrink; the panel is as wide as the smaller of 16.25 rem and 85 % of the window, between the toolbar and the status
# bar; the keyboard is in it); Close closes it and the keyboard is on the strip; F9 opens it, F9 and Esc close it and the keyboard is in the Writing
# Area; Enter on a row opens that section and closes it; a click outside closes it; a drop inside it moves the section and it stays open; and
# nothing of it is written to the settings. Red on a build before the panel (no strip, the Map a column in a window this narrow).
function Run-MapPanel {
    $dir = Join-Path $work 'mappanel'
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $file = Join-Path $dir 'panel.md'
    Write-Bytes $file ("# One`n`nfirst`n`n# Two`n`nsecond`n`n# Three`n`nthird`n")
    $readJs = [IO.File]::ReadAllText((Join-Path $PSScriptRoot '..\..\crates\app\src\tests\layout_check\map_panel.js'))
    $settingsPath = Join-Path (Join-Path $env:APPDATA 'omriss') 'settings.toml'
    $panel = 'document.querySelector("aside.document-map-pane.as-panel")'
    function Move-Win([int]$W, [int]$H) {
        $r = New-Object Win+RECT
        [void][Win]::GetWindowRect($script:Hwnd, [ref]$r)
        [void][Win]::MoveWindow($script:Hwnd, $r.Left, $r.Top, $W, $H, $true)
        Start-Sleep -Milliseconds 1200
    }
    function Read-Page { return (([string](Invoke-Cdp ('JSON.stringify(' + $readJs + ')'))) | ConvertFrom-Json) }
    function Same([double]$A, [double]$B) { return ([Math]::Abs($A - $B) -le 1.0) }
    $label = 'map panel'
    $bad = @()
    try {
        Start-Omriss $Exe $file $Out -SettingsBytes ($script:Utf8.GetBytes("language = `"en`"`n"))
        if (-not (Wait-Js 'document.querySelector(".toolbar")' 60)) { throw 'no toolbar on the page' }
        # 1. Wide: the Map is a column, as it was.
        Move-Win 1062 700
        $wide = Read-Page
        if ($null -eq $wide.aside) { $bad += 'wide window: no Map' }
        if ([string]$wide.body -match 'narrow') { $bad += ('wide window (' + $wide.vw + ' wide): the body says narrow') }
        if ($null -ne $wide.strip) { $bad += 'wide window: a strip' }
        Add-Result ($label + ': a window of 1062 keeps the Map a column') $(if ($bad.Count -eq 0) { 'pass' } else { 'FAIL' }) ('window ' + $wide.vw + ' wide; body "' + $wide.body + '"')
        # 2. The default window at 200 %: the Map is closed, and its strip is there.
        $bad = @()
        Move-Win 531 360
        if (-not (Wait-Js 'document.querySelector(".body") && document.querySelector(".body").classList.contains("narrow")' 15)) { $bad += 'the body never says narrow in a window of 531' }
        $shut = Read-Page
        if ($null -ne $shut.aside) { $bad += 'the Map is open in a window of 531' }
        if ($null -eq $shut.strip) { $bad += 'no strip in a window of 531' }
        Add-Result ($label + ': in a window of 531 (200 % of the default) the Map is closed and its strip is there') $(if ($bad.Count -eq 0) { 'pass' } else { 'FAIL' }) ('window ' + $shut.vw + ' wide; body "' + $shut.body + '"')
        $before = [IO.File]::ReadAllText($settingsPath)
        # 3. The strip, pressed with the mouse, opens the panel.
        $bad = @()
        Click-Js '(document.querySelector(".map-strip"))' 20 'the strip'
        if (-not (Wait-Js $panel 15)) { throw 'the strip did not open the panel' }
        Start-Sleep -Milliseconds 600
        $open = Read-Page
        Save-Shot $Out 'map-panel-open'
        $wantWidth = [Math]::Min(16.25 * $open.rem, 0.85 * $open.bodyBox.width)
        if (-not (Same $open.aside.width $wantWidth)) { $bad += ('the panel is ' + $open.aside.width + ' wide, not ' + $wantWidth) }
        foreach ($edge in 'left', 'right', 'top', 'bottom', 'width') {
            if (-not (Same $shut.main.$edge $open.main.$edge)) { $bad += ('the Writing Area''s ' + $edge + ' is ' + $shut.main.$edge + ' closed and ' + $open.main.$edge + ' open') }
        }
        if (-not (Same $open.aside.left $open.bodyBox.left)) { $bad += ('the panel starts at ' + $open.aside.left + ', not at the body''s start ' + $open.bodyBox.left) }
        if ($open.aside.top -lt ($open.toolbarBottom - 1) -or $open.aside.bottom -gt ($open.statusTop + 1)) { $bad += ('the panel is at ' + $open.aside.top + '..' + $open.aside.bottom + ', not between the toolbar (' + $open.toolbarBottom + ') and the status bar (' + $open.statusTop + ')') }
        if ($open.across -gt 1) { $bad += ('the page scrolls sideways by ' + $open.across) }
        if (-not $open.active.inAside) { $bad += ('the keyboard is not in the panel (on ' + $open.active.tag + ')') }
        $roles = [string](Invoke-Cdp '(function(){var a=document.querySelector("aside.as-panel");return a.tagName.toLowerCase()+"|"+(a.getAttribute("aria-label")||"")+"|"+(a.getAttribute("role")||"")+"|"+(a.getAttribute("aria-modal")||"");})()')
        if ($roles -ne 'aside|Document Map||') { $bad += ('the panel is "' + $roles + '", not a labelled aside that is not a dialog') }
        Add-Result ($label + ': the strip opens the panel over the Writing Area, which does not move') $(if ($bad.Count -eq 0) { 'pass' } else { 'FAIL' }) ('panel ' + $open.aside.left + '..' + $open.aside.right + ' of a window ' + $open.vw + '; Writing Area ' + $open.main.left + ' + ' + $open.main.width + ' both ways; ' + $roles)
        # 4. Close, with the mouse: the panel is gone, the keyboard is on the strip.
        $bad = @()
        Click-Js '(document.querySelector("aside.as-panel .document-map-hide"))' 20 'Close'
        if (-not (Wait-Js ('!(' + $panel + ')') 15)) { throw 'Close did not close the panel' }
        Start-Sleep -Milliseconds 600
        $closed = Read-Page
        if (-not $closed.active.isStrip) { $bad += ('the keyboard is not on the strip (on ' + $closed.active.tag + ')') }
        Add-Result ($label + ': Close closes it and the keyboard is on the strip') $(if ($bad.Count -eq 0) { 'pass' } else { 'FAIL' }) ('the keyboard is on ' + $closed.active.tag)
        # 5. F9 opens it, F9 and Esc close it, and the keyboard is in the Writing Area.
        $bad = @()
        Focus-Field $Section 90
        Send-Chord @('F9')
        if (-not (Wait-Js $panel 15)) { $bad += 'F9 did not open the panel' }
        else {
            Start-Sleep -Milliseconds 600
            if (-not (Read-Page).active.inAside) { $bad += 'F9 opened it and the keyboard is not in it' }
            Send-Chord @('F9')
            if (-not (Wait-Js ('!(' + $panel + ')') 15)) { $bad += 'F9 did not close it' }
            else {
                Start-Sleep -Milliseconds 600
                if (-not (Read-Page).active.inMain) { $bad += 'F9 closed it and the keyboard is not in the Writing Area' }
            }
            Send-Chord @('F9')
            if (-not (Wait-Js $panel 15)) { $bad += 'F9 did not open it again' }
            else {
                Start-Sleep -Milliseconds 600
                Send-Chord @('Escape')
                if (-not (Wait-Js ('!(' + $panel + ')') 15)) { $bad += 'Esc did not close it' }
                else {
                    Start-Sleep -Milliseconds 600
                    if (-not (Read-Page).active.inMain) { $bad += 'Esc closed it and the keyboard is not in the Writing Area' }
                }
            }
        }
        Add-Result ($label + ': F9 opens it, F9 and Esc close it, the keyboard returns to the Writing Area') $(if ($bad.Count -eq 0) { 'pass' } else { 'FAIL' }) 'F9, F9, F9, Esc'
        # 6. Enter on a row opens that section and closes the panel.
        $bad = @()
        Send-Chord @('F9')
        if (-not (Wait-Js $panel 15)) { $bad += 'F9 did not open the panel' }
        else {
            Start-Sleep -Milliseconds 600
            Send-Chord @('Down')
            Start-Sleep -Milliseconds 300
            Send-Chord @('Enter')
            if (-not (Wait-Js ('!(' + $panel + ')') 15)) { $bad += 'Enter on a row did not close the panel' }
            else {
                Start-Sleep -Milliseconds 600
                $text = [string](Invoke-Cdp 'document.querySelector("main").innerText')
                if ($text -notmatch 'Two') { $bad += ('the section chosen is not the one shown: "' + ($text -replace '\s+', ' ') + '"') }
                if (-not (Read-Page).active.inMain) { $bad += 'the keyboard is not in the Writing Area after the section opened' }
            }
        }
        Add-Result ($label + ': Enter on a row opens that section and closes the panel') $(if ($bad.Count -eq 0) { 'pass' } else { 'FAIL' }) 'F9, Down, Enter'
        # 7. A click outside closes it.
        $bad = @()
        Send-Chord @('F9')
        if (-not (Wait-Js $panel 15)) { $bad += 'F9 did not open the panel' }
        else {
            Start-Sleep -Milliseconds 600
            Click-Js '(document.querySelector("main textarea"))' 20 'the field'
            if (-not (Wait-Js ('!(' + $panel + ')') 15)) { $bad += 'a click outside did not close the panel' }
        }
        Add-Result ($label + ': a click outside closes it') $(if ($bad.Count -eq 0) { 'pass' } else { 'FAIL' }) 'a click in the Writing Area'
        # 8. A drop inside it moves the section, and it stays open; a release outside the tree cancels the drag, and it stays open.
        $bad = @()
        # A taller window of the same width (it is as narrow): the panel is as tall as the body, and a short one scrolls its rows, as a person would
        # have it scroll; the drag is made with the three rows in view.
        Move-Win 531 700
        Send-Chord @('F9')
        if (-not (Wait-Js $panel 15)) { $bad += 'F9 did not open the panel' }
        else {
            Start-Sleep -Milliseconds 800
            $order0 = [string](Invoke-Cdp 'Array.from(document.querySelectorAll(".dx-swdir-label")).map(function(e){return e.textContent.trim();}).join("|")')
            Invoke-MapDrag 1 3 'after' 'release'
            Start-Sleep -Milliseconds 800
            $order1 = [string](Invoke-Cdp 'Array.from(document.querySelectorAll(".dx-swdir-label")).map(function(e){return e.textContent.trim();}).join("|")')
            if (-not (Wait-Js $panel 5)) { $bad += 'a drop closed the panel' }
            if ($order0 -eq $order1) { $bad += ('the drop moved nothing: ' + $order0) }
        }
        Add-Result ($label + ': a drop inside it moves the section and the panel stays open') $(if ($bad.Count -eq 0) { 'pass' } else { 'FAIL' }) ($order0 + ' -> ' + $order1)
        # 9. None of it is in the settings.
        $bad = @()
        $after = [IO.File]::ReadAllText($settingsPath)
        if ($after -match 'document_map_visible') { $bad += ('the settings hold a Map choice: ' + ($after -replace '\s+', ' ')) }
        # The window's size is kept in the settings too (RFC-083 section 15 item 7), and this check moves the window: that line is not the Map's.
        $noSize = { param($s) (@($s -split "`r?`n" | Where-Object { $_ -notmatch '^window_size' }) -join "`n") }
        if ((& $noSize $before) -ne (& $noSize $after)) { $bad += ('the settings changed while the panel was opened and closed: ' + ($before -replace '\s+', ' ') + ' -> ' + ($after -replace '\s+', ' ')) }
        Add-Result ($label + ': opening and closing it writes no Map choice to the settings') $(if ($bad.Count -eq 0) { 'pass' } else { 'FAIL' }) ($after -replace '\s+', ' ')
    }
    catch { Add-Result $label 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
    finally { try { Stop-Omriss } catch { } }
}

# -- messages that wait stand beside the work (RFC-080 section 15.1 item 4, PR 3) -------------

function Run-Messages {
    $dir = Join-Path $work 'messages'
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $file = Join-Path $dir 'messages.md'
    $moved = Join-Path $dir 'moved.md'
    $text = "# One`n`nfirst`n`n# Two`n`nsecond`n"
    Write-Bytes $file $text
    $region = 'document.querySelector("main .message-region")'
    $failed = 'document.querySelector("main .message-region .message-error")'
    function Swap-ForAFolder {
        # The file is replaced by a folder under the open document: the save asks about a file that changed, and Overwrite cannot replace a folder.
        if (Test-Path $file) { Remove-Item $file -Recurse -Force }
        New-Item -ItemType Directory -Path $file | Out-Null
        Write-Bytes (Join-Path $file 'x.txt') 'x'
    }
    function Fail-ASave {
        Focus-Field $Section 90
        Send-Text 'typed here ' 20
        Swap-ForAFolder
        Send-Chord @('Ctrl', 'S')
        if (-not (Wait-Js (Js-ByExactText 'button' 'Overwrite') 30)) { throw 'no question about the changed file after Ctrl+S' }
        Click-Js (Js-ByExactText 'button' 'Overwrite') 20 'Overwrite'
        if (-not (Wait-Js $failed 30)) { throw ('the failed save has no message in the Writing Area; the page says: ' + ((Page-Text) -replace '\s+', ' ')) }
        Start-Sleep -Milliseconds 600
    }
    function Read-Region {
        return (([string](Invoke-Cdp ('(function(){var r=' + $region + ';var m=document.querySelector("main");var f=document.querySelector("main textarea");var c=document.querySelector(".breadcrumb");var s=document.querySelector("footer.statusbar");var e=r&&r.querySelector(".message-error");' +
            'var b=function(el){if(!el)return null;var q=el.getBoundingClientRect();return {top:q.top,bottom:q.bottom,left:q.left,right:q.right};};' +
            'return JSON.stringify({region:b(r),main:b(m),field:b(f),crumb:b(c),regionLabels:r?Array.from(r.querySelectorAll("button")).map(function(x){return x.textContent.trim();}):[],' +
            'barButtons:s?s.querySelectorAll("button").length:-1,barError:s?!!s.querySelector(".status-error"):false,' +
            'rowLive:r?!!r.querySelector("[aria-live],[role=alert],[role=status]"):false,' +
            'alertWords:(document.querySelector(".announcer [role=alert]")||{textContent:""}).textContent.trim(),' +
            'order:Array.from(document.querySelectorAll("main > *")).map(function(x){return x.className;}).join("|")});})()'))) | ConvertFrom-Json)
    }
    $label = 'messages'
    $bad = @()
    try {
        Start-Omriss $Exe $file $Out -SettingsBytes ($script:Utf8.GetBytes("language = `"en`"`n"))
        if (-not (Wait-Js 'document.querySelector(".toolbar")' 60)) { throw 'no toolbar on the page' }
        # 1. A failed save: its message stands in the Writing Area, above the field and under the breadcrumb, and not in the status bar.
        Fail-ASave
        $r = Read-Region
        Save-Shot $Out 'messages-failed-save'
        if ($null -eq $r.region) { $bad += 'no region' }
        else {
            if ($r.region.top -lt ($r.crumb.bottom - 1)) { $bad += ('the region (' + $r.region.top + ') is above the breadcrumb''s end (' + $r.crumb.bottom + ')') }
            if ($r.region.bottom -gt ($r.field.top + 1)) { $bad += ('the region ends at ' + $r.region.bottom + ', below the field''s start ' + $r.field.top) }
            if ($r.region.left -lt ($r.main.left - 1) -or $r.region.right -gt ($r.main.right + 1)) { $bad += 'the region is not inside the Writing Area''s column' }
            # Save As is offered by the one message that says to try it (error.save_failed); a refusal that names its own cause (access denied) has Dismiss alone.
            $labels = ($r.regionLabels -join '|')
            if ($labels -ne ('Save As' + [char]0x2026 + '|Dismiss') -and $labels -ne 'Dismiss') { $bad += ('the buttons of the region are "' + $labels + '"') }
        }
        if ($r.barButtons -ne 0) { $bad += ('the status bar has ' + $r.barButtons + ' button(s)') }
        if ($r.barError) { $bad += 'the status bar holds the error' }
        # RFC-080 section 15.10: the row says nothing by itself (it comes and goes with the view); the announcer, which is in the page whatever
        # the view, holds the words as an alert.
        if ($r.rowLive) { $bad += 'a row of the region is a live region' }
        if ($r.alertWords -notmatch 'save here') { $bad += ('the announcer''s alert holds "' + $r.alertWords + '", not the message') }
        Add-Result ($label + ': a failed save''s message stands under the breadcrumb, above the field, with Save As and Dismiss, announced; the status bar has none') $(if ($bad.Count -eq 0) { 'pass' } else { 'FAIL' }) ('region ' + $r.region.top + '..' + $r.region.bottom + ', field from ' + $r.field.top + '; buttons "' + ($r.regionLabels -join '|') + '"; the words: ' + ([string](Invoke-Cdp 'document.querySelector("main .message-region .message-error").innerText') -replace '\s+', ' '))
        # 2. Dismiss (the real mouse) takes it away and does nothing else.
        $bad = @()
        Click-Js '(document.querySelector("main .message-region .status-action:last-of-type"))' 20 'Dismiss'
        if (-not (Wait-Js ('!(' + $failed + ')') 15)) { $bad += 'Dismiss did not take the message away' }
        if (-not (Test-Path -PathType Container $file)) { $bad += 'the folder is gone: something was written' }
        if ((Page-Text) -notmatch 'Unsaved') { $bad += 'the document is no longer unsaved' }
        Add-Result ($label + ': Dismiss takes the message away and does nothing else') $(if ($bad.Count -eq 0) { 'pass' } else { 'FAIL' }) 'Dismiss, with the pointer'
        # 3. With the Map a panel (a narrow window), a message that arrives is announced and reached by the keyboard.
        $bad = @()
        $r0 = New-Object Win+RECT
        [void][Win]::GetWindowRect($script:Hwnd, [ref]$r0)
        [void][Win]::MoveWindow($script:Hwnd, $r0.Left, $r0.Top, 531, 700, $true)
        Start-Sleep -Milliseconds 1500
        Send-Chord @('F9')
        if (-not (Wait-Js 'document.querySelector("aside.document-map-pane.as-panel")' 15)) { throw 'F9 did not open the panel' }
        Start-Sleep -Milliseconds 600
        Send-Chord @('Ctrl', 'S')
        if (-not (Wait-Js (Js-ByExactText 'button' 'Overwrite') 30)) { throw 'no question about the changed file (panel open)' }
        # With the keyboard, not the pointer: a click outside the panel closes it (RFC-080 section 15.1 item 3), and the message is to arrive while it is open.
        [void](Invoke-Cdp ((Js-ByExactText 'button' 'Overwrite') + '.focus()'))
        Start-Sleep -Milliseconds 300
        Send-Chord @('Enter')
        if (-not (Wait-Js $failed 30)) { throw 'the failed save has no message while the panel is open' }
        Start-Sleep -Milliseconds 600
        if (-not (Wait-Js 'document.querySelector("aside.document-map-pane.as-panel")' 3)) { $bad += 'the panel closed when the message arrived' }
        $words = [string](Invoke-Cdp '(document.querySelector(".announcer [role=alert]")||{textContent:""}).textContent.trim()')
        if ($words -notmatch 'save here') { $bad += ('with the panel open the announcer''s alert holds "' + $words + '", not the message') }
        # RFC-080 section 15.10: it is never covered. The panel starts where the region ends, and the topmost thing at the middle of each button of
        # the message, and of the panel's Close, is that button.
        $covered = [string](Invoke-Cdp ('(function(){var r=document.querySelector("main .message-region");var a=document.querySelector("aside.document-map-pane.as-panel");if(!r||!a)return "no region or no panel";var rb=r.getBoundingClientRect();var ab=a.getBoundingClientRect();var out=[];if(ab.top<rb.bottom-1)out.push("the panel starts at "+ab.top+", above the region''s end "+rb.bottom);' +
            'var hit=function(b,what){var q=b.getBoundingClientRect();var e=document.elementFromPoint(q.left+q.width/2,q.top+q.height/2);if(!(e&&b.contains(e)))out.push(what+" is covered");};' +
            'Array.from(r.querySelectorAll("button")).forEach(function(b){hit(b,"the button "+b.textContent.trim());});var c=a.querySelector(".document-map-hide");if(c)hit(c,"the panel''s Close");return out.join("; ");})()'))
        if ($covered) { $bad += $covered }
        Save-Shot $Out 'messages-with-panel'
        $reached = $false
        for ($i = 0; $i -lt 4 -and -not $reached; $i++) {
            Send-Chord @('F6'); Start-Sleep -Milliseconds 500
            $reached = ((Invoke-Cdp '!!(document.activeElement && document.activeElement.closest("main") && document.activeElement.tagName==="TEXTAREA")') -eq $true)
        }
        if (-not $reached) { $bad += 'F6 never reached the Writing Area''s field with the panel open' }
        else {
            Send-Chord @('Shift', 'Tab'); Start-Sleep -Milliseconds 500
            if ((Invoke-Cdp '!!(document.activeElement && document.activeElement.closest(".message-region"))') -ne $true) { $bad += 'Shift+Tab from the field does not reach the message' }
        }
        Add-Result ($label + ': with the Map a panel, the message is announced and reached by F6 and Shift+Tab, and the panel stays') $(if ($bad.Count -eq 0) { 'pass' } else { 'FAIL' }) ('F9, Ctrl+S, Overwrite by key, F6, Shift+Tab' + $(if ($bad.Count -gt 0) { ': ' + ($bad -join '; ') } else { '' }))
        # 4. Save As from the message, through the real dialog, when the message offers it: the document is saved where it is told, and the
        # message goes with it. Otherwise (a refusal that names its cause) Dismiss is the way out, and the message goes with it.
        $bad = @()
        # The panel is over the start edge of the Writing Area, where the message's buttons are: a person closes it (F9: Esc closes it only
        # while the keyboard is in the panel) before pressing them.
        Send-Chord @('F9')
        if (-not (Wait-Js '!document.querySelector("aside.document-map-pane.as-panel")' 15)) { $bad += 'F9 did not close the panel' }
        Start-Sleep -Milliseconds 600
        $offered = ((Invoke-Cdp '!!(Array.from(document.querySelectorAll("main .message-region .status-action")).filter(function(e){return e.textContent.trim().indexOf("Save As")===0;})[0])') -eq $true)
        if ($offered) {
            Click-Js '(document.querySelector("main .message-region .status-action"))' 20 'Save As'
            $dlg = Wait-Dialog 30
            Save-Shot $Out 'messages-saveas-shown'
            if (Test-Path $moved) { Remove-Item $moved -Force }
            Set-DialogFileName $dlg $moved
            Send-Chord @('Enter')
            if (-not (Wait-DialogGone 30)) { throw 'Save As from the message: the dialog did not close' }
            $got = Wait-File $moved { param($x) $x -cmatch 'typed here' } 30
            if ($null -eq $got) { $bad += 'the document was not saved where it was told' }
            if (-not (Wait-Js ('!(' + $failed + ')') 15)) { $bad += 'the message stayed after a successful save' }
            Add-Result ($label + ': Save As from the message saves the document and the message goes') $(if ($bad.Count -eq 0) { 'pass' } else { 'FAIL' }) 'the real Save As dialog'
        }
        else {
            Click-Js '(document.querySelector("main .message-region .status-action:last-of-type"))' 20 'Dismiss'
            if (-not (Wait-Js ('!(' + $failed + ')') 15)) { $bad += 'Dismiss did not take the message away' }
            Add-Result ($label + ': this refusal offers Dismiss alone (no Save As), and Dismiss takes it away') $(if ($bad.Count -eq 0) { 'pass' } else { 'FAIL' }) 'no Save As in the message'
        }
    }
    catch { Add-Result $label 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
    finally { try { Stop-Omriss } catch { } }
}

# -- what the engine sends to assistive technology (RFC-080 section 15.10) ---------------------------------------------------------

# UI Automation events, as a screen reader or Narrator is sent them: the live region changed (20024), the system alert (20023) and
# the notification (20035), from the whole window. The Win32 API is used, not the .NET wrapper: the wrapper does not know the events
# after Windows 7. The callbacks are on a thread of UIA's; they only write a line.
$script:UiaSource = @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;

public static class UiaLog {
    [StructLayout(LayoutKind.Sequential)]
    struct CacheRequest { public IntPtr View; public int Scope; public IntPtr Properties; public int PropertyCount; public IntPtr Patterns; public int PatternCount; public int Mode; }
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    delegate void Callback(IntPtr args, IntPtr data, IntPtr tree);
    [DllImport("UIAutomationCore.dll")] static extern int UiaNodeFromHandle(IntPtr hwnd, out IntPtr node);
    [DllImport("UIAutomationCore.dll")] static extern int UiaAddEvent(IntPtr node, int eventId, Callback cb, int scope, IntPtr properties, int count, ref CacheRequest request, out IntPtr handle);
    [DllImport("UIAutomationCore.dll")] static extern int UiaRemoveEvent(IntPtr handle);

    static readonly List<string> lines = new List<string>();
    static readonly List<IntPtr> handles = new List<IntPtr>();
    static readonly object gate = new object();
    static DateTime t0 = DateTime.UtcNow;
    static Callback keep;

    static string NameOf(int id) {
        if (id == 20023) return "SystemAlert";
        if (id == 20024) return "LiveRegionChanged";
        if (id == 20035) return "Notification";
        return "Event" + id;
    }

    static void OnEvent(IntPtr args, IntPtr data, IntPtr tree) {
        string extra = "";
        int id = 0;
        try {
            id = Marshal.ReadInt32(args, 4);
            if (id == 20035) {
                IntPtr bstr = Marshal.ReadIntPtr(args, 16);
                if (bstr != IntPtr.Zero) extra = Marshal.PtrToStringBSTR(bstr);
            }
        } catch (Exception ex) { extra = "(" + ex.GetType().Name + ")"; }
        lock (gate) { lines.Add(((int)(DateTime.UtcNow - t0).TotalMilliseconds).ToString() + "|" + NameOf(id) + "|" + extra); }
    }

    // Starts listening to the window. Returns what could not be started (an empty string when all could).
    public static string Start(IntPtr hwnd) {
        string failed = "";
        keep = new Callback(OnEvent);
        IntPtr node;
        int hr = UiaNodeFromHandle(hwnd, out node);
        if (hr != 0) return "UiaNodeFromHandle " + hr.ToString("X");
        CacheRequest request = new CacheRequest();
        request.View = Marshal.AllocHGlobal(4);
        Marshal.WriteInt32(request.View, 0);
        request.Scope = 1;
        request.Mode = 0;
        int[] ids = new int[] { 20023, 20024, 20035 };
        foreach (int id in ids) {
            IntPtr handle;
            hr = UiaAddEvent(node, id, keep, 7, IntPtr.Zero, 0, ref request, out handle);
            if (hr != 0) failed += NameOf(id) + " " + hr.ToString("X") + "; ";
            else handles.Add(handle);
        }
        return failed;
    }

    public static string[] Take() {
        lock (gate) { string[] all = lines.ToArray(); lines.Clear(); return all; }
    }

    public static void Stop() {
        foreach (IntPtr h in handles) { try { UiaRemoveEvent(h); } catch (Exception) { } }
        handles.Clear();
    }
}
'@

function Start-UiaLog {
    if (-not ('UiaLog' -as [type])) { Add-Type -TypeDefinition $script:UiaSource }
    # The accessible tree is made when a client asks for it: ask, as a screen reader does as it starts, before the events are asked for.
    Add-Type -AssemblyName UIAutomationClient
    $root = [System.Windows.Automation.AutomationElement]::FromHandle($script:Hwnd)
    # Until the tree stops growing: the engine makes it as it is asked, and a client that listens to a half-made tree is sent less than a screen
    # reader would be.
    $count = 0
    for ($i = 0; $i -lt 12; $i++) {
        $now = $root.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition).Count
        if ($now -gt 20 -and $now -eq $count) { break }
        $count = $now
        Start-Sleep -Milliseconds 700
    }
    Write-Log ('uia: the window has ' + $count + ' elements')
    $failed = [UiaLog]::Start($script:Hwnd)
    if ($failed) { Write-Log ('uia: could not listen to: ' + $failed) }
    [void][UiaLog]::Take()
    return $failed
}
function Stop-UiaLog { try { [UiaLog]::Stop() } catch { } }

# What came since the last call, as "LiveRegionChanged x2, SystemAlert x1" (and the lines, for the log).
function Read-UiaLog([string]$What) {
    Start-Sleep -Milliseconds 2500
    $lines = @([UiaLog]::Take())
    foreach ($l in $lines) { Write-Log ('uia ' + $What + ': ' + $l) }
    $counts = @{}
    foreach ($l in $lines) { $n = $l.Split('|')[1]; if ($counts.ContainsKey($n)) { $counts[$n]++ } else { $counts[$n] = 1 } }
    return $counts
}
function Say-Counts($Counts) {
    if ($Counts.Count -eq 0) { return 'nothing' }
    return (($Counts.Keys | Sort-Object | ForEach-Object { $_ + ' x' + $Counts[$_] }) -join ', ')
}
# How many events of the kinds that a screen reader speaks a live region or an alert by.
function Count-Spoken($Counts) {
    $n = 0
    foreach ($k in @('LiveRegionChanged', 'SystemAlert', 'Notification')) { if ($Counts.ContainsKey($k)) { $n += $Counts[$k] } }
    return $n
}

function Run-Announce {
    $dir = Join-Path $work 'announce'
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $text = "# One`n`nfirst`n`n# Two`n`nsecond`n"
    foreach ($kind in @('failed', 'structure', 'settings')) {
        $label = 'announce ' + $kind
        $bad = @()
        # A file of its own for each: the failed save leaves a folder where its file was.
        $file = Join-Path $dir ('announce-' + $kind + '.md')
        try {
            Write-Bytes $file $text
            $settings = ($script:Utf8.GetBytes("language = `"en`"`n"))
            if ($kind -eq 'settings') { $settings = $script:Utf8.GetBytes('this is not toml {{{') }
            Start-Omriss $Exe $file $Out -SettingsBytes $settings
            if (-not (Wait-Js 'document.querySelector(".toolbar")' 60)) { throw 'no toolbar on the page' }
            Start-Sleep -Milliseconds 1500
            $failed = Start-UiaLog
            if ($failed) { $bad += ('UIA events could not be asked for: ' + $failed) }
            $arrive = $null
            if ($kind -eq 'failed') {
                Focus-Field $Section 90
                Send-Text 'typed here ' 20
                if (Test-Path $file) { Remove-Item $file -Recurse -Force }
                New-Item -ItemType Directory -Path $file | Out-Null
                Write-Bytes (Join-Path $file 'x.txt') 'x'
                Send-Chord @('Ctrl', 'S')
                if (-not (Wait-Js (Js-ByExactText 'button' 'Overwrite') 30)) { throw 'no question about the changed file' }
                [void][UiaLog]::Take()
                Click-Js (Js-ByExactText 'button' 'Overwrite') 20 'Overwrite'
                if (-not (Wait-Js 'document.querySelector("main .message-region .message-error")' 30)) { throw 'no failed-save message' }
                $arrive = Read-UiaLog ($kind + ' arrival')
            }
            elseif ($kind -eq 'structure') {
                Focus-Field $Section 90
                Send-Chord @('Ctrl', 'Home')
                Send-Text '```' 20
                Send-Chord @('Enter')
                [void][UiaLog]::Take()
                Send-Chord @('F6')
                if (-not (Wait-Js 'document.querySelector(".structure-notice")' 30)) { throw 'no structure notice' }
                $arrive = Read-UiaLog ($kind + ' arrival')
            }
            else {
                # A settings notice is there from the start: it has arrived before a client can listen. Only the view changing is measured.
                if (-not (Wait-Js 'document.querySelector(".settings-notice")' 30)) { throw 'no settings notice' }
            }
            # The view changes while the message stands: Up to the overview, Back to the section.
            [void][UiaLog]::Take()
            Click-Js (Js-ByExactText 'button' 'Up') 20 'Up'
            Start-Sleep -Milliseconds 800
            Click-Js (Js-ByExactText 'button' 'Back') 20 'Back'
            $views = Read-UiaLog ($kind + ' views')
            $arrived = if ($null -ne $arrive) { (Count-Spoken $arrive) } else { -1 }
            $again = Count-Spoken $views
            $said = 'arrival: ' + $(if ($null -ne $arrive) { Say-Counts $arrive } else { 'before the client listened' }) + '; two view changes: ' + (Say-Counts $views)
            Save-Shot $Out ('announce-' + $kind)
            Write-Log ('announce ' + $kind + ' spoken: arrival ' + $arrived + ', views ' + $again)
            # RFC-080 section 15.10: announced once, when it arrives (a settings notice has arrived before a client can listen), and not again
            # when the view changes.
            if ($kind -ne 'settings' -and $arrived -ne 1) { $bad += ('on arrival the engine sent ' + $arrived + ' live-region or alert events, not 1') }
            if ($again -ne 0) { $bad += ('the view changing sent ' + $again + ' live-region or alert events, not 0') }
            Add-Result ($label + ': announced once when it arrives, and not again when the view changes') $(if ($bad.Count -eq 0) { 'pass' } else { 'FAIL' }) ($(if ($bad.Count -gt 0) { ($bad -join '; ') + '; ' } else { '' }) + $said)
        }
        catch { Add-Result $label 'FAIL' ('the check itself stopped: ' + $_.Exception.Message) }
        finally { Stop-UiaLog; try { Stop-Omriss } catch { } }
    }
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
            'pagelang' { Run-PageLang }
            'fit' { Run-Fit }
            'reduced' { Run-Reduced }
            'dialog' { Run-Dialog }
            'remote' { Run-Remote }
            'settings' { Run-Settings }
            'settingsdialog' { Run-SettingsDialog }
            'openrecent' { Run-OpenRecent }
            'textsize' { Run-TextSize }
            'colors' { Run-Colors }
            'writing' { Run-Writing }
            'clarity' { Run-Clarity }
            'hints' { Run-Hints }
            'icons' { Run-Icons }
            'quickactions' { Run-QuickActions }
            'layouts' { Run-Layouts }
            'keystudy' { Run-KeyStudy }
            'keydefaults' { Run-KeyDefaults }
            'measure' { Run-Measure }
            'mapdrop' { Run-MapDrop }
            'toolbar' { Run-Toolbar }
            'savegap' { Run-SaveGap }
            'widepage' { Run-WidePage }
            'mappanel' { Run-MapPanel }
            'messages' { Run-Messages }
            'announce' { Run-Announce }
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
