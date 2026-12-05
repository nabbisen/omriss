# The Windows checks' toolbox (RFC-090 section 11). Dot-sourced by checks.ps1 and install-japanese.ps1.
#
# Windows PowerShell 5.1 (`shell: powershell`), what a Windows runner ships: no module, no crate.
# Real key events: SendInput into the running application, as a keyboard sends them. What the
# checks conclude comes from the saved file's bytes; the status messages are read through UI
# Automation; a screenshot of each check is kept. The runner is disposable: nothing here protects
# a desktop, and every launch starts with the settings and the WebView's profile deleted.
#
# Nothing in this file may need a language newer than C# 5 or PowerShell 5.1.

Set-StrictMode -Version 2
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Drawing, System.Windows.Forms

Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

public static class Win
{
    [StructLayout(LayoutKind.Sequential)]
    public struct MOUSEINPUT { public int dx; public int dy; public uint mouseData; public uint dwFlags; public uint time; public IntPtr dwExtraInfo; }
    [StructLayout(LayoutKind.Sequential)]
    public struct KEYBDINPUT { public ushort wVk; public ushort wScan; public uint dwFlags; public uint time; public IntPtr dwExtraInfo; }
    [StructLayout(LayoutKind.Sequential)]
    public struct HARDWAREINPUT { public uint uMsg; public ushort wParamL; public ushort wParamH; }
    [StructLayout(LayoutKind.Explicit)]
    public struct INPUTUNION
    {
        [FieldOffset(0)] public MOUSEINPUT mi;
        [FieldOffset(0)] public KEYBDINPUT ki;
        [FieldOffset(0)] public HARDWAREINPUT hi;
    }
    [StructLayout(LayoutKind.Sequential)]
    public struct INPUT { public uint type; public INPUTUNION u; }
    [StructLayout(LayoutKind.Sequential)]
    public struct RECT { public int Left; public int Top; public int Right; public int Bottom; }

    [DllImport("user32.dll", SetLastError = true)] static extern uint SendInput(uint n, INPUT[] inputs, int size);
    [DllImport("user32.dll")] static extern uint MapVirtualKey(uint code, uint mapType);
    [DllImport("user32.dll")] public static extern short VkKeyScan(char ch);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int cmd);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h, int x, int y, int w, int hgt, bool repaint);
    [DllImport("user32.dll")] public static extern bool IsWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll")] public static extern IntPtr GetKeyboardLayout(uint thread);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr LoadKeyboardLayout(string klid, uint flags);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint msg, IntPtr w, IntPtr l);
    // The keyboard layout of the window's thread: the low word is the language, 0x0411 Japanese.
    public static string LayoutOf(IntPtr window)
    {
        uint pid;
        uint thread = GetWindowThreadProcessId(window, out pid);
        return GetKeyboardLayout(thread).ToInt64().ToString("X");
    }

    const uint KEYEVENTF_EXTENDEDKEY = 1;
    const uint KEYEVENTF_KEYUP = 2;

    static bool IsExtended(ushort vk)
    {
        switch (vk)
        {
            case 0x21: case 0x22: case 0x23: case 0x24: // Prior, Next, End, Home
            case 0x25: case 0x26: case 0x27: case 0x28: // the arrows
            case 0x2D: case 0x2E:                       // Insert, Delete
            case 0xA3: case 0xA5:                       // right Ctrl, right Alt
                return true;
        }
        return false;
    }

    // One key event: a virtual key going down or up, with its scan code, as a keyboard sends it.
    public static void Key(ushort vk, bool up)
    {
        INPUT[] a = new INPUT[1];
        a[0].type = 1; // INPUT_KEYBOARD
        a[0].u.ki.wVk = vk;
        a[0].u.ki.wScan = (ushort)MapVirtualKey(vk, 0);
        uint flags = 0;
        if (IsExtended(vk)) flags |= KEYEVENTF_EXTENDEDKEY;
        if (up) flags |= KEYEVENTF_KEYUP;
        a[0].u.ki.dwFlags = flags;
        uint sent = SendInput(1, a, Marshal.SizeOf(typeof(INPUT)));
        if (sent != 1) throw new Exception("SendInput sent " + sent + " of 1 events, error " + Marshal.GetLastWin32Error());
    }
}
'@

[void][Win]::SetProcessDPIAware()

$script:Results = New-Object System.Collections.ArrayList
$script:Log = $null

# -- reporting ----------------------------------------------------------------

function Write-Log([string]$Text) {
    $line = '{0}  {1}' -f (Get-Date -Format 'HH:mm:ss.fff'), $Text
    Write-Host $line
    if ($script:Log) { Add-Content -Path $script:Log -Value $line -Encoding UTF8 }
}

# Status: pass, FAIL, or not-run (with the reason). Detail says what was seen.
function Add-Result([string]$Item, [string]$Status, [string]$Detail) {
    [void]$script:Results.Add([pscustomobject]@{ Item = $Item; Status = $Status; Detail = $Detail })
    Write-Log ("RESULT {0}: {1} - {2}" -f $Item, $Status, $Detail)
}

function Save-Results([string]$Dir) {
    $md = New-Object System.Text.StringBuilder
    [void]$md.AppendLine('| Check | Result | What was seen |')
    [void]$md.AppendLine('|---|---|---|')
    foreach ($r in $script:Results) {
        $d = ($r.Detail -replace '\|', '/') -replace "[\r\n]+", ' '
        [void]$md.AppendLine(('| {0} | **{1}** | {2} |' -f $r.Item, $r.Status, $d))
    }
    $text = $md.ToString()
    $name = 'results-' + (Get-Date -Format 'HHmmss') + '.md'
    [IO.File]::WriteAllText((Join-Path $Dir $name), $text, (New-Object Text.UTF8Encoding($false)))
    if ($env:GITHUB_STEP_SUMMARY) { Add-Content -Path $env:GITHUB_STEP_SUMMARY -Value $text -Encoding UTF8 }
}

# -- files: bytes, never text-mode --------------------------------------------

$script:Utf8 = New-Object System.Text.UTF8Encoding($false)

function Write-Bytes([string]$Path, [string]$Text) { [IO.File]::WriteAllBytes($Path, $script:Utf8.GetBytes($Text)) }
function Read-Text([string]$Path) { return $script:Utf8.GetString([IO.File]::ReadAllBytes($Path)) }

# -- processes ----------------------------------------------------------------

# The ids of a process and all its descendants (the WebView's own processes are the app's).
function Get-Tree([int]$RootId) {
    $all = @(Get-CimInstance Win32_Process | Select-Object ProcessId, ParentProcessId)
    $ids = New-Object System.Collections.ArrayList
    [void]$ids.Add($RootId)
    $i = 0
    while ($i -lt $ids.Count) {
        foreach ($p in $all) { if ($p.ParentProcessId -eq $ids[$i] -and -not $ids.Contains([int]$p.ProcessId)) { [void]$ids.Add([int]$p.ProcessId) } }
        $i++
    }
    return @($ids)
}

# -- launching and closing the application ------------------------------------

$script:App = $null
$script:Hwnd = [IntPtr]::Zero

# What a fresh install has: no settings, no profile of the WebView. (dirs::config_dir is the
# Known Folder, so the environment cannot move it: it is deleted instead.)
function Reset-Profile {
    $settings = Join-Path $env:APPDATA 'omriss'
    if (Test-Path $settings) { Remove-Item -Recurse -Force $settings }
    $script:WebViewData = Join-Path $env:RUNNER_TEMP ('webview2-' + [guid]::NewGuid().ToString('N'))
    $env:WEBVIEW2_USER_DATA_FOLDER = $script:WebViewData
    # WebView2 builds its accessibility tree only when it believes an assistive technology is
    # running; the first run on windows-latest saw no names in the page at all. Ask for it here,
    # for the checks' process only. No application code knows of this.
    $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--force-renderer-accessibility'
}

function Start-Omriss([string]$Exe, [string]$File, [string]$Out) {
    if ($script:App) { throw 'an omriss is already running' }
    Reset-Profile
    if ($File) { $script:App = Start-Process -FilePath $Exe -ArgumentList ('"' + $File + '"') -PassThru }
    else { $script:App = Start-Process -FilePath $Exe -PassThru }
    $deadline = (Get-Date).AddSeconds(90)
    $script:Hwnd = [IntPtr]::Zero
    while ((Get-Date) -lt $deadline) {
        $script:App.Refresh()
        if ($script:App.HasExited) { throw ('omriss exited at start, code ' + $script:App.ExitCode) }
        if ($script:App.MainWindowHandle -ne [IntPtr]::Zero) { $script:Hwnd = $script:App.MainWindowHandle; break }
        Start-Sleep -Milliseconds 250
    }
    if ($script:Hwnd -eq [IntPtr]::Zero) { throw 'no omriss window within 90 s' }
    # The window at the top left, as large as the runner's display lets it be (up to 1280 x 800).
    $area = [Windows.Forms.Screen]::PrimaryScreen.WorkingArea
    [void][Win]::MoveWindow($script:Hwnd, 0, 0, [Math]::Min(1280, $area.Width), [Math]::Min(800, $area.Height), $true)
    Write-Log ('display {0} x {1}' -f $area.Width, $area.Height)
    Set-Foreground
    Write-Log ("launched {0} (pid {1}, window {2:X}), file {3}" -f (Split-Path $Exe -Leaf), $script:App.Id, $script:Hwnd.ToInt64(), $File)
}

function Set-Foreground {
    [void][Win]::ShowWindow($script:Hwnd, 9)
    # A tap of Alt lets this process take the foreground from the one that has it.
    [Win]::Key(0x12, $false); [Win]::Key(0x12, $true)
    [void][Win]::SetForegroundWindow($script:Hwnd)
    $deadline = (Get-Date).AddSeconds(10)
    while ([Win]::GetForegroundWindow().ToInt64() -ne $script:Hwnd.ToInt64()) {
        if ((Get-Date) -gt $deadline) { throw 'the omriss window did not take the keyboard focus' }
        Start-Sleep -Milliseconds 200
        [void][Win]::SetForegroundWindow($script:Hwnd)
    }
}

# Closes as a user does (the window's close button), and waits; kills only if it does not go.
function Stop-Omriss {
    if (-not $script:App) { return }
    $app = $script:App
    $ids = Get-Tree $app.Id
    if (-not $app.HasExited) {
        [void]$app.CloseMainWindow()
        if (-not $app.WaitForExit(20000)) { Write-Log 'omriss did not close within 20 s: killed'; $app.Kill(); [void]$app.WaitForExit(10000) }
    }
    foreach ($id in $ids) { if ($id -ne $app.Id) { Stop-Process -Id $id -Force -ErrorAction SilentlyContinue } }
    $script:App = $null
    $script:Hwnd = [IntPtr]::Zero
    Start-Sleep -Milliseconds 500
}

# -- keys ---------------------------------------------------------------------

$VK = @{ Ctrl = 0x11; Shift = 0x10; Alt = 0x12; Home = 0x24; End = 0x23; Enter = 0x0D; Space = 0x20; Escape = 0x1B
         S = 0x53; Z = 0x5A; Y = 0x59; F = 0x46; Back = 0x08 }

# Keys held together, in this order, and let go in the other: Send-Chord Ctrl,Home.
function Send-Chord([string[]]$Names) {
    $codes = @($Names | ForEach-Object { [uint16]$VK[$_] })
    foreach ($c in $codes) { [Win]::Key($c, $false); Start-Sleep -Milliseconds 20 }
    [array]::Reverse($codes)
    foreach ($c in $codes) { [Win]::Key($c, $true); Start-Sleep -Milliseconds 20 }
}

# Characters typed one key at a time, with this many milliseconds between keys.
function Send-Text([string]$Text, [int]$DelayMs) {
    foreach ($ch in $Text.ToCharArray()) {
        $r = [int][Win]::VkKeyScan($ch)
        if ($r -eq -1) { throw ("no key types '" + $ch + "'") }
        $vk = [uint16]($r -band 0xFF)
        $shift = ((($r -shr 8) -band 1) -ne 0)
        if ($shift) { [Win]::Key(0x10, $false) }
        [Win]::Key($vk, $false)
        [Win]::Key($vk, $true)
        if ($shift) { [Win]::Key(0x10, $true) }
        if ($DelayMs -gt 0) { [Threading.Thread]::Sleep($DelayMs) }
    }
}

# -- reading the application: UI Automation ----------------------------------

function Get-Root { return [Windows.Automation.AutomationElement]::FromHandle($script:Hwnd) }

# The first element below the window with this exact name; $null if none.
function Find-Named([string]$Name) {
    $cond = [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::NameProperty, $Name)
    return (Get-Root).FindFirst([Windows.Automation.TreeScope]::Descendants, $cond)
}

function Wait-Named([string]$Name, [int]$Seconds) {
    $deadline = (Get-Date).AddSeconds($Seconds)
    while ((Get-Date) -lt $deadline) {
        $e = Find-Named $Name
        if ($e) { return $e }
        Start-Sleep -Milliseconds 500
    }
    return $null
}

# Every name below the window, joined: what is on the screen, as an assistive technology reads it.
function Get-AllNames {
    $all = (Get-Root).FindAll([Windows.Automation.TreeScope]::Descendants, [Windows.Automation.Condition]::TrueCondition)
    $names = New-Object System.Collections.ArrayList
    foreach ($e in $all) { try { $n = $e.Current.Name; if ($n) { [void]$names.Add($n) } } catch { } }
    return ($names -join "`n")
}

function Focus-Field([string]$Name, [int]$Seconds) {
    $e = Wait-Named $Name $Seconds
    if (-not $e) { throw ("no '" + $Name + "' in the window within " + $Seconds + " s") }
    $e.SetFocus()
    Start-Sleep -Milliseconds 400
    if (-not $e.Current.HasKeyboardFocus) { throw ("'" + $Name + "' did not take the keyboard focus") }
}

# -- evidence -----------------------------------------------------------------

function Save-Shot([string]$Out, [string]$Name) {
    $r = New-Object Win+RECT
    [void][Win]::GetWindowRect($script:Hwnd, [ref]$r)
    $w = $r.Right - $r.Left; $h = $r.Bottom - $r.Top
    $bmp = New-Object Drawing.Bitmap $w, $h
    $g = [Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($r.Left, $r.Top, 0, 0, (New-Object Drawing.Size $w, $h))
    $g.Dispose()
    $path = Join-Path $Out ($Name + '.png')
    $bmp.Save($path, [Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
    Write-Log ('captured ' + $path)
}

# -- a slow machine -----------------------------------------------------------

# Task 031's slow machine: the application held to one core, with busy loops on that core.
# Returns the loops, to be stopped with Stop-Load. Re-applied by Hold-Core after the WebView's
# own processes have started.
function Start-Load([int]$Loops) {
    $procs = @()
    for ($i = 0; $i -lt $Loops; $i++) {
        $p = Start-Process -FilePath 'powershell.exe' -ArgumentList '-NoProfile', '-Command', 'while ($true) { }' -PassThru -WindowStyle Hidden
        $p.ProcessorAffinity = [IntPtr]1
        $procs += $p
    }
    return $procs
}

function Stop-Load($Procs) { foreach ($p in $Procs) { try { $p.Kill() } catch { } } }

function Hold-Core {
    $held = 0; $refused = 0
    foreach ($id in (Get-Tree $script:App.Id)) {
        try { (Get-Process -Id $id).ProcessorAffinity = [IntPtr]1; $held++ } catch { $refused++ }
    }
    Write-Log ("held to core 0: {0} processes, {1} could not be" -f $held, $refused)
}

# -- the file, after a save ---------------------------------------------------

# Waits until the file's text satisfies the test, up to this many seconds. Returns the text that
# did, or $null. (The file is read as bytes and decoded as UTF-8: no line ending is changed.)
function Wait-File([string]$Path, [scriptblock]$Test, [int]$Seconds) {
    $deadline = (Get-Date).AddSeconds($Seconds)
    while ((Get-Date) -lt $deadline) {
        try { $t = Read-Text $Path; if (& $Test $t) { return $t } } catch { }
        Start-Sleep -Milliseconds 500
    }
    return $null
}

# The first place two texts differ, for a message.
function Describe-Difference([string]$Want, [string]$Got) {
    $n = [Math]::Min($Want.Length, $Got.Length)
    $i = 0
    while ($i -lt $n -and $Want[$i] -ceq $Got[$i]) { $i++ }
    $from = [Math]::Max(0, $i - 20)
    $cut = {
        param($s)
        $e = [Math]::Min($s.Length, $i + 40)
        if ($from -ge $e) { return '' }
        return ($s.Substring($from, $e - $from) -replace "`n", '\n' -replace "`r", '\r')
    }
    return ('lengths {0} wanted, {1} found; first difference at {2}: wanted [{3}] found [{4}]' -f $Want.Length, $Got.Length, $i, (& $cut $Want), (& $cut $Got))
}

# -- the display language, as a process started now is told it ---------------

# The call omriss makes at start (GetUserPreferredUILanguages), asked in a fresh process: a call
# in this one may be answered from what was true when it started.
function Get-FreshLanguages {
    $code = @'
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class L
{
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)]
    static extern bool GetUserPreferredUILanguages(uint flags, out uint count, StringBuilder buffer, ref uint size);
    public static string Get()
    {
        uint count = 0, size = 0;
        GetUserPreferredUILanguages(8, out count, null, ref size);
        StringBuilder b = new StringBuilder((int)size);
        GetUserPreferredUILanguages(8, out count, b, ref size);
        return b.ToString().Replace((char)0, (char)32).Trim();
    }
}
"@
[L]::Get()
'@
    $enc = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($code))
    return ((& powershell.exe -NoProfile -EncodedCommand $enc) -join ' ')
}
