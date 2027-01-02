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

Add-Type -AssemblyName System.Drawing, System.Windows.Forms, UIAutomationClient, UIAutomationTypes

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
    [DllImport("user32.dll")] static extern short VkKeyScanEx(char ch, IntPtr hkl);
    [DllImport("user32.dll")] static extern uint MapVirtualKeyEx(uint code, uint mapType, IntPtr hkl);
    [StructLayout(LayoutKind.Sequential)]
    public struct STICKYKEYS { public uint cbSize; public uint dwFlags; }
    [DllImport("user32.dll", SetLastError = true)] static extern bool SystemParametersInfo(uint action, uint param, ref STICKYKEYS sk, uint winIni);
    [DllImport("user32.dll")] static extern short GetKeyState(int vk);
    [DllImport("user32.dll")] static extern short GetAsyncKeyState(int vk);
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
    [DllImport("user32.dll", SetLastError = true)] static extern IntPtr SendMessageTimeout(IntPtr h, uint msg, IntPtr w, IntPtr l, uint flags, uint timeoutMs, out IntPtr result);
    // WM_NULL, sent to the window: answered only when the thread that owns the window is back in its message loop.
    // True when it answered within timeoutMs. How long it took is the caller's to time (RFC-093 section 4.7).
    public static bool Ping(IntPtr h, uint timeoutMs)
    {
        IntPtr result;
        return SendMessageTimeout(h, 0, IntPtr.Zero, IntPtr.Zero, 0, timeoutMs, out result) != IntPtr.Zero;
    }
    public delegate bool EnumProc(IntPtr h, IntPtr l);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc p, IntPtr l);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr h, System.Text.StringBuilder s, int n);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, System.Text.StringBuilder s, int n);

    // The top-level windows of these processes: "handle|visible|class|title", one per window.
    // (Process.MainWindowHandle is not to be trusted: tao has a hidden window of its own.)
    public static string[] TopWindows(uint[] pids)
    {
        System.Collections.Generic.List<string> found = new System.Collections.Generic.List<string>();
        EnumWindows(delegate(IntPtr h, IntPtr l)
        {
            uint pid;
            GetWindowThreadProcessId(h, out pid);
            if (Array.IndexOf(pids, pid) < 0) return true;
            System.Text.StringBuilder t = new System.Text.StringBuilder(256);
            System.Text.StringBuilder c = new System.Text.StringBuilder(256);
            GetWindowText(h, t, 256);
            GetClassName(h, c, 256);
            found.Add(h.ToInt64().ToString() + "|" + IsWindowVisible(h) + "|" + c + "|" + t);
            return true;
        }, IntPtr.Zero);
        return found.ToArray();
    }

    [DllImport("user32.dll")] static extern int GetSystemMetrics(int index);
    [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr parent, EnumProc p, IntPtr l);

    // The rectangle "left,top,right,bottom" of the first child window of this class, or "".
    public static string FindChild(IntPtr parent, string cls)
    {
        string found = "";
        EnumChildWindows(parent, delegate(IntPtr h, IntPtr l)
        {
            System.Text.StringBuilder c = new System.Text.StringBuilder(256);
            GetClassName(h, c, 256);
            if (c.ToString() == cls && found == "")
            {
                RECT r;
                GetWindowRect(h, out r);
                found = r.Left + "," + r.Top + "," + r.Right + "," + r.Bottom;
            }
            return true;
        }, IntPtr.Zero);
        return found;
    }

    // The first child window of this class, or zero.
    public static IntPtr FindChildHandle(IntPtr parent, string cls)
    {
        IntPtr found = IntPtr.Zero;
        EnumChildWindows(parent, delegate(IntPtr h, IntPtr l)
        {
            System.Text.StringBuilder c = new System.Text.StringBuilder(256);
            GetClassName(h, c, 256);
            if (c.ToString() == cls && found == IntPtr.Zero) found = h;
            return true;
        }, IntPtr.Zero);
        return found;
    }

    // A key sent to a window as a window message (WM_KEYDOWN, WM_KEYUP), not through the input queue:
    // the input method sees only what goes through the queue. The modifier keys held down with
    // SendInput are what the page reads as Ctrl.
    public static void PostKey(IntPtr window, ushort vk)
    {
        uint scan = MapVirtualKey(vk, 0);
        IntPtr down = (IntPtr)(1 | (scan << 16));
        IntPtr up = (IntPtr)(1 | (scan << 16) | 0xC0000000);
        PostMessage(window, 0x100, (IntPtr)vk, down);
        PostMessage(window, 0x101, (IntPtr)vk, up);
    }

    // A click of the left button at a point of the screen, as a mouse sends it.
    public static void Click(int x, int y)
    {
        int w = GetSystemMetrics(0), h = GetSystemMetrics(1);
        INPUT[] a = new INPUT[3];
        for (int i = 0; i < 3; i++) a[i].type = 0; // INPUT_MOUSE
        a[0].u.mi.dx = (int)((x * 65535L) / (w - 1));
        a[0].u.mi.dy = (int)((y * 65535L) / (h - 1));
        a[0].u.mi.dwFlags = 0x8001;  // MOVE | ABSOLUTE
        a[1].u.mi.dwFlags = 0x0002;  // LEFTDOWN
        a[2].u.mi.dwFlags = 0x0004;  // LEFTUP
        uint sent = SendInput(3, a, Marshal.SizeOf(typeof(INPUT)));
        if (sent != 3) throw new Exception("SendInput sent " + sent + " of 3 mouse events, error " + Marshal.GetLastWin32Error());
    }

    // The left button of a mouse, for a drag: the pointer goes to a point of the screen (the button as it is), and the
    // button goes down or up where the pointer is.
    public static void MoveTo(int x, int y)
    {
        int w = GetSystemMetrics(0), h = GetSystemMetrics(1);
        INPUT[] a = new INPUT[1];
        a[0].type = 0; // INPUT_MOUSE
        a[0].u.mi.dx = (int)((x * 65535L) / (w - 1));
        a[0].u.mi.dy = (int)((y * 65535L) / (h - 1));
        a[0].u.mi.dwFlags = 0x8001;  // MOVE | ABSOLUTE
        uint sent = SendInput(1, a, Marshal.SizeOf(typeof(INPUT)));
        if (sent != 1) throw new Exception("SendInput sent " + sent + " of 1 mouse events, error " + Marshal.GetLastWin32Error());
    }

    public static void Button(bool down)
    {
        INPUT[] a = new INPUT[1];
        a[0].type = 0; // INPUT_MOUSE
        a[0].u.mi.dwFlags = down ? 0x0002u : 0x0004u;  // LEFTDOWN / LEFTUP
        uint sent = SendInput(1, a, Marshal.SizeOf(typeof(INPUT)));
        if (sent != 1) throw new Exception("SendInput sent " + sent + " of 1 mouse events, error " + Marshal.GetLastWin32Error());
    }

    // A turn of the mouse wheel at a point of the screen: negative delta scrolls down (120 is one notch).
    public static void Wheel(int x, int y, int delta)
    {
        int w = GetSystemMetrics(0), h = GetSystemMetrics(1);
        INPUT[] a = new INPUT[2];
        for (int i = 0; i < 2; i++) a[i].type = 0; // INPUT_MOUSE
        a[0].u.mi.dx = (int)((x * 65535L) / (w - 1));
        a[0].u.mi.dy = (int)((y * 65535L) / (h - 1));
        a[0].u.mi.dwFlags = 0x8001;  // MOVE | ABSOLUTE
        a[1].u.mi.mouseData = unchecked((uint)delta);
        a[1].u.mi.dwFlags = 0x0800;  // WHEEL
        uint sent = SendInput(2, a, Marshal.SizeOf(typeof(INPUT)));
        if (sent != 2) throw new Exception("SendInput sent " + sent + " of 2 mouse events, error " + Marshal.GetLastWin32Error());
    }

    // The keyboard layout of the window's thread: the low word is the language, 0x0411 Japanese.
    public static string LayoutOf(IntPtr window)
    {
        uint pid;
        uint thread = GetWindowThreadProcessId(window, out pid);
        return GetKeyboardLayout(thread).ToInt64().ToString("X");
    }

    // Asks the window's thread to switch to this keyboard layout (as the language bar does), and says the
    // layout it has afterwards: the low word is the language. The layout is loaded first, if it is not.
    public static string ChangeLayout(IntPtr window, string klid)
    {
        IntPtr hkl = LoadKeyboardLayout(klid, 0);
        if (hkl == IntPtr.Zero) return "not loaded";
        PostMessage(window, 0x50, IntPtr.Zero, hkl);     // WM_INPUTLANGCHANGEREQUEST
        for (int i = 0; i < 20; i++)
        {
            System.Threading.Thread.Sleep(100);
            if (LayoutOf(window).EndsWith(klid.Substring(4), StringComparison.OrdinalIgnoreCase)) break;
        }
        return LayoutOf(window);
    }

    // The key that prints this character with this layout, as "virtual key,scan code,shift state" (the
    // state is VkKeyScan's: 1 Shift, 2 Ctrl, 4 Alt, so 6 is AltGr), or "none" when no key prints it.
    public static string KeyFor(char ch, string klid)
    {
        IntPtr hkl = LoadKeyboardLayout(klid, 0);
        if (hkl == IntPtr.Zero) return "layout not loaded";
        short r = VkKeyScanEx(ch, hkl);
        if (r == -1) return "none";
        int vk = r & 0xFF;
        int state = (r >> 8) & 0xFF;
        uint scan = MapVirtualKeyEx((uint)vk, 0, hkl);
        return vk + "," + scan + "," + state;
    }

    // Sticky Keys on or off, as the Ease of Access setting does (SPI_SETSTICKYKEYS). The hot key (Shift five
    // times) is left off, so that no dialog asks about it. Says "ok" or the error.
    public static string SetSticky(bool on)
    {
        STICKYKEYS s = new STICKYKEYS();
        s.cbSize = 8;
        s.dwFlags = on ? 3u : 0u;   // SKF_STICKYKEYSON | SKF_AVAILABLE
        if (SystemParametersInfo(0x3B, 8, ref s, 0)) return "ok";
        return "error " + Marshal.GetLastWin32Error();
    }

    // Whether the system holds a key down: by the thread's state and by the keyboard's own (a latched modifier shows in either).
    public static string Held(ushort vk)
    {
        return "thread " + (((GetKeyState(vk) & 0x8000) != 0) ? "held" : "not held") + ", keyboard " + (((GetAsyncKeyState(vk) & 0x8000) != 0) ? "held" : "not held");
    }

    // What Sticky Keys is now: the flags (bit 1 is on), or an error.
    public static string GetSticky()
    {
        STICKYKEYS s = new STICKYKEYS();
        s.cbSize = 8;
        if (SystemParametersInfo(0x3A, 8, ref s, 0)) return "flags " + s.dwFlags;
        return "error " + Marshal.GetLastWin32Error();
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

    // One key event of a physical key: the scan code says which key (as it is on the hardware), the virtual
    // key is what the layout in use makes of it. A German keyboard's Z, which sits where a US keyboard has
    // Y, is scan 0x15 with virtual key 0x5A.
    public static void KeyOfScan(ushort vk, ushort scan, bool up)
    {
        INPUT[] a = new INPUT[1];
        a[0].type = 1; // INPUT_KEYBOARD
        a[0].u.ki.wVk = vk;
        a[0].u.ki.wScan = scan;
        a[0].u.ki.dwFlags = up ? KEYEVENTF_KEYUP : 0;
        uint sent = SendInput(1, a, Marshal.SizeOf(typeof(INPUT)));
        if (sent != 1) throw new Exception("SendInput sent " + sent + " of 1 events, error " + Marshal.GetLastWin32Error());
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

# Status: pass, FAIL, not-run (with the reason), or record (what happened, judged by no one). Detail says what was seen.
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

# The ids of a process and all its descendants that are omriss or the WebView's own (the only things
# this script ever closes or holds to a core). Win32_Process names a parent by id, and ids are reused:
# a system process whose real parent died long ago can look like a child of the omriss that was just
# given that id. So a child must be younger than its parent, and must be one of those two programs.
# (Round 2: runs lost the runner or every new process failed with 0xC0000142 after one of these.)
function Get-Tree([int]$RootId) {
    $all = @(Get-CimInstance Win32_Process | Select-Object ProcessId, ParentProcessId, Name, CreationDate)
    $born = @{}
    foreach ($p in $all) { $born[[int]$p.ProcessId] = $p.CreationDate }
    $ids = New-Object System.Collections.ArrayList
    [void]$ids.Add($RootId)
    $i = 0
    while ($i -lt $ids.Count) {
        foreach ($p in $all) {
            if ($p.ParentProcessId -ne $ids[$i] -or $ids.Contains([int]$p.ProcessId)) { continue }
            if ($p.Name -notmatch '^(omriss|msedgewebview2)\.exe$') { continue }
            if ($born.ContainsKey([int]$ids[$i]) -and $p.CreationDate -lt $born[[int]$ids[$i]]) { continue }
            [void]$ids.Add([int]$p.ProcessId)
        }
        $i++
    }
    return @($ids)
}

# -- launching and closing the application ------------------------------------

$script:App = $null
$script:Hwnd = [IntPtr]::Zero
$script:WindowClass = ''

# What a fresh install has: no settings, no profile of the WebView. (dirs::config_dir is the
# Known Folder, so the environment cannot move it: it is deleted instead.)
function Reset-Profile([byte[]]$SettingsBytes = $null, [bool]$KeepSettings = $false) {
    $settings = Join-Path $env:APPDATA 'omriss'
    if (-not $KeepSettings) {
        if (Test-Path $settings) { Remove-Item -Recurse -Force $settings }
        # A settings file to start with (RFC-083 10): put in place after the reset, before omriss starts.
        if ($null -ne $SettingsBytes) {
            New-Item -ItemType Directory -Force -Path $settings | Out-Null
            [IO.File]::WriteAllBytes((Join-Path $settings 'settings.toml'), $SettingsBytes)
        }
    }
    $script:WebViewData = Join-Path $env:RUNNER_TEMP ('webview2-' + [guid]::NewGuid().ToString('N'))
    $env:WEBVIEW2_USER_DATA_FOLDER = $script:WebViewData
}

function Start-Omriss([string]$Exe, [string]$File, [string]$Out, [switch]$NoCdp, [byte[]]$SettingsBytes = $null, [switch]$KeepSettings, [switch]$KeepWindow, [switch]$KeepShown) {
    if ($script:App) { throw 'an omriss is already running' }
    Reset-Profile $SettingsBytes ([bool]$KeepSettings)
    if ($File) { $script:App = Start-Process -FilePath $Exe -ArgumentList ('"' + $File + '"') -PassThru }
    else { $script:App = Start-Process -FilePath $Exe -PassThru }
    $deadline = (Get-Date).AddSeconds(90)
    $script:Hwnd = [IntPtr]::Zero
    while ((Get-Date) -lt $deadline) {
        $script:App.Refresh()
        if ($script:App.HasExited) {
            $code = $script:App.ExitCode
            $script:App = $null
            Write-Log ('omriss exited at start, code ' + $code + '; running now: ' + ((Get-Process | Where-Object { $_.ProcessName -match 'omriss|msedge' } | ForEach-Object { $_.ProcessName + ':' + $_.Id }) -join ' '))
            try { Get-WinEvent -FilterHashtable @{ LogName = 'Application'; StartTime = (Get-Date).AddMinutes(-5) } -MaxEvents 8 -ErrorAction Stop | ForEach-Object { Write-Log ('event ' + $_.ProviderName + ' ' + $_.Id + ': ' + (($_.Message -replace '\s+', ' ') -replace '^(.{300}).*$', '$1')) } } catch { Write-Log ('no events: ' + $_.Exception.Message) }
            throw ('omriss exited at start, code ' + $code)
        }
        $ids = [uint32[]](Get-Tree $script:App.Id)
        foreach ($w in [Win]::TopWindows($ids)) {
            $f = $w.Split('|')
            if ($f[1] -eq 'True' -and $f[3] -match 'Omriss$') { $script:Hwnd = [IntPtr][int64]$f[0]; $script:WindowClass = $f[2]; break }
        }
        if ($script:Hwnd -ne [IntPtr]::Zero) { break }
        Start-Sleep -Milliseconds 250
    }
    if ($script:Hwnd -eq [IntPtr]::Zero) {
        $all = [Win]::TopWindows([uint32[]](Get-Tree $script:App.Id)) -join ' ; '
        throw ('no omriss window within 90 s; windows of the process: ' + $all)
    }
    # The window at the top left, as large as the runner's display lets it be (up to 1280 x 800).
    # -KeepWindow leaves it as omriss made it (the check of the window's remembered size is about that size).
    $area = [Windows.Forms.Screen]::PrimaryScreen.WorkingArea
    if (-not $KeepWindow) { [void][Win]::MoveWindow($script:Hwnd, 0, 0, [Math]::Min(1280, $area.Width), [Math]::Min(800, $area.Height), $true) }
    Write-Log ('display {0} x {1}' -f $area.Width, $area.Height)
    # -KeepShown does not restore the window first (Set-Foreground does): a window that started maximized stays so.
    Set-Foreground -KeepShown:$KeepShown
    Write-Log ("launched {0} (pid {1}, window {2:X}), file {3}" -f (Split-Path $Exe -Leaf), $script:App.Id, $script:Hwnd.ToInt64(), $File)
    if (-not $NoCdp) {
        # The DevTools port answers only once the page has had a real click (round 2: idle for 90 s it
        # never answered; after one click and a few keys it answered at once). The click is in the
        # empty lower right of the page, where there is nothing to press.
        $deadline = (Get-Date).AddSeconds(60)
        $rect = ''
        while ((Get-Date) -lt $deadline) { $rect = [Win]::FindChild($script:Hwnd, 'Chrome_RenderWidgetHostHWND'); if ($rect) { break }; Start-Sleep -Milliseconds 500 }
        if (-not $rect) { throw 'the WebView2 window did not appear within 60 s' }
        Start-Sleep -Seconds 5
        $rc = $rect.Split(',') | ForEach-Object { [int]$_ }
        [Win]::Click([int]($rc[0] + 0.78 * ($rc[2] - $rc[0])), [int]($rc[1] + 0.88 * ($rc[3] - $rc[1])))
        Start-Sleep -Seconds 1
        Open-Cdp
    }
}

function Set-Foreground([switch]$KeepShown) {
    if (-not $KeepShown) { [void][Win]::ShowWindow($script:Hwnd, 9) }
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
    Close-Cdp
    $ids = Get-Tree $app.Id
    if (-not $app.HasExited) {
        [void][Win]::PostMessage($script:Hwnd, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)   # WM_CLOSE, as the close button sends
        if (-not $app.WaitForExit(20000)) { Write-Log 'omriss did not close within 20 s: killed'; $app.Kill(); [void]$app.WaitForExit(10000) }
    }
    foreach ($id in $ids) { if ($id -ne $app.Id) { Stop-Process -Id $id -Force -ErrorAction SilentlyContinue } }
    $script:App = $null
    $script:Hwnd = [IntPtr]::Zero
    Start-Sleep -Milliseconds 500
}

# -- keys ---------------------------------------------------------------------

$VK = @{ Ctrl = 0x11; Shift = 0x10; Alt = 0x12; Home = 0x24; End = 0x23; Enter = 0x0D; Space = 0x20; Escape = 0x1B
         S = 0x53; Z = 0x5A; Y = 0x59; F = 0x46; Back = 0x08; Backtick = 0xC0; Tab = 0x09; Up = 0x26; Down = 0x28; F6 = 0x75; F9 = 0x78 }
foreach ($c in 65..90) { $VK[[string][char]$c] = $c }     # A..Z (the chords above are the same keys)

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

# -- reading the application: the DevTools protocol, for reading only -----------
#
# UI Automation sees the WebView2 window down to "Chrome Legacy Window" and nothing of the page
# (round 2's diagnosis), so the page is read through WebView2's DevTools port instead: a
# rectangle, the focus, the length of the text, the status line. Nothing is written to the page
# through it, and no key goes through it: every key and click is SendInput. The port is opened by
# the policy WebView2 reads for AdditionalBrowserArguments (the environment variable was not
# honoured), set on this disposable runner by Set-WebViewPolicy.

$script:CdpPort = 0
$script:Ws = $null
$script:CdpId = 0

function Set-WebViewPolicy([bool]$On) {
    # Port 0: the browser picks a free one and writes it to DevToolsActivePort in its profile. A fixed
    # port (9222, 9333) was listened on and never answered, and wrote no such file (round 2).
    $value = '--remote-debugging-port=0 --remote-allow-origins=*'
    foreach ($hive in 'HKCU:', 'HKLM:') {
        $k = $hive + '\SOFTWARE\Policies\Microsoft\Edge\WebView2\AdditionalBrowserArguments'
        if ($On) {
            New-Item -Path $k -Force | Out-Null
            New-ItemProperty -Path $k -Name 'omriss.exe' -Value $value -PropertyType String -Force | Out-Null
        }
        elseif (Test-Path $k) { Remove-Item -Path $k -Recurse -Force }
    }
}

function Open-Cdp([string]$PortFile = '') {
    $deadline = (Get-Date).AddSeconds(90)
    $last = ''
    while ((Get-Date) -lt $deadline) {
        try {
            $portFile = if ($PortFile) { $PortFile } else { Join-Path $script:WebViewData 'EBWebView\DevToolsActivePort' }
            if (-not (Test-Path $portFile)) { $last = 'no DevToolsActivePort yet'; Start-Sleep -Milliseconds 500; continue }
            $script:CdpPort = [int](Get-Content $portFile)[0]
            $targets = @(Invoke-RestMethod -UseBasicParsing -Uri ('http://127.0.0.1:{0}/json' -f $script:CdpPort) -TimeoutSec 5)
            $page = $targets | Where-Object { $_.type -eq 'page' } | Select-Object -First 1
            if ($page) {
                $ws = New-Object Net.WebSockets.ClientWebSocket
                if (-not $ws.ConnectAsync([Uri]$page.webSocketDebuggerUrl, [Threading.CancellationToken]::None).Wait(10000)) { throw 'connect timed out' }
                $script:Ws = $ws
                $ready = Invoke-Cdp 'document.readyState'
                if ($ready -eq 'complete') { Write-Log ('devtools: page ' + $page.url); return }
                Close-Cdp
            }
        }
        catch { $last = $_.Exception.Message }
        Start-Sleep -Milliseconds 500
    }
    throw ('the page could not be reached through the DevTools port: ' + $last)
}

function Close-Cdp {
    if ($script:Ws) { try { $script:Ws.Dispose() } catch { } }
    $script:Ws = $null
}

# Sends one DevTools command and returns its `result` object. Every network event that arrives while it
# waits is kept (see Enable-CdpNetwork): the page is read, never written, and these are what it asked for.
function Send-Cdp([string]$Method, $Params) {
    if (-not $script:Ws) { throw 'no DevTools connection' }
    $script:CdpId++
    $id = $script:CdpId
    $msg = @{ id = $id; method = $Method; params = $Params } | ConvertTo-Json -Compress -Depth 6
    $bytes = [Text.Encoding]::UTF8.GetBytes($msg)
    if (-not $script:Ws.SendAsync([ArraySegment[byte]]::new($bytes), [Net.WebSockets.WebSocketMessageType]::Text, $true, [Threading.CancellationToken]::None).Wait(20000)) { throw 'DevTools send timed out' }
    $buffer = New-Object byte[] 65536
    while ($true) {
        $ms = New-Object IO.MemoryStream
        do {
            $t = $script:Ws.ReceiveAsync([ArraySegment[byte]]::new($buffer), [Threading.CancellationToken]::None)
            if (-not $t.Wait(60000)) { throw 'DevTools did not answer within 60 s' }
            $r = $t.Result
            if ($r.MessageType -eq [Net.WebSockets.WebSocketMessageType]::Close) { throw 'DevTools closed the connection' }
            $ms.Write($buffer, 0, $r.Count)
        } until ($r.EndOfMessage)
        $o = [Text.Encoding]::UTF8.GetString($ms.ToArray()) | ConvertFrom-Json
        if ($o.PSObject.Properties['method'] -and $o.method -eq 'Network.requestWillBeSent') {
            [void]$script:NetRequests.Add([string]$o.params.request.url)
        }
        if ($o.PSObject.Properties['id'] -and $o.id -eq $id) {
            if ($o.PSObject.Properties['error']) { throw ('DevTools: ' + $o.error.message) }
            return $o.result
        }
    }
}

# Evaluates an expression in the page and returns its value (for reading: nothing here changes the page).
function Invoke-Cdp([string]$Expression) {
    $result = Send-Cdp 'Runtime.evaluate' @{ expression = $Expression; returnByValue = $true }
    if ($result.PSObject.Properties['exceptionDetails']) { throw ('the page: ' + $result.exceptionDetails.text) }
    if ($result.result.PSObject.Properties['value']) { return $result.result.value }
    return $null
}

# From here on, every request the page makes is recorded (RFC-064 9e.7: "no request leaves the WebView").
# `Network.requestWillBeSent` fires when the page decides to ask, before any connection is tried, so a
# request to a port nobody listens on is seen too. Events arrive while a command waits for its answer:
# Get-NetRequests sends a no-op first, so what has happened by now has been read.
$script:NetRequests = New-Object System.Collections.ArrayList
function Enable-CdpNetwork {
    $script:NetRequests = New-Object System.Collections.ArrayList
    [void](Send-Cdp 'Network.enable' @{})
}
function Get-NetRequests([string]$Match) {
    [void](Invoke-Cdp '1')
    return @($script:NetRequests | Where-Object { $_ -match $Match })
}

# What the page says on the screen (the status line included).
function Get-AllNames { return [string](Invoke-Cdp 'document.body.innerText') }

# A JS expression for the field (textarea or input) whose accessible name is $Label, or null. A field of the user's text is named by
# aria-labelledby, pointing at an element of the interface's words (RFC-079 section 9 item 1), and has no aria-label; one that has
# an aria-label is read too. $Tags is a CSS list: 'textarea' or 'textarea,input'.
function Field-Js([string]$Label, [string]$Tags = 'textarea,input') {
    return ('(function(){var n="' + $Label + '";var l=document.querySelectorAll("' + $Tags + '");for(var i=0;i<l.length;i++){var e=l[i];var a=e.getAttribute("aria-label");if(!a){var id=e.getAttribute("aria-labelledby");var t=id?document.getElementById(id):null;a=t?t.textContent:"";}if(a===n)return e;}return null;})()')
}

function Get-FieldState([string]$Label) {
    $j = Invoke-Cdp ('(function(){var e=' + (Field-Js $Label) + ';if(!e)return JSON.stringify({found:false});var r=e.getBoundingClientRect();return JSON.stringify({found:true,x:r.left,y:r.top,w:r.width,h:r.height,ih:window.innerHeight,dpr:window.devicePixelRatio,focus:document.activeElement===e,len:e.value.length,start:e.selectionStart});})()')
    return ($j | ConvertFrom-Json)
}

# The field with this label, clicked with the mouse (SendInput) at its middle, and checked to have the focus.
function Focus-Field([string]$Label, [int]$Seconds) {
    $deadline = (Get-Date).AddSeconds($Seconds)
    $st = $null
    while ((Get-Date) -lt $deadline) {
        try { $st = Get-FieldState $Label; if ($st.found -and $st.w -gt 0) { break } } catch { }
        Start-Sleep -Milliseconds 500
    }
    if (-not $st -or -not $st.found) { throw ("no field '" + $Label + "' in the page within " + $Seconds + " s") }
    $host_ = [Win]::FindChild($script:Hwnd, 'Chrome_RenderWidgetHostHWND')
    if (-not $host_) { throw 'no WebView2 window to click into' }
    $rc = $host_.Split(',') | ForEach-Object { [int]$_ }
    $visibleH = [Math]::Min($st.h, $st.ih - $st.y)
    $px = [int]($rc[0] + ($st.x + $st.w / 2) * $st.dpr)
    $py = [int]($rc[1] + ($st.y + $visibleH / 2) * $st.dpr)
    Write-Log ('click the field at {0},{1} (field {2},{3} {4}x{5}, dpr {6}, page at {7},{8})' -f $px, $py, $st.x, $st.y, $st.w, $st.h, $st.dpr, $rc[0], $rc[1])
    [Win]::Click($px, $py)
    Start-Sleep -Milliseconds 400
    $st = Get-FieldState $Label
    if (-not $st.focus) { throw ("'" + $Label + "' did not take the focus when clicked") }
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
    Free-Core0
    $procs = @()
    for ($i = 0; $i -lt $Loops; $i++) {
        $p = Start-Process -FilePath 'powershell.exe' -ArgumentList '-NoProfile', '-Command', 'while ($true) { }' -PassThru -WindowStyle Hidden
        $p.ProcessorAffinity = [IntPtr]1
        $procs += $p
    }
    return $procs
}

function Stop-Load($Procs) { foreach ($p in $Procs) { try { $p.Kill() } catch { } }; Restore-Cores }

# The core the application is held to is no one else's: the runner's own agent (its worker keeps
# the job in touch with GitHub; round 1 lost contact with it in a loaded run) and this script
# (whose key timing is what is being tested) move to the other cores while the load runs.
$script:FreedProcs = @()
function Free-Core0 {
    $n = [Environment]::ProcessorCount
    if ($n -lt 2) { Write-Log 'one core only: the runner cannot be given a core of its own'; return }
    $mask = [IntPtr]((1 -shl $n) - 2)
    $names = @('Runner.Worker', 'Runner.Listener', 'powershell', 'pwsh')
    foreach ($p in (Get-Process | Where-Object { $names -contains $_.ProcessName })) {
        try { $p.ProcessorAffinity = $mask; $script:FreedProcs += $p.Id } catch { }
    }
    Write-Log ('{0} cores; {1} processes (runner agent, this script) moved off core 0' -f $n, $script:FreedProcs.Count)
}
function Restore-Cores {
    $n = [Environment]::ProcessorCount
    $all = [IntPtr]((1 -shl $n) - 1)
    foreach ($id in $script:FreedProcs) { try { $q = Get-Process -Id $id; $q.ProcessorAffinity = $all } catch { } }
    $script:FreedProcs = @()
}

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

# -- the Japanese input method (Text Services Framework) ------------------------

Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

public static class Tsf
{
    [ComImport, Guid("71c6e74c-0f28-11d8-a82a-00065b84435c"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface ITfInputProcessorProfileMgr
    {
        [PreserveSig] int ActivateProfile(uint profileType, ushort langId, ref Guid clsid, ref Guid profile, IntPtr hkl, uint flags);
    }

    // Makes this input method the active one of the session, as the language bar's switch does.
    // Returns the HRESULT, as text.
    public static string Activate(string clsid, string profile, ushort langId)
    {
        Type t = Type.GetTypeFromCLSID(new Guid("33C53A50-F456-4884-B049-85FD643ECFED"));
        object o = Activator.CreateInstance(t);
        ITfInputProcessorProfileMgr mgr = (ITfInputProcessorProfileMgr)o;
        Guid c = new Guid(clsid);
        Guid p = new Guid(profile);
        int hr = mgr.ActivateProfile(1, langId, ref c, ref p, IntPtr.Zero, 0x20000000 | 1);
        return "0x" + hr.ToString("X8");
    }
}
'@

# The Microsoft Japanese input method: the profile the language list names (round 2: a TSF one).
function Enable-JapaneseIme {
    $r = [Tsf]::Activate('{03B5835F-F03C-411B-9CE2-AA23E1171E36}', '{A76C93D9-5523-4E90-AAFA-4DB112F9AC76}', 0x0411)
    Write-Log ('ActivateProfile (Microsoft IME, Japanese): HRESULT ' + $r)
}

# What the field holds at its start, as a log line (reading only).
function Get-FieldHead([string]$Label, [int]$Chars) {
    return [string](Invoke-Cdp ('(function(){var e=' + (Field-Js $Label 'textarea') + ';return e?JSON.stringify({head:e.value.substring(0,' + $Chars + '),len:e.value.length,start:e.selectionStart,end:e.selectionEnd}):"no field";})()'))
}

# Passive observers on the page (they only record): what the input method and the keys do to the
# field, for the log of a check that fails. Read back with Get-FieldEvents.
function Watch-FieldEvents {
    [void](Invoke-Cdp '(function(){var L=window.__ev=[];function t(){return document.querySelector("textarea");}["compositionstart","compositionupdate","compositionend","keydown","beforeinput","input","focusout"].forEach(function(n){document.addEventListener(n,function(e){var x=t();L.push(n+(e.key?":"+e.key:"")+(e.data!=null?"["+e.data+"]":"")+(e.inputType?"/"+e.inputType:"")+"@"+(x?x.selectionStart+"-"+x.selectionEnd:"?"));},true);});document.addEventListener("selectionchange",function(){var x=t();L.push("sel@"+(x?x.selectionStart+"-"+x.selectionEnd:"?"));});return "ok";})()')
}
function Get-FieldEvents { return [string](Invoke-Cdp 'JSON.stringify(window.__ev||[])') }

# Ctrl+S that does not go through the input method: Ctrl is pressed with SendInput (the input method
# lets it through), S is posted to the page's window. With a conversion in progress the input method
# takes a real Ctrl+S for itself (it moves its cursor left: the same in a plain Edge page, round 2).
function Send-CtrlSPosted {
    $target = [Win]::FindChildHandle($script:Hwnd, 'Chrome_RenderWidgetHostHWND')
    if ($target -eq [IntPtr]::Zero) { throw 'no WebView2 window to post to' }
    [Win]::Key(0x11, $false)
    Start-Sleep -Milliseconds 60
    [Win]::PostKey($target, 0x53)
    Start-Sleep -Milliseconds 60
    [Win]::Key(0x11, $true)
}


# -- the page, by elements: read through DevTools, pressed with the mouse ----------

function Get-Js([string]$Expression) { return (Invoke-Cdp $Expression) }

# JS for "the first element of this selector whose text content contains this text" (null if none).
function Js-ByText([string]$Selector, [string]$Text) {
    return ('Array.from(document.querySelectorAll("' + $Selector + '")).filter(function(e){return e.textContent.indexOf("' + $Text + '")>=0;})[0]')
}

# JS for a card (or any element) whose own title element is exactly this text.
function Js-ByExactText([string]$Selector, [string]$Text) {
    return ('Array.from(document.querySelectorAll("' + $Selector + '")).filter(function(e){return e.textContent.trim()==="' + $Text + '";})[0]')
}

function Get-JsRect([string]$ElementExpression) {
    # Where it is, what of it can be seen (not outside the window, not outside a pane that scrolls), the middle of
    # what can be seen, and the pane that scrolls (so that a control below the fold can be brought into view).
    # What takes a press at that point is the element, something inside it, or an ancestor of it: a label that lets the
    # press through (pointer-events: none, as a Document Map row's label does) is pressed by its row.
    # It is seen when what shows of it is the whole of it, or at least 24 px: a sliver at the edge of a pane that scrolls (a choice whose
    # box begins on the last pixel of a dialog) is not pressed, the pane is turned first (RFC-080 PR 4b: that sliver was pressed, and missed).
    $j = Invoke-Cdp ('(function(){var e=' + $ElementExpression + ';if(!e)return "null";var r=e.getBoundingClientRect();var top=0,bottom=innerHeight;var sc=null;for(var p=e.parentElement;p;p=p.parentElement){var s=getComputedStyle(p);if(/(auto|scroll)/.test(s.overflowY)&&p.scrollHeight>p.clientHeight){var pr=p.getBoundingClientRect();top=Math.max(top,pr.top);bottom=Math.min(bottom,pr.bottom);if(!sc)sc=pr;}}var t=Math.max(r.top,top),b=Math.min(r.bottom,bottom);var cx=r.left+r.width/2,cy=(t+b)/2;var hit=b>=t+Math.min(r.height,24)&&b>t+1&&cx>=0&&cx<innerWidth&&!!document.elementFromPoint(cx,cy)&&(e.contains(document.elementFromPoint(cx,cy))||document.elementFromPoint(cx,cy).contains(e));return JSON.stringify({x:r.left,y:r.top,w:r.width,h:r.height,ih:window.innerHeight,iw:window.innerWidth,dpr:window.devicePixelRatio,cx:cx,cy:cy,hit:hit,scrolls:!!sc,sx:sc?sc.left+sc.width/2:0,sy:sc?sc.top+sc.height/2:0,below:r.top>(sc?sc.top+sc.height/2:innerHeight/2)});})()')
    if ([string]$j -eq 'null') { return $null }
    return ($j | ConvertFrom-Json)
}

# Waits until the element exists and can be seen, then presses it with the mouse (SendInput) at its middle.
function Click-Js([string]$ElementExpression, [int]$Seconds, [string]$What) {
    $deadline = (Get-Date).AddSeconds($Seconds)
    $r = $null
    $host_ = [Win]::FindChild($script:Hwnd, 'Chrome_RenderWidgetHostHWND')
    if (-not $host_) { throw 'no WebView2 window to click into' }
    $rc = $host_.Split(',') | ForEach-Object { [int]$_ }
    while ((Get-Date) -lt $deadline) {
        try {
            $r = Get-JsRect $ElementExpression
            if ($r -and $r.w -gt 0 -and $r.h -gt 0) {
                # Seen: press it. Below the fold of a pane that scrolls: turn the mouse wheel over that pane, as a
                # person does, and look again. (A pane that does not scroll keeps the old rule: inside the window.)
                if ($r.hit) { break }
                if ($r.scrolls) {
                    $wx = [int]($rc[0] + $r.sx * $r.dpr); $wy = [int]($rc[1] + $r.sy * $r.dpr)
                    if ($r.below) { [Win]::Wheel($wx, $wy, -120) } else { [Win]::Wheel($wx, $wy, 120) }
                    Start-Sleep -Milliseconds 300
                    $r = $null
                    continue
                }
                if ($r.y -ge 0 -and $r.y -lt $r.ih) { break }
            }
        } catch { }
        $r = $null
        Start-Sleep -Milliseconds 400
    }
    if (-not $r) { throw ('no ' + $What + ' to press on the page within ' + $Seconds + ' s') }
    $px = [int]($rc[0] + $r.cx * $r.dpr)
    $py = [int]($rc[1] + $r.cy * $r.dpr)
    Write-Log ('press ' + $What + ' at ' + $px + ',' + $py)
    [Win]::Click($px, $py)
    Start-Sleep -Milliseconds 500
}

# Waits until a JS expression is true on the page. Returns whether it became true.
function Wait-Js([string]$Expression, [int]$Seconds) {
    $deadline = (Get-Date).AddSeconds($Seconds)
    while ((Get-Date) -lt $deadline) {
        try { if ((Invoke-Cdp ('!!(' + $Expression + ')')) -eq $true) { return $true } } catch { }
        Start-Sleep -Milliseconds 400
    }
    return $false
}

function Get-WindowTitle {
    $mine = [string]$script:Hwnd.ToInt64()
    foreach ($w in [Win]::TopWindows([uint32[]](Get-Tree $script:App.Id))) { $f = $w.Split('|', 4); if ($f[0] -eq $mine) { return $f[3] } }
    return ''
}

# -- the native file dialog: read and pressed through UI Automation ----------------

# The visible dialog of the application ("#32770"), waited for. Returns its handle.
function Wait-Dialog([int]$Seconds) {
    $deadline = (Get-Date).AddSeconds($Seconds)
    while ((Get-Date) -lt $deadline) {
        foreach ($w in [Win]::TopWindows([uint32[]](Get-Tree $script:App.Id))) {
            $f = $w.Split('|', 4)
            if ($f[2] -eq '#32770' -and $f[1] -eq 'True') { Write-Log ('file dialog: "' + $f[3] + '"'); return [IntPtr][int64]$f[0] }
        }
        Start-Sleep -Milliseconds 300
    }
    throw ('no file dialog within ' + $Seconds + ' s; windows: ' + ([Win]::TopWindows([uint32[]](Get-Tree $script:App.Id)) -join ' ; '))
}

function Test-DialogOpen {
    foreach ($w in [Win]::TopWindows([uint32[]](Get-Tree $script:App.Id))) { $f = $w.Split('|', 4); if ($f[2] -eq '#32770' -and $f[1] -eq 'True') { return $true } }
    return $false
}

function Get-DialogElements($Dialog, [string]$Type) {
    $root = [Windows.Automation.AutomationElement]::FromHandle($Dialog)
    $cond = [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::ControlTypeProperty, ([Windows.Automation.ControlType]::$Type))
    return @($root.FindAll([Windows.Automation.TreeScope]::Descendants, $cond))
}

# Types the path into the dialog's file name box with real keys: the box has the focus when the dialog opens.
# (UI Automation's SetValue on the dialog's controls timed out on a runner; the keys are what a person does.)
function Set-DialogFileName($Dialog, [string]$Path) {
    [void][Win]::SetForegroundWindow($Dialog)
    Start-Sleep -Milliseconds 500
    Send-Text $Path 15
    Start-Sleep -Milliseconds 500
}

# Presses a dialog button by its id: 1 is Open or Save, 2 is Cancel.
function Press-DialogButton($Dialog, [string]$Id) {
    $buttons = Get-DialogElements $Dialog 'Button'
    Write-Log ('  dialog buttons: ' + (($buttons | ForEach-Object { $_.Current.Name + '#' + $_.Current.AutomationId }) -join ', '))
    $b = $buttons | Where-Object { $_.Current.AutomationId -eq $Id } | Select-Object -First 1
    if (-not $b) { throw ('the file dialog has no button with id ' + $Id) }
    $b.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
}

function Wait-DialogGone([int]$Seconds) {
    $deadline = (Get-Date).AddSeconds($Seconds)
    while ((Get-Date) -lt $deadline) { if (-not (Test-DialogOpen)) { return $true }; Start-Sleep -Milliseconds 300 }
    return $false
}

# Ctrl+O, the path in the real dialog, Open.
function Open-ThroughDialog([string]$Path) {
    Send-Chord @('Ctrl', 'O')
    $dlg = Wait-Dialog 30
    Set-DialogFileName $dlg $Path
    Send-Chord @('Enter')
    if (-not (Wait-DialogGone 30)) { throw 'the file dialog did not close after Open' }
}
