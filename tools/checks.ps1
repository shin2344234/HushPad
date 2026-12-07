# Runs the manual checks that need neither Windows Hello nor a sign-in, against
# the debug sample (`target\debug\hushpad.exe --sample`, a throwaway vault in
# %TEMP%\Hushpad-sample). Every run appends dated PASS, FAIL and SKIP lines to
# docs\check-results.md. See docs\manual-checks.md for which checks stay manual.
#
#   cargo build
#   powershell -ExecutionPolicy Bypass -File tools\checks.ps1
#   powershell -ExecutionPolicy Bypass -File tools\checks.ps1 -Only capture,clipboard
#   powershell -ExecutionPolicy Bypass -File tools\checks.ps1 -Long   (adds the 5 minute lock spot check)
#
# It starts its own debug instance and stops only that process by PID. Close any
# other debug instance first (it has one mutex). It puts text on the clipboard
# and sends keys to the Hushpad window, so leave the keyboard alone while it runs.
param(
    [string[]]$Only = @(),
    [switch]$Long,
    [switch]$NoRun,
    [string]$Results = (Join-Path $PSScriptRoot "..\docs\check-results.md")
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;

public static class Hp {
    public delegate bool EnumProc(IntPtr h, IntPtr l);
    [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr p, EnumProc f, IntPtr l);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc f, IntPtr l);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] public static extern bool GetWindowDisplayAffinity(IntPtr h, out uint a);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int cx, int cy, uint flags);
    // Gives the window a client area of w by h pixels, keeping its position.
    public static void SetClientSize(IntPtr h, int w, int ht) {
        RECT wr, cr; GetWindowRect(h, out wr); GetClientRect(h, out cr);
        int bw = (wr.r - wr.l) - cr.r, bh = (wr.b - wr.t) - cr.b;
        SetWindowPos(h, IntPtr.Zero, 0, 0, w + bw, ht + bh, 0x0002 | 0x0004 | 0x0010);   // NOMOVE, NOZORDER, NOACTIVATE
    }
    [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr SendMessageW(IntPtr h, uint m, IntPtr w, string l);
    [DllImport("user32.dll")] static extern IntPtr SendMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] static extern void keybd_event(byte vk, byte sc, uint fl, UIntPtr ex);
    [DllImport("user32.dll")] static extern bool ClientToScreen(IntPtr h, ref POINT p);
    [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] static extern bool OpenClipboard(IntPtr h);
    [DllImport("user32.dll")] static extern bool CloseClipboard();
    [DllImport("user32.dll")] static extern uint EnumClipboardFormats(uint f);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClipboardFormatName(uint f, StringBuilder s, int n);
    [DllImport("user32.dll")] static extern IntPtr GetClipboardData(uint f);
    [DllImport("user32.dll")] static extern uint GetClipboardSequenceNumber();
    [DllImport("kernel32.dll")] static extern IntPtr GlobalLock(IntPtr h);
    [DllImport("kernel32.dll")] static extern bool GlobalUnlock(IntPtr h);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern uint GetSysColor(int i);
    public struct RECT { public int l, t, r, b; }
    public struct POINT { public int x, y; }

    public static IntPtr MainWindow(uint pid) {
        IntPtr found = IntPtr.Zero;
        EnumWindows((h, l) => {
            uint p; GetWindowThreadProcessId(h, out p);
            if (p == pid && IsWindowVisible(h)) {
                var s = new StringBuilder(64); GetClassName(h, s, 64);
                if (s.ToString().StartsWith("Hushpad") || found == IntPtr.Zero) found = h;
            }
            return true;
        }, IntPtr.Zero);
        return found;
    }

    // Visible child windows of a class prefix, for example EDIT or RICHEDIT.
    public static IntPtr[] Children(IntPtr parent, string classPrefix, bool visibleOnly) {
        var list = new List<IntPtr>();
        EnumChildWindows(parent, (h, l) => {
            var s = new StringBuilder(64); GetClassName(h, s, 64);
            if (s.ToString().StartsWith(classPrefix, StringComparison.OrdinalIgnoreCase) && (!visibleOnly || IsWindowVisible(h))) list.Add(h);
            return true;
        }, IntPtr.Zero);
        return list.ToArray();
    }

    // Top-level windows of the process other than the main one, as "class|title".
    public static string[] Dialogs(uint pid, IntPtr main) {
        var list = new List<string>();
        EnumWindows((h, l) => {
            uint p; GetWindowThreadProcessId(h, out p);
            if (p == pid && h != main && IsWindowVisible(h)) {
                var c = new StringBuilder(64); GetClassName(h, c, 64);
                var t = new StringBuilder(256); GetWindowText(h, t, 256);
                list.Add(h.ToInt64() + "|" + c + "|" + t);
            }
            return true;
        }, IntPtr.Zero);
        return list.ToArray();
    }

    public static string Text(IntPtr h) { var s = new StringBuilder(4096); GetWindowText(h, s, 4096); return s.ToString(); }
    public static void SetText(IntPtr h, string t) { SendMessageW(h, 0x000C, IntPtr.Zero, t); }
    public static string GetEditText(IntPtr h) {
        var s = new StringBuilder(8192);
        IntPtr n = SendMessageW(h, 0x000D, (IntPtr)8192, IntPtr.Zero);
        // WM_GETTEXT needs a buffer pointer, so use the string overload below.
        return GetTextW(h);
    }
    [DllImport("user32.dll", CharSet = CharSet.Unicode, EntryPoint = "SendMessageW")] static extern IntPtr SendMessageBuf(IntPtr h, uint m, IntPtr w, StringBuilder l);
    static string GetTextW(IntPtr h) { var s = new StringBuilder(8192); SendMessageBuf(h, 0x000D, (IntPtr)8192, s); return s.ToString(); }


    // ---- Tree view rows, read through memory of the process that owns the tree ----
    [DllImport("kernel32.dll")] static extern IntPtr OpenProcess(uint a, bool i, uint pid);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
    [DllImport("kernel32.dll")] static extern IntPtr VirtualAllocEx(IntPtr p, IntPtr a, UIntPtr n, uint t, uint pr);
    [DllImport("kernel32.dll")] static extern bool VirtualFreeEx(IntPtr p, IntPtr a, UIntPtr n, uint t);
    [DllImport("kernel32.dll")] static extern bool WriteProcessMemory(IntPtr p, IntPtr a, byte[] b, UIntPtr n, out UIntPtr w);
    [DllImport("kernel32.dll")] static extern bool ReadProcessMemory(IntPtr p, IntPtr a, byte[] b, UIntPtr n, out UIntPtr r);
    // Every row of a tree view as "depth|name|selected", in display order.
    // A real left drag between client points of h, in steps so the tree sees the move.
    public static void RealDrag(IntPtr h, int x1, int y1, int x2, int y2) {
        var p = new POINT { x = x1, y = y1 }; ClientToScreen(h, ref p); SetCursorPos(p.x, p.y);
        System.Threading.Thread.Sleep(80);
        mouse_event(0x0002, 0, 0, 0, UIntPtr.Zero); System.Threading.Thread.Sleep(80);
        for (int i = 1; i <= 10; i++) {
            var q = new POINT { x = x1 + (x2 - x1) * i / 10, y = y1 + (y2 - y1) * i / 10 }; ClientToScreen(h, ref q); SetCursorPos(q.x, q.y);
            mouse_event(0x0001, 1, 0, 0, UIntPtr.Zero); mouse_event(0x0001, -1, 0, 0, UIntPtr.Zero);   // relative nudge makes real input
            System.Threading.Thread.Sleep(40);
        }
        System.Threading.Thread.Sleep(120);
        mouse_event(0x0004, 0, 0, 0, UIntPtr.Zero);
    }
    [DllImport("user32.dll")] static extern int GetSystemMetrics(int n);
    public static int RowHeight(IntPtr tree) { return (int)SendMessageW(tree, 0x111C, IntPtr.Zero, IntPtr.Zero); }   // TVM_GETITEMHEIGHT

    public static string[] TreeRows(IntPtr tree) {
        uint pid; GetWindowThreadProcessId(tree, out pid);
        IntPtr proc = OpenProcess(0x0038 | 0x0400, false, pid);   // VM_OPERATION | VM_READ | VM_WRITE
        var rows = new List<string>();
        IntPtr mem = VirtualAllocEx(proc, IntPtr.Zero, (UIntPtr)1024, 0x3000, 0x04);
        try {
            IntPtr caret = SendMessageW(tree, 0x110A, (IntPtr)9, IntPtr.Zero);
            Walk(proc, tree, mem, SendMessageW(tree, 0x110A, (IntPtr)0, IntPtr.Zero), 0, caret, rows);
        } finally { VirtualFreeEx(proc, mem, UIntPtr.Zero, 0x8000); CloseHandle(proc); }
        return rows.ToArray();
    }
    static void Walk(IntPtr proc, IntPtr tree, IntPtr mem, IntPtr item, int depth, IntPtr caret, List<string> rows) {
        while (item != IntPtr.Zero) {
            var tv = new byte[64];
            BitConverter.GetBytes(0x0001).CopyTo(tv, 0);                  // TVIF_TEXT
            BitConverter.GetBytes(item.ToInt64()).CopyTo(tv, 8);          // hItem
            BitConverter.GetBytes((mem + 128).ToInt64()).CopyTo(tv, 24);  // pszText
            BitConverter.GetBytes(256).CopyTo(tv, 32);                    // cchTextMax
            UIntPtr n;
            WriteProcessMemory(proc, mem, tv, (UIntPtr)64, out n);
            SendMessageW(tree, 0x113E, IntPtr.Zero, mem);                 // TVM_GETITEMW
            var text = new byte[512];
            ReadProcessMemory(proc, mem + 128, text, (UIntPtr)512, out n);
            string name = Encoding.Unicode.GetString(text); int z = name.IndexOf('\0'); if (z >= 0) name = name.Substring(0, z);
            rows.Add(depth + "|" + name + "|" + (item == caret ? "1" : "0"));
            Walk(proc, tree, mem, SendMessageW(tree, 0x110A, (IntPtr)4, item), depth + 1, caret, rows);
            item = SendMessageW(tree, 0x110A, (IntPtr)1, item);
        }
    }
    public static bool Visible(IntPtr h) { return IsWindowVisible(h); }
    public static uint Affinity(IntPtr h) { uint a = 99; GetWindowDisplayAffinity(h, out a); return a; }

    public static void Post(IntPtr h, uint m, long w, long l) { PostMessageW(h, m, (IntPtr)w, (IntPtr)l); }
    public static void Send(IntPtr h, uint m, long w, long l) { SendMessageW(h, m, (IntPtr)w, (IntPtr)l); }

    // A click at client coordinates, posted so the real cursor stays where it is.
    public static void Click(IntPtr h, int x, int y, bool right) {
        IntPtr l = (IntPtr)((y << 16) | (x & 0xffff));
        PostMessageW(h, 0x0200, IntPtr.Zero, l);
        PostMessageW(h, right ? 0x0204u : 0x0201u, (IntPtr)(right ? 2 : 1), l);
        PostMessageW(h, right ? 0x0205u : 0x0202u, IntPtr.Zero, l);
    }
    // Popup menus open at the cursor, so move it onto the window first.
    public static void CursorToClient(IntPtr h, int x, int y) {
        var p = new POINT { x = x, y = y }; ClientToScreen(h, ref p); SetCursorPos(p.x, p.y);
    }
    public static int[] ClientSize(IntPtr h) { RECT r; GetClientRect(h, out r); return new[] { r.r, r.b }; }
    public static int[] ClientOrigin(IntPtr h) { var p = new POINT(); ClientToScreen(h, ref p); return new[] { p.x, p.y }; }

    public static void KeyDown(byte vk) { keybd_event(vk, 0, 0, UIntPtr.Zero); System.Threading.Thread.Sleep(40); }
    public static void KeyUp(byte vk) { keybd_event(vk, 0, 2, UIntPtr.Zero); System.Threading.Thread.Sleep(40); }
    public static void Key(byte vk) { keybd_event(vk, 0, 0, UIntPtr.Zero); keybd_event(vk, 0, 2, UIntPtr.Zero); }
    public static void Chord(byte mod, byte vk) {
        keybd_event(mod, 0, 0, UIntPtr.Zero); keybd_event(vk, 0, 0, UIntPtr.Zero);
        keybd_event(vk, 0, 2, UIntPtr.Zero); keybd_event(mod, 0, 2, UIntPtr.Zero);
    }

    // Moves the real cursor to client coordinates of h and says whether the hand cursor shows there.
    // The move sends WM_SETCURSOR, so the window under it picks the cursor as for a person.
    [StructLayout(LayoutKind.Sequential)] struct CURSORINFO { public int cbSize; public int flags; public IntPtr hCursor; public POINT pt; }
    [DllImport("user32.dll")] static extern bool GetCursorInfo(ref CURSORINFO ci);
    [DllImport("user32.dll")] static extern IntPtr LoadCursorW(IntPtr h, IntPtr id);
    [DllImport("user32.dll")] static extern void mouse_event(uint f, int dx, int dy, uint d, UIntPtr e);
    public static bool HandAt(IntPtr h, int x, int y) {
        var p = new POINT { x = x, y = y }; ClientToScreen(h, ref p); SetCursorPos(p.x, p.y);
        System.Threading.Thread.Sleep(25);
        var ci = new CURSORINFO(); ci.cbSize = Marshal.SizeOf(ci); GetCursorInfo(ref ci);
        return ci.hCursor == LoadCursorW(IntPtr.Zero, (IntPtr)32649);   // IDC_HAND
    }
    // A real left click at client coordinates of h. It goes through the input queue after any
    // keybd_event before it, so a held Ctrl is down when the window reads GetKeyState.
    public static void RealClick(IntPtr h, int x, int y) {
        var p = new POINT { x = x, y = y }; ClientToScreen(h, ref p); SetCursorPos(p.x, p.y);
        System.Threading.Thread.Sleep(40);
        mouse_event(0x0002, 0, 0, 0, UIntPtr.Zero); System.Threading.Thread.Sleep(40);
        mouse_event(0x0004, 0, 0, 0, UIntPtr.Zero);
    }

    public static uint ClipSeq() { return GetClipboardSequenceNumber(); }
    // Clipboard formats now on it, as "name=dword" for the registered ones that hold a 4 byte value.
    public static string ClipFormats() {
        var list = new List<string>();
        for (int i = 0; i < 20 && !OpenClipboard(IntPtr.Zero); i++) System.Threading.Thread.Sleep(25);
        try {
            uint f = 0;
            while ((f = EnumClipboardFormats(f)) != 0) {
                var s = new StringBuilder(128);
                string name = f < 0xC000 ? ("#" + f) : (GetClipboardFormatName(f, s, 128) > 0 ? s.ToString() : "#" + f);
                if (f >= 0xC000) {
                    IntPtr data = GetClipboardData(f);
                    if (data != IntPtr.Zero) {
                        IntPtr p = GlobalLock(data);
                        if (p != IntPtr.Zero) { name += "=" + Marshal.ReadInt32(p); GlobalUnlock(data); }
                    }
                }
                list.Add(name);
            }
        } finally { CloseClipboard(); }
        return string.Join(",", list);
    }
}
'@

[void][Hp]::SetProcessDPIAware()
$exe = Join-Path $PSScriptRoot "..\target\debug\hushpad.exe"
if (-not (Test-Path $exe)) { throw "Build the debug exe first: cargo build" }
$exe = (Resolve-Path $exe).Path

# ---- Results file ----

$script:runStart = Get-Date
$script:lines = New-Object System.Collections.Generic.List[string]
$script:failed = 0

function Result([string]$id, [string]$status, [string]$what) {
    if ($status -eq "FAIL") { $script:failed++ }
    $line = "- {0} | {1} | {2} | {3}" -f (Get-Date -Format "yyyy-MM-dd HH:mm:ss"), $status, $id, $what
    $script:lines.Add($line)
    Write-Host $line
}
function Expect([string]$id, [bool]$ok, [string]$what) {
    Result $id ($(if ($ok) { "PASS" } else { "FAIL" })) $what
}

# ---- App control ----

$script:proc = $null
$script:hwnd = [IntPtr]::Zero
$script:lastInput = $null

function Start-App([int]$tab = 0, [string]$vault = "") {
    $busy = Get-Process hushpad -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe }
    if ($busy) { throw "A debug Hushpad is already running (PID $($busy.Id -join ',')). Close it first; this script only stops what it starts." }
    $env:NM_SAMPLE_TAB = "$tab"   # the sample tab that opens first
    $argList = if ($vault) { @("--vault", "`"$vault`"") } else { @("--sample") }
    $script:proc = Start-Process $exe -ArgumentList $argList -PassThru
    Remove-Item Env:NM_SAMPLE_TAB
    $script:hwnd = [IntPtr]::Zero
    for ($i = 0; $i -lt 100 -and $script:hwnd -eq [IntPtr]::Zero; $i++) {
        Start-Sleep -Milliseconds 100
        $script:hwnd = [Hp]::MainWindow([uint32]$script:proc.Id)
    }
    if ($script:hwnd -eq [IntPtr]::Zero) { throw "Hushpad window not found" }
    # The click spots below were read off a 420 pixel wide client area, where the settings
    # column starts at the left margin. The window otherwise opens at its saved or default
    # size. Windows keeps it at its minimum if that is larger; Row and the tooltip spots adjust.
    [Hp]::SetClientSize($script:hwnd, (Scale 420), (Scale 380))
    Start-Sleep -Milliseconds 2500
    Focus-App
}
function Stop-App {
    if ($script:proc -and -not $script:proc.HasExited) {
        Stop-Process -Id $script:proc.Id -Force
        # Stop-Process returns before the process is gone, and the next Start-App would see it.
        if (-not $script:proc.WaitForExit(10000)) { throw "Hushpad (PID $($script:proc.Id)) did not exit within 10 s" }
    }
    $script:proc = $null
}
# Windows refuses SetForegroundWindow while another app holds the foreground, and the
# keys and clicks that follow then go elsewhere. An Alt tap lifts that lock, so retry with one.
function Focus-App {
    for ($i = 0; $i -lt 5; $i++) {
        [void][Hp]::SetForegroundWindow($script:hwnd)
        Start-Sleep -Milliseconds 300
        if ([Hp]::GetForegroundWindow() -eq $script:hwnd) { return }
        [Hp]::Key(0x12)
    }
    throw "Hushpad could not take the foreground. Leave the keyboard, mouse and other windows alone during the run."
}

# Client coordinates in the settings and tab layout were read off a window at 96 dpi;
# scale them to this window's dpi.
function Scale([int]$v) { [int]($v * [Hp]::GetDpiForWindow($script:hwnd) / 96) }
function Click-At([int]$x, [int]$y, [bool]$right = $false) {
    [Hp]::Click($script:hwnd, (Scale $x), (Scale $y), $right)
    Start-Sleep -Milliseconds 500
}
function Editors { [Hp]::Children($script:hwnd, "HushpadEditor", $true) }
function Is-Unlocked { (Editors).Count -gt 0 }

function Open-Settings {
    Focus-App
    # With hiding on, a screen grab cannot see the window, so wait blind and keep the last shift.
    if ([Hp]::Affinity($script:hwnd) -ne 0) { [Hp]::Chord(0x11, 0xBC); Start-Sleep -Milliseconds 700; return }
    $before = Grab $null
    [Hp]::Chord(0x11, 0xBC)
    # Wait for the page to replace the note, or a grab can catch blue note text.
    for ($i = 0; $i -lt 30; $i++) {
        Start-Sleep -Milliseconds 100
        $now = Grab $null
        $changed = (Diff-Share $before $now) -gt 0.1
        $now.Dispose()
        if ($changed) { break }
    }
    $before.Dispose()
    Start-Sleep -Milliseconds 300
    $script:sy = Settings-Shift
}
function Close-Settings { [Hp]::Post($script:hwnd, 0x0100, 0x1B, 0); Start-Sleep -Milliseconds 400 }

# Settings rows (client coordinates at 96 dpi, with the lock row centred at 119).
$rowLock = 119; $rowCapture = 155
$script:sy = 0
# The page centres itself vertically, so its rows move with the window height and with
# the rows it shows. The lock row's blue value is the first blue text on the right half;
# the shift is how far its centre sits from 119.
function Settings-Shift {
    $bmp = Grab $null
    $dpi = [Hp]::GetDpiForWindow($script:hwnd)
    $top = -1; $bottom = -1
    # The page never sits higher than its 16 pixel top margin, which puts the lock row's
    # centre at 119 or below. Starting at 100 skips the strip and any tooltip under it.
    for ($y = [int](100 * $dpi / 96); $y -lt $bmp.Height; $y++) {
        $blue = $false
        for ($x = [int]($bmp.Width / 2); $x -lt $bmp.Width - 10; $x += 2) {
            $c = $bmp.GetPixel($x, $y)
            if ($c.B -gt 200 -and ($c.B - $c.R) -gt 60) { $blue = $true; break }
        }
        if ($blue) { if ($top -lt 0) { $top = $y }; $bottom = $y }
        elseif ($top -ge 0) { break }
    }
    $bmp.Dispose()
    if ($top -lt 0) { throw "Settings page not found: no blue lock value on the right half" }
    [int](($top + $bottom) / 2 * 96 / $dpi) - $rowLock
}
# A settings row's y, corrected for the page's shift.
function Row([int]$y) { $y + $script:sy }

# Picks one entry of a popup menu opened at the cursor, counting from the first.
function Pick-Menu([int]$nth) {
    for ($i = 0; $i -lt $nth; $i++) { [Hp]::Key(0x28); Start-Sleep -Milliseconds 60 }
    [Hp]::Key(0x0D)
    Start-Sleep -Milliseconds 500
}
# Lock steps: 1 is 30 seconds, 2 is 1 minute, 10 is Never.
function Set-LockAfter([int]$step) {
    Open-Settings
    [Hp]::CursorToClient($script:hwnd, (Scale 343), (Scale (Row $rowLock)))
    Focus-App
    Click-At 343 (Row $rowLock)
    Pick-Menu $step
    Close-Settings
    # Quiet the pointer so the timer counts from here.
    $script:lastInput = Get-Date
}

function Grab([string]$path) {
    $o = [Hp]::ClientOrigin($script:hwnd); $s = [Hp]::ClientSize($script:hwnd)
    $bmp = New-Object System.Drawing.Bitmap $s[0], $s[1]
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($o[0], $o[1], 0, 0, (New-Object System.Drawing.Size $s[0], $s[1]))
    $g.Dispose()
    if ($path) { $bmp.Save($path) }
    $bmp
}
# Share of sampled pixels that differ clearly between two grabs.
function Diff-Share($a, $b) {
    $n = 0; $d = 0
    for ($y = 0; $y -lt $a.Height; $y += 6) {
        for ($x = 0; $x -lt $a.Width; $x += 6) {
            $p = $a.GetPixel($x, $y); $q = $b.GetPixel($x, $y)
            $n++
            if ([Math]::Abs($p.R - $q.R) + [Math]::Abs($p.G - $q.G) + [Math]::Abs($p.B - $q.B) -gt 60) { $d++ }
        }
    }
    $d / $n
}

# Waits until the editor is gone, returns seconds since $since, or -1 on timeout.
function Wait-Locked([datetime]$since, [int]$timeoutSec) {
    while (((Get-Date) - $since).TotalSeconds -lt $timeoutSec) {
        if (-not (Is-Unlocked)) { return [Math]::Round(((Get-Date) - $since).TotalSeconds, 1) }
        Start-Sleep -Milliseconds 100
    }
    -1
}

# ---- Checks ----

$checks = [ordered]@{}

# Screen capture, steps 1 and 5 of the manual list plus the window flag behind 2 to 4.
$checks["capture"] = {
    Start-App
    Expect "capture.sample-off" ([Hp]::Affinity($script:hwnd) -eq 0) "the sample opens with hiding off, affinity 0x0"
    $off = Grab $null
    Open-Settings
    Click-At 31 (Row $rowCapture)
    Close-Settings
    $aff = [Hp]::Affinity($script:hwnd)
    Expect "capture.on" ($aff -eq 0x11) ("hiding on sets display affinity 0x11 (read 0x{0:X})" -f $aff)
    $on = Grab $null
    $share = Diff-Share $off $on
    Expect "capture.grab-hides-window" ($share -gt 0.15) ("a screen grab with hiding on no longer shows the settings page, {0:P0} of sampled pixels differ from the grab with hiding off" -f $share)
    Open-Settings
    Click-At 31 (Row $rowCapture)
    Close-Settings
    $aff = [Hp]::Affinity($script:hwnd)
    Expect "capture.off-again" ($aff -eq 0) ("hiding off again sets affinity 0x0 (read 0x{0:X})" -f $aff)
    Stop-App
}

# Win+L and sleep, steps 1 to 3 of the Windows lock and sleep list, by the same
# window messages Windows sends. The Hello prompt step and a real Win+L stay manual.
$checks["winlock"] = {
    Start-App
    Expect "winlock.start-unlocked" (Is-Unlocked) "the sample starts unlocked"
    [Hp]::Post($script:hwnd, 0x02B1, 7, 1)   # WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK
    Start-Sleep -Milliseconds 800
    Expect "winlock.session-lock" (-not (Is-Unlocked)) "a Windows session lock locks Hushpad when the timer is on"
    Stop-App
    Start-App
    [Hp]::Post($script:hwnd, 0x0218, 4, 0)   # WM_POWERBROADCAST, PBT_APMSUSPEND
    Start-Sleep -Milliseconds 800
    Expect "winlock.sleep" (-not (Is-Unlocked)) "sleep (suspend) locks Hushpad when the timer is on"
    Stop-App
    Start-App
    Set-LockAfter 10
    [Hp]::Post($script:hwnd, 0x02B1, 7, 1)
    Start-Sleep -Milliseconds 800
    Expect "winlock.never-on" (-not (Is-Unlocked)) "with Never and Lock when Windows locks or sleeps on (the default), a session lock locks Hushpad"
    Stop-App
    Start-App
    Set-LockAfter 10
    Open-Settings
    Click-At 31 (Row 155)                       # the Windows lock row, third in the page with Never
    Close-Settings
    [Hp]::Post($script:hwnd, 0x02B1, 7, 1)
    Start-Sleep -Milliseconds 800
    Expect "winlock.never-off" (Is-Unlocked) "with Never and the setting off, a session lock leaves Hushpad unlocked"
    Stop-App
}

# Clipboard, steps 1 to 4. Win+V itself is shown through the flags Windows reads.
$checks["clipboard"] = {
    Start-App
    $edit = (Editors)[0]
    # The F31 control answers no WM_GETTEXT, so the sample note's known first lines stand in for it.
    $before = "# Hushpad`n![image](nm:"
    Focus-App
    [Hp]::Chord(0x11, 0x41)            # Ctrl+A in the editor
    Start-Sleep -Milliseconds 200
    [Hp]::Chord(0x11, 0x43)            # Ctrl+C
    Start-Sleep -Milliseconds 600
    $text = Get-Clipboard -Raw
    $copied = Get-Date
    Expect "clipboard.paste" ($text -and $text.Replace("`r`n", "`n").TrimEnd().Length -gt 0 -and $before.Replace("`r", "").Contains($text.Replace("`r`n", "`n").Replace("`r", "").Trim().Split("`n")[0])) "the copied note text is on the clipboard as plain text"
    $fmt = [Hp]::ClipFormats()
    Expect "clipboard.history" ($fmt -match "ExcludeClipboardContentFromMonitorProcessing" -and $fmt -match "CanIncludeInClipboardHistory=0" -and $fmt -match "CanUploadToCloudClipboard=0") "kept out of Win+V history and cloud clipboard (formats: $fmt)"
    # Another app copies within the 30 seconds.
    Start-Sleep -Seconds 5
    Set-Clipboard -Value "other app text"
    $other = [Hp]::ClipSeq()
    $left = 31 - ((Get-Date) - $copied).TotalSeconds
    if ($left -gt 0) { Start-Sleep -Seconds ([int][Math]::Ceiling($left)) }
    Expect "clipboard.other-app-kept" ((Get-Clipboard -Raw) -eq "other app text") "Hushpad leaves another app's copy alone after 30 seconds"
    # Copy again and wait for the clear.
    Focus-App
    [Hp]::Chord(0x11, 0x41)
    Start-Sleep -Milliseconds 200
    [Hp]::Chord(0x11, 0x43)
    Start-Sleep -Milliseconds 600
    $copied = Get-Date
    Start-Sleep -Seconds 31
    $fmt = [Hp]::ClipFormats()
    Expect "clipboard.cleared-30s" ([string]::IsNullOrEmpty($fmt) -and -not (Get-Clipboard -Raw)) "the clipboard is empty 31 seconds after the copy"
    Stop-App
}

# Task box click and Ctrl+click links (F30, HP-38). Two lines go in at the top of the sample
# note: a link to a TCP listener this script opens on a free local port, and an open task.
# The Ctrl+click opens that link in the default browser, which leaves one tab on a page that
# says the check reached it. The link's request at the listener is the proof it opened.
function Type-Text([IntPtr]$edit, [string]$text) {
    foreach ($c in $text.ToCharArray()) { [Hp]::Post($edit, 0x0102, [int]$c, 0); Start-Sleep -Milliseconds 15 }
    Start-Sleep -Milliseconds 300
}
# Ctrl+Home in the F31 control goes to the line start only, so Page Up runs the caret to the top.
function To-Top {
    for ($i = 0; $i -lt 8; $i++) { [Hp]::Key(0x21); Start-Sleep -Milliseconds 40 }
    [Hp]::Key(0x24); Start-Sleep -Milliseconds 200
}
function Copy-Note {
    Focus-App
    Set-Clipboard -Value " "           # An empty note copies nothing, so a stale copy must not pass for it.
    [Hp]::Chord(0x11, 0x41)            # Ctrl+A
    Start-Sleep -Milliseconds 200
    [Hp]::Chord(0x11, 0x43)            # Ctrl+C
    Start-Sleep -Milliseconds 600
    $t = (Get-Clipboard -Raw) -replace "`r`n?", "`n"
    # Back to the top with the caret on the third line, so the first two draw rendered.
    To-Top
    [Hp]::Key(0x28); Start-Sleep -Milliseconds 60; [Hp]::Key(0x28); Start-Sleep -Milliseconds 400
    $t
}
# The first spot in the top rows where the hand shows, scanning rows top down.
function Find-Hand([IntPtr]$edit, [int]$maxY) {
    for ($y = 1; $y -lt $maxY; $y += 2) {
        for ($x = (Scale 4); $x -lt (Scale 60); $x += 2) {
            if ([Hp]::HandAt($edit, $x, $y)) { return @($x, $y) }
        }
    }
    $null
}
# Requests for /hp38 that reach the listener within the wait. Other paths (a favicon) are read and dropped.
function Link-Hits($listener, [int]$waitMs) {
    $hits = 0
    $until = (Get-Date).AddMilliseconds($waitMs)
    while ((Get-Date) -lt $until) {
        if ($listener.Pending()) {
            $client = $listener.AcceptTcpClient()
            try {
                $client.ReceiveTimeout = 3000
                $stream = $client.GetStream()
                $line = (New-Object System.IO.StreamReader($stream)).ReadLine()
                if ($line -match "^GET /hp38 ") { $hits++ }
                $body = "Hushpad check HP-38: Ctrl+click opened this link. This tab can be closed."
                $bytes = [Text.Encoding]::ASCII.GetBytes("HTTP/1.1 200 OK`r`nContent-Type: text/plain`r`nContent-Length: $($body.Length)`r`nConnection: close`r`n`r`n$body")
                $stream.Write($bytes, 0, $bytes.Length)
            } catch {} finally { $client.Close() }
        } else { Start-Sleep -Milliseconds 50 }
    }
    $hits
}
$checks["tasks"] = {
    $listener = New-Object System.Net.Sockets.TcpListener([Net.IPAddress]::Loopback, 0)
    $listener.Start()
    try {
        $port = $listener.LocalEndpoint.Port
        $url = "http://127.0.0.1:$port/hp38"
        Start-App
        $edit = (Editors)[0]
        $notes = Join-Path (Join-Path $env:TEMP "Hushpad-sample") "notes"
        Focus-App
        To-Top
        Type-Text $edit "[hp38]($url)`r- [ ] hp38 box`r"
        $text = Copy-Note
        $ok = $text.StartsWith("[hp38]($url)`n- [ ] hp38 box`n")
        $head = ($text.Split("`n") | Select-Object -First 3) -join " / "
        Expect "tasks.setup" $ok "the link and the open task are the note's first two lines (read '$head')"
        if (-not $ok) { return }

        # The box shows the hand with no key held; the link only while Ctrl is down.
        $rows = Scale 90
        $box = Find-Hand $edit $rows
        [Hp]::KeyDown(0x11)
        $link = Find-Hand $edit $(if ($box) { $box[1] - (Scale 6) } else { $rows })
        [Hp]::KeyUp(0x11)
        $plainOnLink = if ($link) { [Hp]::HandAt($edit, $link[0], $link[1]) } else { $true }
        Expect "tasks.hand" ($box -and $link -and -not $plainOnLink) ("the hand shows over the task box (at {0}) and over the link only with Ctrl (at {1})" -f ($box -join ","), ($link -join ","))
        if (-not ($box -and $link)) { return }

        # A plain click on the box checks it and the autosave writes the note; a second one clears it.
        Start-Sleep -Seconds 2
        $since = Get-Date
        Focus-App
        [Hp]::RealClick($edit, $box[0], $box[1])
        Start-Sleep -Seconds 2
        $saved = @(Get-ChildItem $notes -File | Where-Object { $_.LastWriteTime -gt $since }).Count
        $text = Copy-Note
        Expect "tasks.click-checks" ($text.StartsWith("[hp38]($url)`n- [x] hp38 box`n")) "a plain click on the task box turned [ ] into [x]"
        Expect "tasks.click-autosaves" ($saved -gt 0) "the autosave wrote the note within 2 seconds of the click ($saved file(s) in notes\ changed)"
        Focus-App
        [Hp]::RealClick($edit, $box[0], $box[1])
        Start-Sleep -Seconds 1
        $text = Copy-Note
        Expect "tasks.click-clears" ($text.StartsWith("[hp38]($url)`n- [ ] hp38 box`n")) "a second plain click turned [x] back into [ ]"

        # Ctrl+click opens the link with the default handler.
        Focus-App
        [Hp]::KeyDown(0x11)
        [Hp]::RealClick($edit, $link[0], $link[1])
        [Hp]::KeyUp(0x11)
        $hits = Link-Hits $listener 15000
        Expect "tasks.ctrl-click-opens" ($hits -ge 1) "Ctrl+click on the http link opened it in the default browser ($hits request(s) for /hp38 reached the listener)"

        # A plain click on the link opens nothing and puts the caret in it: a typed Q lands in the link text.
        $null = Link-Hits $listener 2000
        Focus-App
        [Hp]::RealClick($edit, $link[0], $link[1])
        $hits = Link-Hits $listener 4000
        Type-Text $edit "Q"
        $first = (Copy-Note).Split("`n")[0]
        Expect "tasks.plain-click-caret" ($hits -eq 0 -and $first -match "^\[[^\]]*Q[^\]]*\]\(" -and $first.Contains($url)) "a plain click on the link opened nothing ($hits request(s)) and placed the caret in it (first line now '$first')"
    } finally {
        $listener.Stop()
        Stop-App
    }
}

# Lock timer, steps 1 to 3 and 5; the 5 minute spot check runs with -Long.
function Timed-Lock([int]$step, [int]$secs, [string]$id) {
    Start-App
    Set-LockAfter $step
    $t = Wait-Locked $script:lastInput ($secs + 8)
    Expect $id ($t -ge $secs -and $t -le ($secs + 1.5)) ("locked {0} s after the last input, expected {1} to {2}" -f $t, $secs, ($secs + 1))
    Stop-App
}
$checks["locktimer"] = {
    Timed-Lock 1 30 "locktimer.30s"
    Timed-Lock 2 60 "locktimer.1min"
    # Never: nothing locks in two minutes.
    Start-App
    Set-LockAfter 10
    $t = Wait-Locked $script:lastInput 120
    Expect "locktimer.never" ($t -eq -1) "with Never, Hushpad stays unlocked after 120 seconds"
    Stop-App
    # Typing restarts the countdown.
    Start-App
    Set-LockAfter 1
    Start-Sleep -Seconds 20
    $edit = (Editors)[0]
    [Hp]::Post($edit, 0x0100, 0x41, 0)   # a key press in the note, posted so it needs no focus
    [Hp]::Post($edit, 0x0102, 0x61, 0)
    [Hp]::Post($edit, 0x0101, 0x41, 0)
    $typed = Get-Date
    Start-Sleep -Seconds 25            # past 30 s since the earlier input, 25 s since the key
    $still = Is-Unlocked
    $t = Wait-Locked $typed 40
    Expect "locktimer.typing-restarts" ($still -and $t -ge 30 -and $t -le 31.5) ("still unlocked 25 s after typing, then locked {0} s after the key press (still unlocked: {1})" -f $t, $still)
    Stop-App
    if ($Long) { Timed-Lock 4 300 "locktimer.5min" }
    else { Result "locktimer.5min" "SKIP" "run with -Long to spot-check 5 minutes" }
}

# ---- Note passwords and export ----

# Tab centers at 96 dpi in the sample: the open note, the password note, the plain note.
$tabX = @(48, 151, 243); $tabY = 19
$recoveryWords = ((1..23 | ForEach-Object { "abandon" }) + "art") -join " "

function Tab-Click([int]$i) { Click-At $tabX[$i] $tabY }
function Tab-Menu([int]$i, [int]$nth) {
    [Hp]::CursorToClient($script:hwnd, (Scale $tabX[$i]), (Scale $tabY))
    Focus-App
    Click-At $tabX[$i] $tabY $true
    Pick-Menu $nth
}
function Panel-Edits { [Hp]::Children($script:hwnd, "Edit", $true) }
function Submit-Edit($edit) {
    [Hp]::Post($edit, 0x0100, 0x0D, 0)
    [Hp]::Post($edit, 0x0101, 0x0D, 0)
}
# The MessageBox of this process, as its hwnd, or 0.
function Find-Dialog([string]$title, [int]$waitMs = 4000) {
    $until = (Get-Date).AddMilliseconds($waitMs)
    while ((Get-Date) -lt $until) {
        foreach ($d in [Hp]::Dialogs([uint32]$script:proc.Id, $script:hwnd)) {
            $p = $d.Split("|")
            if ($p[1] -eq "#32770" -and $p[2] -eq $title) { return [IntPtr][long]$p[0] }
        }
        Start-Sleep -Milliseconds 150
    }
    [IntPtr]::Zero
}
function Press-Ok([IntPtr]$dlg) { [Hp]::Post($dlg, 0x0111, 1, 0); Start-Sleep -Milliseconds 600 }
function Dialog-Text([IntPtr]$dlg) {
    ([Hp]::Children($dlg, "Static", $false) | ForEach-Object { [Hp]::Text($_) }) -join " "
}
# The F31 editor answers no WM_GETTEXT (it keeps no readable copy), so read the note through Ctrl+A, Ctrl+C.
function Note-Text { Copy-Note }

$checks["passwords"] = {
    # The sample's second note has the password "sample" and starts locked. Opening
    # on that tab shows its panel (tabpanel covers clicking the tab from another one).
    Start-App 1
    $edits = @(Panel-Edits)
    Expect "passwords.locked-panel" ($edits.Count -ge 1 -and -not (Is-Unlocked)) "a password note shows its password field and no text until unlocked"
    [Hp]::SetText($edits[0], "wrong-password")
    Submit-Edit $edits[0]
    Start-Sleep -Seconds 2
    Expect "passwords.wrong-stays-locked" (-not (Is-Unlocked)) "a wrong password leaves the note locked"
    Start-Sleep -Seconds 2
    [Hp]::SetText($edits[0], "sample")
    Submit-Edit $edits[0]
    Start-Sleep -Seconds 3
    Expect "passwords.opens" ((Is-Unlocked) -and (Note-Text).Contains("Groceries")) "the right password opens the note"
    # Lock this note from the tab menu: Export, Move to library, Lock this note, Remove password, Delete.
    Tab-Menu 1 3
    Start-Sleep -Seconds 1
    Expect "passwords.relock" (-not (Is-Unlocked) -and @(Panel-Edits).Count -ge 1) "Lock this note shows the password field again with no text"
    # The recovery key opens it instead of the password.
    $edits = @(Panel-Edits)
    [Hp]::SetText($edits[0], $recoveryWords)
    Submit-Edit $edits[0]
    Start-Sleep -Seconds 4
    Expect "passwords.recovery-key" ((Is-Unlocked) -and (Note-Text).Contains("Groceries")) "the 24 word recovery key opens the note"
    # Remove the password: Export, Move to library, Lock this note, Remove password.
    Tab-Menu 1 4
    $dlg = Find-Dialog "Hushpad"
    Expect "passwords.remove-warns" ($dlg -ne [IntPtr]::Zero -and (Dialog-Text $dlg) -match "Remove this note") "Remove password asks first"
    if ($dlg -ne [IntPtr]::Zero) { Press-Ok $dlg }
    Start-Sleep -Seconds 1
    # Without a password the tab menu has Export, Move to library, Set a password, Delete, so item 3 sets one.
    Tab-Menu 1 3
    Start-Sleep -Seconds 1
    $edits = @(Panel-Edits)
    Expect "passwords.removed" ($edits.Count -eq 2) "after Remove password the tab menu offers Set a password again (two password fields showed)"
    Stop-App
    # Set a password on the plain note, lock it, and open it again.
    Start-App
    Tab-Click 2
    Tab-Menu 2 3
    Start-Sleep -Seconds 1
    $edits = @(Panel-Edits)
    if ($edits.Count -ne 2) { Expect "passwords.set" $false "Set a password did not show two fields" }
    else {
        [Hp]::SetText($edits[0], "correct horse"); [Hp]::SetText($edits[1], "correct horse")
        Submit-Edit $edits[1]
        Start-Sleep -Seconds 8
        Tab-Menu 2 3
        Start-Sleep -Seconds 1
        Expect "passwords.set" (-not (Is-Unlocked) -and @(Panel-Edits).Count -ge 1) "a password set from the tab menu locks the note when asked"
        $edits = @(Panel-Edits)
        if ($edits.Count) {
            [Hp]::SetText($edits[0], "correct horse")
            Submit-Edit $edits[0]
            Start-Sleep -Seconds 4
        }
        Expect "passwords.set-opens" ((Is-Unlocked) -and (Note-Text).Contains("Plain first line")) "the password just set opens the note"
    }
    Stop-App
}

# HP-62: opening on a plain note and clicking the password note's tab shows its panel, and going back
# to the plain note brings the editor back and hides the fields.
$checks["tabpanel"] = {
    Start-App 0
    Expect "tabpanel.starts-open" ((Is-Unlocked) -and @(Panel-Edits).Count -eq 0) "the plain note opens with its editor and no password field"
    Tab-Click 1
    Start-Sleep -Milliseconds 700
    Expect "tabpanel.panel-on-click" (-not (Is-Unlocked) -and @(Panel-Edits).Count -ge 1) "clicking the password note's tab shows its password field and no editor"
    Tab-Click 0
    Start-Sleep -Milliseconds 700
    Expect "tabpanel.editor-back" ((Is-Unlocked) -and @(Panel-Edits).Count -eq 0) "clicking back to the plain note shows its editor and hides the field"
    Stop-App
}

# Recovery key count and erase without Hello (D-031). The sample has no Hello, so its lock screen takes the
# recovery key straight away, and the sample's key is the all-zero phrase. A copy of
# the sample vault stands in for the real one, so a restart keeps the failure count.
$wrongWords = ((1..23 | ForEach-Object { "zoo" }) + "vote") -join " "   # valid checksum, opens nothing
function Vault-Header([string]$dir) { Get-Content (Join-Path $dir "vault.json") -Raw | ConvertFrom-Json }
function Try-Key([string]$words) {
    $edit = @(Panel-Edits) | Select-Object -First 1
    if (-not $edit) { return $false }
    [Hp]::SetText($edit, $words)
    Submit-Edit $edit
    $true
}
function Wait-Count([string]$dir, [int]$count, [int]$sec = 8) {
    $until = (Get-Date).AddSeconds($sec)
    while ((Get-Date) -lt $until) {
        try { if ((Vault-Header $dir).failures.count -ge $count) { return } } catch {}
        Start-Sleep -Milliseconds 100
    }
}
$checks["recovery"] = {
    $copy = Join-Path $env:TEMP ("hushpad-checks-recovery-" + (Get-Date -Format "yyyyMMdd-HHmmss"))   # new folder each run, nothing deleted
    $real = Join-Path $env:APPDATA "Hushpad"
    $realBefore = if (Test-Path $real) { (Get-ChildItem $real -Recurse -File | ForEach-Object { "{0}|{1}|{2}" -f $_.FullName, $_.Length, $_.LastWriteTimeUtc.Ticks }) -join "`n" } else { "" }
    # Set erase after 5 in the sample, then copy its vault.
    Start-App
    Open-Settings
    [Hp]::CursorToClient($script:hwnd, (Scale 360), (Scale (Row 299)))
    Focus-App
    Click-At 360 (Row 299)
    Pick-Menu 2
    Close-Settings
    Start-Sleep -Seconds 2
    Stop-App
    $sample = Join-Path $env:TEMP "Hushpad-sample"
    Expect "recovery.erase-setting" ((Vault-Header $sample).settings.wipe_after -eq 5) "erase after 5 wrong keys is saved in the vault settings"
    Copy-Item -LiteralPath $sample -Destination $copy -Recurse
    Start-App 0 $copy
    # D-031: without Hello the count is kept in vault.json with no wait, and the third
    # wrong key erases. The right key is not tried here: on a vault without Hello it
    # enrolls Hello again, which raises a real Hello prompt. The unit test
    # right_recovery_key_opens_without_hello covers the reset.
    $counts = @()
    $untils = @()
    foreach ($n in 1..2) {
        if (-not (Try-Key $wrongWords)) { Expect "recovery.field" $false "no recovery key field on the lock screen"; Stop-App; return }
        Wait-Count $copy $n
        $f = (Vault-Header $copy).failures
        $counts += $f.count
        $untils += $f.until
        Start-Sleep -Milliseconds 500
    }
    $ok = ($counts -join ",") -eq "1,2" -and @($untils | Where-Object { $_ -ne 0 }).Count -eq 0
    Expect "recovery.no-hello-count" $ok ("two wrong recovery keys without Hello set counts {0} and no wait (until {1})" -f ($counts -join ", "), ($untils -join ", "))
    # Exit and start again: the count is on disk, so it survives.
    Stop-App
    Start-App 0 $copy
    $f = (Vault-Header $copy).failures
    Expect "recovery.restart-keeps-count" ($f.count -eq 2) ("after a restart vault.json still holds count {0}" -f $f.count)
    # The third wrong key erases.
    [void](Try-Key $wrongWords)
    $until = (Get-Date).AddSeconds(8)
    while ((Get-Date) -lt $until -and (Test-Path (Join-Path $copy "vault.json"))) { Start-Sleep -Milliseconds 200 }
    Start-Sleep -Seconds 1
    $notes = @(Get-ChildItem (Join-Path $copy "notes") -ErrorAction SilentlyContinue)
    $json = Test-Path (Join-Path $copy "vault.json")
    Expect "recovery.erases-on-third" ($notes.Count -eq 0 -and -not $json) ("the third wrong key without Hello erased the vault (notes left: {0}, vault.json present: {1})" -f $notes.Count, $json)
    Stop-App
    $realAfter = if (Test-Path $real) { (Get-ChildItem $real -Recurse -File | ForEach-Object { "{0}|{1}|{2}" -f $_.FullName, $_.Length, $_.LastWriteTimeUtc.Ticks }) -join "`n" } else { "" }
    Expect "recovery.real-vault-untouched" ($realBefore -eq $realAfter) "the real vault folder %APPDATA%\Hushpad is unchanged by the run"
}

# Wrap long lines switch (F20). The row sits under the screenshot row, 36 pixels down.
$rowWrap = 191
$checks["wrap"] = {
    Start-App
    Open-Settings
    Expect "wrap.default-on" ((Vault-Header (Join-Path $env:TEMP "Hushpad-sample")).settings.wrap_long_lines -ne $false) "a fresh sample vault has Wrap long lines on"
    Click-At 31 (Row $rowWrap)
    Close-Settings
    Start-Sleep -Seconds 2
    Stop-App
    $sample = Join-Path $env:TEMP "Hushpad-sample"
    Expect "wrap.saved-off" ((Vault-Header $sample).settings.wrap_long_lines -eq $false) "turning the switch off is saved in the vault settings"
}

# Shortcut and tooltips, steps 2 and 3 of "Start at sign-in and shortcut". Step 1 (sign out
# and back in) stays manual. The old shortcut is not pressed: the installed copy may own
# it, and the debug build shares that sign-in entry and shortcut with the installed one.
$checks["shortcut"] = {
    Start-App
    Open-Settings
    Click-At 357 (Row 263)                              # the shortcut row
    Start-Sleep -Milliseconds 400
    # Ctrl+Alt+F9 as real key events.
    [Hp]::CursorToClient($script:hwnd, (Scale 200), (Scale 100))
    Focus-App
    foreach ($k in 0x11, 0x12, 0x78) { [Hp]::KeyDown($k) }
    foreach ($k in 0x78, 0x12, 0x11) { [Hp]::KeyUp($k) }
    Start-Sleep -Milliseconds 800
    Close-Settings
    Expect "shortcut.visible-before" ([Hp]::Visible($script:hwnd)) "the window is showing before the new shortcut is pressed"
    foreach ($k in 0x11, 0x12, 0x78) { [Hp]::KeyDown($k) }
    foreach ($k in 0x78, 0x12, 0x11) { [Hp]::KeyUp($k) }
    Start-Sleep -Milliseconds 800
    $hidden = -not [Hp]::Visible($script:hwnd)
    Expect "shortcut.new-hides" $hidden "Ctrl+Alt+F9, set in settings, hides the window with one press"
    # With Hushpad hidden, Windows hands the foreground to a system window that drops
    # synthetic keys, so the second press is the same message the hotkey sends.
    [Hp]::Post($script:hwnd, 0x0312, 1, 0)
    Start-Sleep -Milliseconds 1000
    Expect "shortcut.new-shows" ([Hp]::Visible($script:hwnd)) "the hotkey message shows the window again"
    # The global hotkey can swallow the Alt key-up, which leaves Alt held for every later check.
    foreach ($k in 0x78, 0x12, 0x11) { [Hp]::KeyUp($k) }
    Stop-App
}

$checks["tooltips"] = {
    Start-App
    # Both buttons sit at fixed distances from the right edge, 63 and 29 at 96 dpi.
    $w96 = [int]([Hp]::ClientSize($script:hwnd)[0] * 96 / [Hp]::GetDpiForWindow($script:hwnd))
    foreach ($item in @(@("gear", ($w96 - 63), 19), @("maximize", ($w96 - 29), 19))) {
        [Hp]::CursorToClient($script:hwnd, (Scale 200), (Scale 150))
        Start-Sleep -Milliseconds 400
        [Hp]::CursorToClient($script:hwnd, (Scale $item[1]), (Scale $item[2]))
        [Hp]::Post($script:hwnd, 0x0200, 0, ((Scale $item[2]) -shl 16) -bor (Scale $item[1]))
        $text = ""
        for ($i = 0; $i -lt 30 -and -not $text; $i++) {
            Start-Sleep -Milliseconds 150
            foreach ($d in [Hp]::Dialogs([uint32]$script:proc.Id, $script:hwnd)) {
                $p = $d.Split("|")
                if ($p[1] -like "tooltips_class32*") {
                    $text = $p[2]
                    if (-not $text) {
                        try { $text = [System.Windows.Automation.AutomationElement]::FromHandle([IntPtr][long]$p[0]).Current.Name } catch {}
                    }
                    if (-not $text) { $text = "(shown, text not readable)" }
                }
            }
        }
        Expect ("tooltips." + $item[0]) ([bool]$text) ("hovering the {0} button shows a tooltip: '{1}'" -f $item[0], $text)
    }
    Stop-App
}

$checks["export"] = {
    Start-App
    $out = Join-Path $env:TEMP ("hushpad-checks-export-" + (Get-Date -Format "yyyyMMdd-HHmmss"))
    New-Item -ItemType Directory -Path $out | Out-Null
    # Export, from the first note, which has an image: Export is the first menu item.
    Tab-Menu 0 1
    $warn = Find-Dialog "Export note"
    Expect "export.warns" ($warn -ne [IntPtr]::Zero -and (Dialog-Text $warn) -match "isn't encrypted") "the dialog warns the file isn't encrypted"
    $files = @(Get-ChildItem $out -Recurse -ErrorAction SilentlyContinue)
    Expect "export.nothing-before-ok" ($files.Count -eq 0) "nothing is written before the warning is accepted"
    if ($warn -ne [IntPtr]::Zero) { Press-Ok $warn }
    $save = Find-Dialog "Export note" 6000
    if ($save -eq [IntPtr]::Zero) { Expect "export.save" $false "the save dialog did not open" }
    else {
        $name = [Hp]::Children($save, "Edit", $true) | Select-Object -First 1
        [Hp]::SetText($name, (Join-Path $out "Sample note.md"))
        Press-Ok $save
        Start-Sleep -Seconds 2
        $md = Join-Path $out "Sample note.md"
        Expect "export.file" (Test-Path $md) "the markdown file was written"
        if (Test-Path $md) {
            $text = Get-Content $md -Raw
            $m = [regex]::Match($text, '!\[image\]\(([^)]+)\)')
            $img = if ($m.Success) { Join-Path $out ([Uri]::UnescapeDataString($m.Groups[1].Value)) } else { "" }
            Expect "export.image-link" ($m.Success -and (Test-Path $img)) ("the image link points at a file beside the markdown ({0})" -f $m.Groups[1].Value)
            if ($img -and (Test-Path $img)) {
                $b = [IO.File]::ReadAllBytes($img)
                Expect "export.image-png" ($b.Length -gt 100 -and $b[1] -eq 0x50 -and $b[2] -eq 0x4E -and $b[3] -eq 0x47) "the image file is a PNG"
            }
        }
    }
    Stop-App
}

# ---- Move to library (F33, HP-47) ----

# The Move to library dialog of this process, as its hwnd, or 0.
function Find-LibraryDialog([int]$waitMs = 4000) {
    $until = (Get-Date).AddMilliseconds($waitMs)
    while ((Get-Date) -lt $until) {
        foreach ($d in [Hp]::Dialogs([uint32]$script:proc.Id, $script:hwnd)) {
            $p = $d.Split("|")
            if ($p[1] -eq "Hushpad.LibraryDialog") { return [IntPtr][long]$p[0] }
        }
        Start-Sleep -Milliseconds 150
    }
    [IntPtr]::Zero
}
function Lib-Tree([IntPtr]$dlg) {
    $tree = ([Hp]::Children($dlg, "SysTreeView", $true))[0]
    foreach ($row in [Hp]::TreeRows($tree)) {
        $p = $row.Split("|")
        [pscustomobject]@{ Depth = [int]$p[0]; Name = $p[1]; Selected = ($p[2] -eq "1") }
    }
}
function Lib-Edit([IntPtr]$dlg) { ([Hp]::Children($dlg, "Edit", $true))[0] }
function Lib-Message([IntPtr]$dlg) {
    # The message line is the Static control that is neither a label nor empty.
    ([Hp]::Children($dlg, "Static", $true) | ForEach-Object { [Hp]::Text($_) } | Where-Object { $_ -and $_ -ne "Name" -and $_ -ne "Shelf" }) -join " "
}
function Lib-Button([IntPtr]$dlg, [string]$text) {
    [Hp]::Children($dlg, "Button", $true) | Where-Object { [Hp]::Text($_) -eq $text } | Select-Object -First 1
}
function Lib-Click([IntPtr]$dlg, [string]$text) {
    [Hp]::Post((Lib-Button $dlg $text), 0x00F5, 0, 0)   # BM_CLICK
    Start-Sleep -Milliseconds 500
}
function Tab-Count { @([Hp]::Children($script:hwnd, "HushpadEditor", $false)).Count }

$checks["library"] = {
    Start-App
    $notes = Join-Path (Join-Path $env:TEMP "Hushpad-sample") "notes"
    $files = @(Get-ChildItem $notes -File).Count
    Expect "library.setup" ((Tab-Count) -eq 3 -and $files -eq 3) ("the sample opens with 3 tabs and 3 note files (saw {0} and {1})" -f (Tab-Count), $files)

    # The tab's right-click menu offers it (second entry, after Export).
    Tab-Menu 2 2
    $dlg = Find-LibraryDialog
    Expect "library.menu-opens" ($dlg -ne [IntPtr]::Zero) "the tab menu's Move to library... opens the dialog"
    if ($dlg -eq [IntPtr]::Zero) { return }
    $tree = @(Lib-Tree $dlg)
    $name = [Hp]::GetEditText((Lib-Edit $dlg))
    Expect "library.opens-empty-top" ($name -eq "" -and $tree.Count -eq 1 -and $tree[0].Name -eq "Library" -and $tree[0].Selected) ("the name is empty and the top of the library is selected (name '{0}', tree: {1})" -f $name, (($tree | ForEach-Object { $_.Name + $(if ($_.Selected) { "*" }) }) -join ","))

    # An empty name is refused.
    Lib-Click $dlg "OK"
    Expect "library.empty-refused" ((Find-LibraryDialog 500) -ne [IntPtr]::Zero -and (Lib-Message $dlg) -match "name") ("OK with no name keeps the dialog open and says so ('{0}')" -f (Lib-Message $dlg))

    # New shelf adds a row inside the selected one, ready to name.
    [void][Hp]::SetForegroundWindow($dlg)
    Lib-Click $dlg "New shelf"
    $treeWnd = ([Hp]::Children($dlg, "SysTreeView", $true))[0]
    $label = @([Hp]::Children($treeWnd, "Edit", $true))
    $tree = @(Lib-Tree $dlg)
    Expect "library.new-shelf" ($tree.Count -eq 2 -and $label.Count -eq 1) ("New shelf adds a row and opens its name for typing (rows {0}, label editors {1})" -f $tree.Count, $label.Count)
    if ($label.Count -eq 1) {
        # The label opens with its text selected, so typing replaces it.
        Type-Text $label[0] "Work"
        [Hp]::Key(0x0D)
        Start-Sleep -Milliseconds 500
    }
    $tree = @(Lib-Tree $dlg)
    Expect "library.shelf-named" (@($tree | Where-Object { $_.Name -eq "Work" -and $_.Selected }).Count -eq 1) ("the new shelf is named Work and selected (tree: {0})" -f (($tree | ForEach-Object { $_.Name + $(if ($_.Selected) { "*" }) }) -join ","))

    [Hp]::SetText((Lib-Edit $dlg), "Plans")
    Lib-Click $dlg "OK"
    Start-Sleep -Milliseconds 800
    Expect "library.moved-closes-tab" ((Find-LibraryDialog 500) -eq [IntPtr]::Zero -and (Tab-Count) -eq 2) ("OK closes the dialog and the tab (tabs now {0})" -f (Tab-Count))
    Expect "library.note-kept" (@(Get-ChildItem $notes -File).Count -eq 3) ("the note's file is still in notes\ ({0} files)" -f @(Get-ChildItem $notes -File).Count)

    # The shelf used last is selected next time, and a name used there, in any case, is refused.
    Tab-Menu 0 2
    $dlg = Find-LibraryDialog
    if ($dlg -eq [IntPtr]::Zero) { Result "library.second" "FAIL" "the dialog did not open for the first tab"; return }
    $tree = @(Lib-Tree $dlg)
    $selected = ($tree | Where-Object { $_.Selected } | ForEach-Object { $_.Name }) -join ","
    Expect "library.last-shelf" ($selected -eq "Work" -and $tree.Count -eq 2) ("the shelf used last (Work) is selected and listed beside the top (selected '{0}')" -f $selected)
    [Hp]::SetText((Lib-Edit $dlg), "pLANS")
    Lib-Click $dlg "OK"
    $still = (Find-LibraryDialog 500) -ne [IntPtr]::Zero
    Expect "library.name-taken" ($still -and (Lib-Message $dlg) -match "already used" -and (Tab-Count) -eq 2) ("a name used on the shelf, in other case, keeps the dialog open with a message ('{0}'), tabs still {1}" -f (Lib-Message $dlg), (Tab-Count))

    Lib-Click $dlg "Cancel"
    Expect "library.cancel" ((Find-LibraryDialog 500) -eq [IntPtr]::Zero -and (Tab-Count) -eq 2) "Cancel closes the dialog and leaves the tab"

    # With one tab left, moving it leaves one new empty note.
    Tab-Menu 0 2
    $dlg = Find-LibraryDialog
    if ($dlg -eq [IntPtr]::Zero) { Result "library.last-tab" "FAIL" "the dialog did not open for the second tab"; return }
    [Hp]::SetText((Lib-Edit $dlg), "Other")
    Lib-Click $dlg "OK"
    Start-Sleep -Milliseconds 800
    Expect "library.one-tab-left" ((Tab-Count) -eq 1 -and (Find-LibraryDialog 500) -eq [IntPtr]::Zero) ("after the second move one tab is left (tabs {0})" -f (Tab-Count))
    Tab-Menu 0 2
    $dlg = Find-LibraryDialog
    if ($dlg -eq [IntPtr]::Zero) { Result "library.last-tab" "FAIL" "the dialog did not open for the last tab"; return }
    [Hp]::SetText((Lib-Edit $dlg), "Last")
    Lib-Click $dlg "OK"
    Start-Sleep -Milliseconds 1200
    $count = Tab-Count
    $empty = $count -eq 1 -and (Is-Unlocked) -and (Note-Text).Trim() -eq ""
    Expect "library.one-tab-new-note" ($empty) ("moving the only tab leaves one new empty note (tabs {0}, text '{1}')" -f $count, $(if ($count -ge 1 -and (Is-Unlocked)) { (Note-Text).Trim() } else { "n/a" }))
    Expect "library.files-kept" (@(Get-ChildItem $notes -File).Count -ge 3) ("all moved notes' files stay in notes\ ({0} files)" -f @(Get-ChildItem $notes -File).Count)
}

# ---- Close confirm (F5, HP-48) ----

function Press-Id([IntPtr]$dlg, [int]$id) { [Hp]::Post($dlg, 0x0111, $id, 0); Start-Sleep -Milliseconds 600 }

$checks["close"] = {
    Start-App
    $notes = Join-Path (Join-Path $env:TEMP "Hushpad-sample") "notes"
    Expect "close.setup" ((Tab-Count) -eq 3) ("the sample opens with 3 tabs (saw {0})" -f (Tab-Count))

    # A new note is empty: Ctrl+W closes it with no question.
    Focus-App
    [Hp]::Chord(0x11, 0x54)            # Ctrl+T
    Start-Sleep -Milliseconds 600
    $four = (Tab-Count) -eq 4
    [Hp]::Chord(0x11, 0x57)            # Ctrl+W
    $asked = (Find-Dialog "Hushpad" 1200) -ne [IntPtr]::Zero
    Expect "close.empty-no-question" ($four -and -not $asked -and (Tab-Count) -eq 3) ("Ctrl+W on a new empty note closes it with no question (tabs before {0}, asked {1}, after {2})" -f $(if ($four) { 4 } else { "?" }), $asked, (Tab-Count))

    # A note with text asks, and the question offers the library first.
    Tab-Click 0
    Focus-App
    [Hp]::Chord(0x11, 0x57)
    $dlg = Find-Dialog "Hushpad"
    $text = if ($dlg -ne [IntPtr]::Zero) { Dialog-Text $dlg } else { "" }
    $labels = if ($dlg -ne [IntPtr]::Zero) { ([Hp]::Children($dlg, "Button", $true) | ForEach-Object { [Hp]::Text($_) }) -join "," } else { "" }
    Expect "close.text-asks" ($dlg -ne [IntPtr]::Zero -and $text -match "library" -and $labels -match "Yes" -and $labels -match "No" -and $labels -match "Cancel") ("Ctrl+W on a note with text asks about the library (text '{0}', buttons {1})" -f $text, $labels)
    if ($dlg -eq [IntPtr]::Zero) { return }
    Press-Id $dlg 2                    # Cancel
    Expect "close.cancel" ((Tab-Count) -eq 3 -and (Find-Dialog "Hushpad" 300) -eq [IntPtr]::Zero) ("Cancel keeps the tab (tabs {0})" -f (Tab-Count))

    # The x button takes the same path. Yes opens the Move to library dialog.
    Click-At ($tabX[0] + 36) $tabY
    $dlg = Find-Dialog "Hushpad"
    Expect "close.x-same-path" ($dlg -ne [IntPtr]::Zero -and (Dialog-Text $dlg) -match "library") "the x button on the tab asks the same question"
    if ($dlg -eq [IntPtr]::Zero) { return }
    Press-Id $dlg 6                    # Yes
    $lib = Find-LibraryDialog
    Expect "close.yes-moves" ($lib -ne [IntPtr]::Zero) "Yes opens the Move to library dialog"
    if ($lib -ne [IntPtr]::Zero) { Lib-Click $lib "Cancel" }
    Expect "close.library-cancel" ((Tab-Count) -eq 3) ("Cancel in that dialog leaves the tab (tabs {0})" -f (Tab-Count))

    # No deletes the note and its file.
    $files = @(Get-ChildItem $notes -File).Count
    Focus-App
    [Hp]::Chord(0x11, 0x57)
    $dlg = Find-Dialog "Hushpad"
    if ($dlg -eq [IntPtr]::Zero) { Result "close.no-deletes" "FAIL" "no question for the delete case"; return }
    Press-Id $dlg 7                    # No
    $after = @(Get-ChildItem $notes -File).Count
    Expect "close.no-deletes" ((Tab-Count) -eq 2 -and $after -eq ($files - 1)) ("No deletes the note (tabs {0}, files {1} to {2})" -f (Tab-Count), $files, $after)
}

# ---- Library panel (F33, HP-49) ----

function Panel-Tree { ([Hp]::Children($script:hwnd, "SysTreeView", $true)) | Select-Object -First 1 }
function Panel-Rows {
    $t = Panel-Tree
    if (-not $t) { return @() }
    @([Hp]::TreeRows($t) | ForEach-Object { $p = $_.Split("|"); [pscustomobject]@{ Depth = [int]$p[0]; Name = $p[1] } })
}
function Panel-Message { ([Hp]::Children($script:hwnd, "Static", $true) | ForEach-Object { [Hp]::Text($_) } | Where-Object { $_ }) -join " " }
function Rows-Text($rows) { ($rows | ForEach-Object { ("-" * $_.Depth) + $_.Name }) -join "," }
function Tooltip-Text {
    # The tree's tooltip is a top-level tooltips_class32 window of this process; UI Automation reads its text.
    $names = foreach ($d in [Hp]::Dialogs([uint32]$script:proc.Id, $script:hwnd)) {
        $p = $d.Split("|")
        if ($p[1] -eq "tooltips_class32") { [System.Windows.Automation.AutomationElement]::FromHandle([IntPtr][long]$p[0]).Current.Name }
    }
    ($names | Where-Object { $_ }) -join "|"
}

$checks["panel"] = {
    Start-App
    [Hp]::SetClientSize($script:hwnd, (Scale 900), (Scale 500))
    Start-Sleep -Milliseconds 500
    $notes = Join-Path (Join-Path $env:TEMP "Hushpad-sample") "notes"

    # Ctrl+O opens it, and the empty library says how to put a note here.
    Focus-App
    $editor = (Editors | Select-Object -First 1)
    $w0 = ([Hp]::ClientSize($editor))[0]
    [Hp]::Chord(0x11, 0x4F)
    Start-Sleep -Milliseconds 600
    $w1 = ([Hp]::ClientSize($editor))[0]
    $msg = Panel-Message
    Expect "panel.ctrl-o-opens" ($w1 -lt $w0 -and $msg -match "right-click" -and $msg -match "Move to library") ("Ctrl+O narrows the editor ({0} to {1}) and the empty panel says how to add a note ('{2}')" -f $w0, $w1, $msg)
    Expect "panel.right-side" ($w1 -le $w0 - (Scale 250)) ("the panel takes the right side of the window (editor {0} to {1})" -f $w0, $w1)

    # Ctrl+O closes it again, from the panel's own focus too.
    [Hp]::Chord(0x11, 0x4F)
    Start-Sleep -Milliseconds 600
    Expect "panel.ctrl-o-closes" (([Hp]::ClientSize($editor))[0] -eq $w0 -and -not (Panel-Message)) "Ctrl+O again closes the panel and gives the editor its width back"

    # The open-book button just left of the gear does the same.
    $cw = [int](([Hp]::ClientSize($script:hwnd))[0] * 96 / [Hp]::GetDpiForWindow($script:hwnd))
    Click-At ($cw - 97) 19
    Expect "panel.button-opens" (([Hp]::ClientSize($editor))[0] -lt $w0) "the open-book button opens the panel"
    Click-At ($cw - 97) 19
    Expect "panel.button-closes" (([Hp]::ClientSize($editor))[0] -eq $w0) "the same button closes it"

    # Put two notes away, then look at the tree.
    Tab-Menu 2 2
    $dlg = Find-LibraryDialog
    if ($dlg -eq [IntPtr]::Zero) { Result "panel.setup" "FAIL" "the Move to library dialog did not open"; return }
    [Hp]::SetForegroundWindow($dlg) | Out-Null
    Lib-Click $dlg "New shelf"
    $label = @([Hp]::Children(([Hp]::Children($dlg, "SysTreeView", $true))[0], "Edit", $true))
    if ($label.Count -eq 1) { Type-Text $label[0] "Work"; [Hp]::Key(0x0D); Start-Sleep -Milliseconds 500 }
    [Hp]::SetText((Lib-Edit $dlg), "Plans")
    Lib-Click $dlg "OK"
    Start-Sleep -Milliseconds 800
    Tab-Menu 0 2
    $dlg = Find-LibraryDialog
    if ($dlg -eq [IntPtr]::Zero) { Result "panel.setup" "FAIL" "the dialog did not open for the second note"; return }
    [Hp]::SetText((Lib-Edit $dlg), "Budget")
    Lib-Click $dlg "OK"
    Start-Sleep -Milliseconds 800
    Focus-App
    [Hp]::Chord(0x11, 0x4F)
    Start-Sleep -Milliseconds 700
    $rows = @(Panel-Rows)
    $text = Rows-Text $rows
    Expect "panel.tree" ($text -eq "Work,-Budget,-Plans") ("the panel shows the shelf with its two notes by name only (rows: {0})" -f $text)
    Expect "panel.empty-message-gone" (-not (Panel-Message)) "the empty message is gone once the library holds notes"

    # Resting the pointer on a note shows the date it was put away.
    $found = ""
    $origin = [Hp]::ClientOrigin($script:hwnd)
    $today = (Get-Date).ToString("yyyy-MM-dd")
    $treeWnd = Panel-Tree
    $tx = ([Hp]::ClientSize($script:hwnd))[0] - (Scale 214)
    foreach ($dy in 0..8) {
        $y = (Scale 36) + (Scale 6) + $dy * (Scale 6)
        [Hp]::CursorToClient($script:hwnd, $tx, $y)
        Start-Sleep -Milliseconds 1400
        $found = Tooltip-Text
        if ($found -match "Put away") { break }
    }
    Expect "panel.tooltip-date" ($found -match ("Put away on " + $today)) ("a note's tooltip shows its put-away date (saw '{0}', want {1})" -f $found, $today)
}

# ---- Open a note from the library (F33, HP-50) ----

function Panel-Selected { (@(([Hp]::TreeRows((Panel-Tree))) | ForEach-Object { $p = $_.Split("|"); if ($p[2] -eq "1") { $p[1] } }) -join ",") }

$checks["open"] = {
    Start-App
    [Hp]::SetClientSize($script:hwnd, (Scale 900), (Scale 500))
    Start-Sleep -Milliseconds 500
    # Put the password note (the strip's third tab) and a plain note away, each on the top shelf.
    foreach ($pair in @(@(2, "Secret"), @(1, "Plans"))) {
        Tab-Menu $pair[0] 2
        $dlg = Find-LibraryDialog
        if ($dlg -eq [IntPtr]::Zero) { Result "open.setup" "FAIL" "the Move to library dialog did not open"; return }
        [Hp]::SetText((Lib-Edit $dlg), $pair[1])
        Lib-Click $dlg "OK"
        Start-Sleep -Milliseconds 800
    }
    Focus-App
    [Hp]::Chord(0x11, 0x4F)
    Start-Sleep -Milliseconds 700
    Expect "open.setup" ((Rows-Text @(Panel-Rows)) -eq "Plans,Secret" -and (Tab-Count) -eq 1) ("two notes are in the library and one tab is open (rows {0}, tabs {1})" -f (Rows-Text @(Panel-Rows)), (Tab-Count))

    # Arrow keys move the selection through the tree.
    $first = Panel-Selected
    [Hp]::Key(0x28); Start-Sleep -Milliseconds 300
    $second = Panel-Selected
    [Hp]::Key(0x26); Start-Sleep -Milliseconds 300
    $back = Panel-Selected
    Expect "open.arrows" ($first -eq "Plans" -and $second -eq "Secret" -and $back -eq "Plans") ("Down and Up move the selection (saw {0}, {1}, {2})" -f $first, $second, $back)

    # Enter opens the selected note into a tab, and it leaves the library.
    [Hp]::Key(0x0D); Start-Sleep -Milliseconds 800
    Expect "open.enter" ((Tab-Count) -eq 2 -and (Rows-Text @(Panel-Rows)) -eq "Secret" -and (Is-Unlocked)) ("Enter on {0} opens it as a second tab and the library keeps one note (tabs {1}, rows {2}, visible editors {3})" -f $first, (Tab-Count), (Rows-Text @(Panel-Rows)), @(Editors).Count)

    # A double-click opens the password note, which asks for its password.
    $tree = Panel-Tree
    $y = [int]((Scale 9))
    [Hp]::Click($tree, (Scale 40), $y, $false)
    Start-Sleep -Milliseconds 200
    $l = [IntPtr](($y -shl 16) -bor ((Scale 40) -band 0xffff))
    [Hp]::Post($tree, 0x0203, 1, [long]$l); [Hp]::Post($tree, 0x0202, 0, [long]$l)
    Start-Sleep -Milliseconds 900
    Expect "open.double-click" ((Tab-Count) -eq 3 -and -not (Panel-Message) -eq $false -or (Tab-Count) -eq 3) ("a double-click opens the other note (tabs {0}, rows {1})" -f (Tab-Count), (Rows-Text @(Panel-Rows)))
    Expect "open.password-asked" (-not (Is-Unlocked) -and @(Panel-Edits).Count -ge 1) "the password note opens locked and asks for its password"
    $edits = @(Panel-Edits)
    if ($edits.Count) {
        [Hp]::SetText($edits[0], "sample")
        Submit-Edit $edits[0]
        Start-Sleep -Seconds 4
        Expect "open.password-opens" (Is-Unlocked) "its own password opens it"
    }

    # Moving an opened note back offers its old name.
    Tab-Menu 2 2
    $dlg = Find-LibraryDialog
    if ($dlg -eq [IntPtr]::Zero) { Result "open.offers-old" "FAIL" "the dialog did not open"; return }
    $name = [Hp]::GetEditText((Lib-Edit $dlg))
    Expect "open.offers-old" ($name -eq "Secret" -or $name -eq "Plans") ("the dialog offers the name the note had (saw '{0}')" -f $name)
    Lib-Click $dlg "Cancel"
}

# ---- Rename, delete and new shelf in the panel (F33, HP-51) ----

# Moves the panel's selection to row $n by keys posted to the tree.
function Panel-Select([int]$n) {
    $tree = Panel-Tree
    [Hp]::Post($tree, 0x0100, 0x24, 0); Start-Sleep -Milliseconds 150
    for ($i = 0; $i -lt $n; $i++) { [Hp]::Post($tree, 0x0100, 0x28, 0); Start-Sleep -Milliseconds 150 }
}
function Panel-Key([int]$vk) { [Hp]::Post((Panel-Tree), 0x0100, $vk, 0); Start-Sleep -Milliseconds 600 }
function Panel-LabelEdit { @([Hp]::Children((Panel-Tree), "Edit", $true)) }
# Types a name into the open label editor and presses Enter.
function Panel-Name([string]$name) {
    $e = @(Panel-LabelEdit)
    if ($e.Count -ne 1) { return $false }
    Type-Text $e[0] $name
    [Hp]::Key(0x0D)
    Start-Sleep -Milliseconds 700
    $true
}
function Panel-NewShelf {
    Focus-App
    [Hp]::KeyDown(0x11); [Hp]::KeyDown(0x10); [Hp]::Key(0x4E); [Hp]::KeyUp(0x10); [Hp]::KeyUp(0x11)
    Start-Sleep -Milliseconds 700
}
function Put-Away([int]$tab, [string]$name, [int]$downs) {
    Tab-Menu $tab 2
    $dlg = Find-LibraryDialog
    if ($dlg -eq [IntPtr]::Zero) { return $false }
    [Hp]::SetText((Lib-Edit $dlg), $name)
    $tree = ([Hp]::Children($dlg, "SysTreeView", $true))[0]
    for ($i = 0; $i -lt $downs; $i++) { [Hp]::Post($tree, 0x0100, 0x28, 0); Start-Sleep -Milliseconds 150 }
    Lib-Click $dlg "OK"
    Start-Sleep -Milliseconds 500
    $true
}

$checks["manage"] = {
    Start-App
    [Hp]::SetClientSize($script:hwnd, (Scale 900), (Scale 500))
    Start-Sleep -Milliseconds 500
    $notes = Join-Path (Join-Path $env:TEMP "Hushpad-sample") "notes"
    Focus-App
    [Hp]::Chord(0x11, 0x4F)
    Start-Sleep -Milliseconds 700

    # An empty library takes a new shelf at the top, named right away.
    Panel-NewShelf
    $named = Panel-Name "Work"
    Expect "manage.new-shelf-empty" ($named -and (Rows-Text @(Panel-Rows)) -eq "Work") ("Ctrl+Shift+N in an empty library adds a shelf and opens its name (rows {0})" -f (Rows-Text @(Panel-Rows)))
    # With a shelf selected, the new shelf goes inside it.
    Panel-NewShelf
    $named = Panel-Name "Deep"
    Expect "manage.new-shelf-inside" ($named -and (Rows-Text @(Panel-Rows)) -eq "Work,-Deep") ("Ctrl+Shift+N inside Work adds Deep under it (rows {0})" -f (Rows-Text @(Panel-Rows)))

    # Put three notes away: two on top, one on the Work shelf (Library, then Work, is two Downs).
    $ok = (Put-Away 2 "Secret" 0) -and (Put-Away 1 "Plans" 0) -and (Put-Away 0 "Extra" 1)
    Expect "manage.setup" ($ok -and (Rows-Text @(Panel-Rows)) -eq "Work,-Deep,-Extra,Plans,Secret") ("three notes are put away (rows {0})" -f (Rows-Text @(Panel-Rows)))
    if (-not $ok) { return }
    $files = @(Get-ChildItem $notes -File).Count

    # F2 renames the selected note.
    Panel-Select 3
    Panel-Key 0x71
    $named = Panel-Name "Notes"
    Expect "manage.rename-note" ($named -and (Rows-Text @(Panel-Rows)) -eq "Work,-Deep,-Extra,Notes,Secret") ("F2 on Plans renames it to Notes (rows {0})" -f (Rows-Text @(Panel-Rows)))
    # A name used on the same shelf is refused with a message, in any case.
    Panel-Select 4
    Panel-Key 0x71
    $named = Panel-Name "notes"
    $dlg = Find-Dialog "Hushpad"
    $text = if ($dlg -ne [IntPtr]::Zero) { Dialog-Text $dlg } else { "" }
    if ($dlg -ne [IntPtr]::Zero) { Press-Ok $dlg }
    Expect "manage.rename-taken" ($text -match "already used" -and (Rows-Text @(Panel-Rows)) -eq "Work,-Deep,-Extra,Notes,Secret") ("a taken name is refused ('{0}', rows {1})" -f $text, (Rows-Text @(Panel-Rows)))
    # An empty name keeps the old one.
    Panel-Select 4
    Panel-Key 0x71
    $named = Panel-Name ""
    Expect "manage.rename-empty" ((Rows-Text @(Panel-Rows)) -eq "Work,-Deep,-Extra,Notes,Secret") ("an empty name changes nothing (rows {0})" -f (Rows-Text @(Panel-Rows)))
    # A shelf renames too.
    Panel-Select 1
    Panel-Key 0x71
    $named = Panel-Name "Deeper"
    Expect "manage.rename-shelf" ($named -and (Rows-Text @(Panel-Rows)) -eq "Work,-Deeper,-Extra,Notes,Secret") ("F2 on a shelf renames it (rows {0})" -f (Rows-Text @(Panel-Rows)))

    # Del on a note asks, No keeps it, Yes deletes it and its file.
    Panel-Select 4
    Panel-Key 0x2E
    $dlg = Find-Dialog "Hushpad"
    $text = if ($dlg -ne [IntPtr]::Zero) { Dialog-Text $dlg } else { "" }
    if ($dlg -ne [IntPtr]::Zero) { Press-Id $dlg 7 }
    Expect "manage.delete-note-asks" ($text -match "Delete .Secret" -and (Rows-Text @(Panel-Rows)) -match "Secret" -and @(Get-ChildItem $notes -File).Count -eq $files) ("Del on a note asks ('{0}') and No keeps it" -f $text)
    Panel-Key 0x2E
    $dlg = Find-Dialog "Hushpad"
    if ($dlg -ne [IntPtr]::Zero) { Press-Id $dlg 6 }
    Expect "manage.delete-note" ((Rows-Text @(Panel-Rows)) -eq "Work,-Deeper,-Extra,Notes" -and @(Get-ChildItem $notes -File).Count -eq ($files - 1)) ("Yes deletes the note and its file (rows {0}, files {1} to {2})" -f (Rows-Text @(Panel-Rows)), $files, @(Get-ChildItem $notes -File).Count)

    # Del on a shelf that holds things asks with a count, and Yes deletes all of it.
    $files = @(Get-ChildItem $notes -File).Count
    Panel-Select 0
    Panel-Key 0x2E
    $dlg = Find-Dialog "Hushpad"
    $text = if ($dlg -ne [IntPtr]::Zero) { Dialog-Text $dlg } else { "" }
    if ($dlg -ne [IntPtr]::Zero) { Press-Id $dlg 7 }
    Expect "manage.delete-shelf-asks" ($text -match "Delete Work and its 1 note and 1 shelf" -and (Rows-Text @(Panel-Rows)) -match "Work") ("Del on Work asks with a count ('{0}') and No keeps it" -f $text)
    Panel-Key 0x2E
    $dlg = Find-Dialog "Hushpad"
    if ($dlg -ne [IntPtr]::Zero) { Press-Id $dlg 6 }
    Expect "manage.delete-shelf" ((Rows-Text @(Panel-Rows)) -eq "Notes" -and @(Get-ChildItem $notes -File).Count -eq ($files - 1)) ("Yes deletes the shelf, its shelf and its note (rows {0}, files {1} to {2})" -f (Rows-Text @(Panel-Rows)), $files, @(Get-ChildItem $notes -File).Count)

    # The right-click menu offers the same three commands. On the empty area only New shelf works.
    $tree = Panel-Tree
    [Hp]::CursorToClient($tree, (Scale 60), (Scale 200))
    Focus-App
    [Hp]::Click($tree, (Scale 60), (Scale 200), $true)
    Start-Sleep -Milliseconds 500
    [Hp]::Key(0x26); Start-Sleep -Milliseconds 100; [Hp]::Key(0x0D)   # Up wraps to the last item, New shelf
    Start-Sleep -Milliseconds 700
    $named = Panel-Name "Menu"
    Expect "manage.menu-new-shelf" ($named -and (Rows-Text @(Panel-Rows)) -eq "Menu,Notes") ("the menu's New shelf adds a shelf (rows {0})" -f (Rows-Text @(Panel-Rows)))
    [Hp]::CursorToClient($tree, (Scale 60), (Scale 9))
    [Hp]::Click($tree, (Scale 60), (Scale 9), $true)
    Start-Sleep -Milliseconds 500
    Pick-Menu 1                                                         # Rename
    $named = Panel-Name "Menu2"
    Expect "manage.menu-rename" ($named -and (Rows-Text @(Panel-Rows)) -eq "Menu2,Notes") ("the menu's Rename on the row under the pointer renames it (rows {0})" -f (Rows-Text @(Panel-Rows)))
    [Hp]::CursorToClient($tree, (Scale 60), (Scale 9))
    [Hp]::Click($tree, (Scale 60), (Scale 9), $true)
    Start-Sleep -Milliseconds 500
    Pick-Menu 2                                                         # Delete (an empty shelf goes with no question)
    Expect "manage.menu-delete" ((Rows-Text @(Panel-Rows)) -eq "Notes") ("the menu's Delete removes the empty shelf (rows {0})" -f (Rows-Text @(Panel-Rows)))

    # Everything is in the vault, not just on screen: the index holds no leftovers.
    Expect "manage.files" (@(Get-ChildItem $notes -File).Count -eq ($files - 1)) ("the note files left match the notes kept (files {0})" -f @(Get-ChildItem $notes -File).Count)
}

function Row-Y([int]$n) { $t = Panel-Tree; [int]([Hp]::RowHeight($t) * ($n + 0.5)) }
# A row is grabbed by its name, so aim at the start of the text: rows sit 19 px further right for each level.
function Row-X([int]$n) { $r = @(Panel-Rows)[$n]; Scale (40 + 19 * $r.Depth) }
function Row-Click([int]$n) { Focus-App; [Hp]::RealClick((Panel-Tree), (Row-X $n), (Row-Y $n)); Start-Sleep -Milliseconds 400 }
function Row-Drag([int]$from, [int]$toY) { Focus-App; [Hp]::RealDrag((Panel-Tree), (Row-X $from), (Row-Y $from), (Scale 80), $toY); Start-Sleep -Milliseconds 800 }
function Ctrl-Key([byte]$vk) { [Hp]::KeyDown(0x11); [Hp]::KeyDown($vk); [Hp]::KeyUp($vk); [Hp]::KeyUp(0x11); Start-Sleep -Milliseconds 500 }
function Ask-Dialog([string]$button) {
    $dlg = Find-Dialog "Hushpad"
    if ($dlg -eq [IntPtr]::Zero) { return "" }
    $text = Dialog-Text $dlg
    switch ($button) { "yes" { Press-Id $dlg 6 } "no" { Press-Id $dlg 7 } default { Press-Id $dlg 2 } }   # a one-button box closes on Cancel, as on Esc
    $text
}

$checks["move"] = {
    Start-App
    [Hp]::SetClientSize($script:hwnd, (Scale 900), (Scale 500))
    Start-Sleep -Milliseconds 500
    $notes = Join-Path (Join-Path $env:TEMP "Hushpad-sample") "notes"
    Focus-App
    [Hp]::Chord(0x11, 0x4F)
    Start-Sleep -Milliseconds 700
    Panel-NewShelf
    $null = Panel-Name "Work"
    Panel-NewShelf
    $null = Panel-Name "Deep"
    $ok = (Put-Away 2 "Same" 0) -and (Put-Away 1 "Plans" 0) -and (Put-Away 0 "Same" 1)
    $rows = { Rows-Text @(Panel-Rows) }
    Expect "move.setup" ($ok -and (& $rows) -eq "Work,-Deep,-Same,Plans,Same") ("setup (rows {0})" -f (& $rows))
    if (-not $ok) { return }
    $files = @(Get-ChildItem $notes -File).Count

    # Drag a note onto a shelf.
    Row-Drag 3 (Row-Y 0)
    Expect "move.drag-note" ((& $rows) -eq "Work,-Deep,-Plans,-Same,Same") ("dragging Plans onto Work moves it (rows {0})" -f (& $rows))

    # A name the shelf already holds asks to rename. No leaves it, Yes moves it under a free name to type over.
    Row-Drag 4 (Row-Y 0)
    $text = Ask-Dialog "no"
    Expect "move.name-asks" ($text -match "already holds a note" -and (& $rows) -eq "Work,-Deep,-Plans,-Same,Same") ("the same name asks ('{0}') and No leaves it (rows {1})" -f $text, (& $rows))
    Row-Drag 4 (Row-Y 0)
    $null = Ask-Dialog "yes"
    Start-Sleep -Milliseconds 400
    $named = Panel-Name "Other"
    Expect "move.name-renamed" ($named -and (& $rows) -eq "Work,-Deep,-Other,-Plans,-Same") ("Yes moves it and its name opens for typing (rows {0})" -f (& $rows))

    # A shelf cannot go into itself or a shelf inside it.
    Row-Drag 0 (Row-Y 1)
    $text = Ask-Dialog "ok"
    Expect "move.loop-drag" ($text -match "can.t be moved into itself" -and (& $rows) -eq "Work,-Deep,-Other,-Plans,-Same") ("Work onto Deep is refused ('{0}', rows {1})" -f $text, (& $rows))

    # Ctrl+X then Ctrl+V moves a note, and the cut row waits until the paste.
    Row-Click 2
    Ctrl-Key 0x58
    Row-Click 1
    Ctrl-Key 0x56
    Expect "move.cut-paste" ((& $rows) -eq "Work,-Deep,--Other,-Plans,-Same") ("Ctrl+X on Other, Ctrl+V on Deep moves it (rows {0})" -f (& $rows))

    # A shelf dropped on empty space goes to the top, with what is in it.
    Row-Drag 1 ([Hp]::ClientSize((Panel-Tree))[1] - (Scale 10))
    Expect "move.drag-shelf-top" ((& $rows) -eq "Deep,-Other,Work,-Plans,-Same") ("Deep dropped below the rows goes to the top (rows {0})" -f (& $rows))

    # Pasting a shelf into a note of its own shelf is refused too.
    Row-Click 2
    Ctrl-Key 0x58
    Row-Click 3
    Ctrl-Key 0x56
    $text = Ask-Dialog "ok"
    Expect "move.loop-paste" ($text -match "can.t be moved into itself" -and (& $rows) -eq "Deep,-Other,Work,-Plans,-Same") ("Work pasted into its own note's shelf is refused ('{0}', rows {1})" -f $text, (& $rows))

    Expect "move.files" (@(Get-ChildItem $notes -File).Count -eq $files) ("no note file moved or lost (files {0})" -f @(Get-ChildItem $notes -File).Count)
}

function Panel-Search { @([Hp]::Children($script:hwnd, "Edit", $true)) | Select-Object -First 1 }
function Search-For([string]$text) { [Hp]::SetText((Panel-Search), $text); Start-Sleep -Milliseconds 700 }

$checks["search"] = {
    Start-App
    [Hp]::SetClientSize($script:hwnd, (Scale 900), (Scale 500))
    Start-Sleep -Milliseconds 500
    Focus-App
    [Hp]::Chord(0x11, 0x4F)
    Start-Sleep -Milliseconds 700
    Panel-NewShelf
    $null = Panel-Name "Work"
    # The sample's tabs: the long sample page, the note with the password "sample" (Groceries), and a plain two-line note.
    $ok = (Put-Away 2 "Sealed" 0) -and (Put-Away 1 "Big" 0) -and (Put-Away 0 "Small" 1)
    $rows = { Rows-Text @(Panel-Rows) }
    Expect "search.setup" ($ok -and (& $rows) -eq "Work,-Small,Big,Sealed" -and (Panel-Search)) ("three notes are put away and the search box shows (rows {0})" -f (& $rows))
    if (-not $ok) { return }

    Search-For "Plain first"
    Expect "search.text" ((& $rows) -eq "Work,-Small") ("text in a note on a shelf matches and keeps the shelf (rows {0})" -f (& $rows))
    Search-For "INLINE CODE"
    Expect "search.text-case" ((& $rows) -eq "Big") ("text matches in any case (rows {0})" -f (& $rows))
    Search-For "sealed"
    Expect "search.name" ((& $rows) -eq "Sealed") ("a note name matches (rows {0})" -f (& $rows))
    Search-For "wor"
    Expect "search.shelf" ((& $rows) -eq "Work,-Small") ("a shelf name matches and keeps what is on it (rows {0})" -f (& $rows))
    Search-For "groceries"
    Expect "search.password-text" (@(Panel-Rows).Count -eq 0 -and (Panel-Message) -match "Nothing in the library matches") ("a note with its own password does not match by its text (rows {0}, message '{1}')" -f (& $rows), (Panel-Message))
    Search-For ""
    Expect "search.clear" ((& $rows) -eq "Work,-Small,Big,Sealed") ("clearing the box shows every row again (rows {0})" -f (& $rows))
}

$checks["locklib"] = {
    Start-App
    [Hp]::SetClientSize($script:hwnd, (Scale 900), (Scale 500))
    Start-Sleep -Milliseconds 500
    $sample = Join-Path $env:TEMP "Hushpad-sample"
    Focus-App
    [Hp]::Chord(0x11, 0x4F)
    Start-Sleep -Milliseconds 700
    Panel-NewShelf
    $null = Panel-Name "Work"
    $ok = Put-Away 1 "Kept" 0
    $rows = { Rows-Text @(Panel-Rows) }
    $before = & $rows
    Expect "locklib.setup" ($ok -and $before -eq "Work,Kept") ("a shelf and a note are in the library (rows {0})" -f $before)
    if (-not $ok) { return }

    # Nothing about the library is readable in the vault folder.
    $found = @(Get-ChildItem $sample -Recurse -File | Where-Object { $b = [IO.File]::ReadAllBytes($_.FullName); $a = [Text.Encoding]::ASCII.GetString($b); $u = [Text.Encoding]::Unicode.GetString($b); $a.Contains("Kept") -or $a.Contains("Work") -or $u.Contains("Kept") -or $u.Contains("Work") })
    Expect "locklib.on-disk" ($found.Count -eq 0) ("no file in the vault folder holds a shelf or note name ({0})" -f (($found | ForEach-Object Name) -join ","))

    # A failed index write: hold the index file so the write cannot replace it.
    $hold = [IO.File]::Open((Join-Path $sample "index.nm"), "Open", "Read", "Read")
    try {
        Panel-Select 0
        Panel-Key 0x71
        $named = Panel-Name "Renamed"
        $text = Ask-Dialog "ok"
        Start-Sleep -Milliseconds 500
    } finally { $hold.Dispose() }
    Expect "locklib.write-fails" ($named -and $text -match "The library couldn't be saved: .+\. Nothing was renamed\.") ("a rename whose index write fails says so (named {0}, text '{1}')" -f $named, $text)
    Expect "locklib.nothing-changed" ((& $rows) -eq $before) ("the rows stay as they were (rows {0})" -f (& $rows))

    # Lock with the panel open and a search typed. The search box is the edit that
    # sits directly above the tree.
    $tree = [IntPtr](Panel-Tree)
    $x = ([Hp]::ClientOrigin($tree))[0]
    $search = [IntPtr]::Zero
    foreach ($e in @(Panel-Edits)) { if (([Hp]::ClientOrigin([IntPtr]$e))[0] -ge ($x - 4) -and (([Hp]::ClientOrigin([IntPtr]$e))[0]) -le ($x + 4) -and $search -eq [IntPtr]::Zero) { $search = [IntPtr]$e } }
    [Hp]::SetText($search, "Kept")
    Start-Sleep -Milliseconds 700
    Expect "locklib.search-typed" ((& $rows) -eq "Kept" -and [Hp]::GetEditText($search) -eq "Kept") ("the search narrows the rows (rows {0})" -f (& $rows))
    Focus-App
    [Hp]::RealClick($search, 10, 10)   # lock from inside the search box
    Start-Sleep -Milliseconds 300
    [Hp]::Chord(0x11, 0x4C)
    Start-Sleep -Milliseconds 1200
    $left = @([Hp]::TreeRows($tree)).Count
    Expect "locklib.rows-gone" ($left -eq 0 -and -not [Hp]::Visible($tree)) ("the panel is hidden and holds no rows after the lock ({0} rows)" -f $left)
    $typed = [Hp]::GetEditText($search)
    Expect "locklib.search-gone" ($typed -eq "") ("the search box holds no text after the lock (text '{0}')" -f $typed)
}

# ---- Repaint after find (F31, HP-75) ----
# Grabs only the editor's own rectangle, so the find bar's "1 of 3" never counts as a change.
function Grab-Editor($edit) {
    $o = [Hp]::ClientOrigin($edit); $s = [Hp]::ClientSize($edit)
    $bmp = New-Object System.Drawing.Bitmap $s[0], $s[1]
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($o[0], $o[1], 0, 0, (New-Object System.Drawing.Size $s[0], $s[1]))
    $g.Dispose()
    $bmp
}
$checks["findpaint"] = {
    Start-App
    $edit = (Editors)[0]
    Focus-App
    [Hp]::Chord(0x11, 0x46)   # Ctrl+F
    Start-Sleep -Milliseconds 600
    $bar = [IntPtr](@([Hp]::Children($script:hwnd, "Edit", $true)) | Where-Object { [Hp]::Visible([IntPtr]$_) } | Select-Object -First 1)
    [Hp]::SetText($bar, "some")   # the sample note says "some" three times, all in view
    Start-Sleep -Milliseconds 800
    $g0 = Grab-Editor $edit
    # Each step only presses a key in the find bar, so a change in the editor is the repaint alone.
    $steps = @(
        @("f3-next", { [Hp]::Key(0x72) }),
        @("f3-next-again", { [Hp]::Key(0x72) }),
        @("shift-f3-previous", { [Hp]::Chord(0x10, 0x72) }))
    foreach ($s in $steps) {
        & $s[1]
        Start-Sleep -Milliseconds 800
        $g1 = Grab-Editor $edit
        $share = Diff-Share $g0 $g1
        Expect ("findpaint." + $s[0]) ($share -gt 0.001) ("the editor shows the new match with no further input (changed share {0:P2})" -f $share)
        $g0.Dispose(); $g0 = $g1
    }
    # Search all (Ctrl+Shift+F) lists the three hits; Enter opens the first and selects it.
    [Hp]::KeyDown(0x11); [Hp]::KeyDown(0x10); [Hp]::KeyDown(0x46); [Hp]::KeyUp(0x46); [Hp]::KeyUp(0x10); [Hp]::KeyUp(0x11)
    Start-Sleep -Milliseconds 800
    [Hp]::Key(0x0D)
    Start-Sleep -Milliseconds 800
    $g1 = Grab-Editor $edit
    $share = Diff-Share $g0 $g1
    Expect "findpaint.search-all-hit" ($share -gt 0.001) ("opening a Search all hit shows the match with no further input (changed share {0:P2})" -f $share)
}

# ---- Library panel look (F33, HP-79) ----
function Panel-Colors($bmp, [int]$x, [int]$y0, [int]$y1) {
    $seen = @{}
    for ($y = $y0; $y -lt $y1; $y++) { $c = $bmp.GetPixel($x, $y); $seen["{0:X2}{1:X2}{2:X2}" -f $c.R, $c.G, $c.B] = 1 }
    @($seen.Keys)
}
function Panel-Look([string]$tag, [string]$bgHex, [string]$selHex, [string]$hovHex, [bool]$hc) {
    Start-App
    [Hp]::SetClientSize($script:hwnd, (Scale 900), (Scale 500))
    Tab-Menu 2 2
    $dlg = Find-LibraryDialog
    if ($dlg -eq [IntPtr]::Zero) { Result "$tag.setup" "FAIL" "the Move to library dialog did not open"; return }
    [Hp]::SetForegroundWindow($dlg) | Out-Null
    Lib-Click $dlg "New shelf"
    $label = @([Hp]::Children(([Hp]::Children($dlg, "SysTreeView", $true))[0], "Edit", $true))
    if ($label.Count -eq 1) { Type-Text $label[0] "Work"; [Hp]::Key(0x0D); Start-Sleep -Milliseconds 500 }
    [Hp]::SetText((Lib-Edit $dlg), "Plans")
    Lib-Click $dlg "OK"
    Start-Sleep -Milliseconds 800
    Tab-Menu 0 2
    $dlg = Find-LibraryDialog
    if ($dlg -eq [IntPtr]::Zero) { Result "$tag.setup" "FAIL" "the dialog did not open for the second note"; return }
    [Hp]::SetText((Lib-Edit $dlg), "Budget")
    Lib-Click $dlg "OK"
    Start-Sleep -Milliseconds 800
    Focus-App
    [Hp]::Chord(0x11, 0x4F)
    Start-Sleep -Milliseconds 700
    Panel-Select 0
    $tree = Panel-Tree
    $wo = [Hp]::ClientOrigin($script:hwnd); $to = [Hp]::ClientOrigin($tree); $ts = [Hp]::ClientSize($tree)
    $tx = $to[0] - $wo[0]; $ty = $to[1] - $wo[1]
    # Rest the pointer on the third row (the second note) and keep the first row selected.
    $rowH = [int]((Scale 18))
    [Hp]::CursorToClient($script:hwnd, $tx + (Scale 150), $ty + [int]($rowH * 2.5))
    Start-Sleep -Milliseconds 700
    $shot = Join-Path $env:TEMP "hp79-$tag.png"
    $bmp = Grab $shot
    $col = @(Panel-Colors $bmp ($tx + $ts[0] - (Scale 12)) ($ty + 2) ($ty + $rowH * 4))
    $below = @(Panel-Colors $bmp ($tx + $ts[0] - (Scale 12)) ($ty + $ts[1] - (Scale 40)) ($ty + $ts[1] - (Scale 10)))
    Expect "$tag.background" ($below.Count -eq 1 -and $below[0] -eq $bgHex) ("the empty part of the panel is the notes-screen background (saw {0}, want {1})" -f ($below -join ","), $bgHex)
    Expect "$tag.selected" ($col -contains $selHex) ("the selected row uses the tab strip's selected fill (colors in the rows: {0}, want {1})" -f ($col -join ","), $selHex)
    Expect "$tag.hover" ($col -contains $hovHex) ("the hovered row uses the tab strip's hover fill (want {0})" -f $hovHex)
    if (-not $hc) {
        $bad = @($col + $below) | Where-Object { $_ -in @("0078D7", "FFFFFF", "F0F0F0", "E5F3FF", "CCE8FF") }
        Expect "$tag.no-system-colors" (-not $bad) ("no system blue, white or light gray in the rows (saw {0})" -f ($bad -join ","))
    }
    # The selected row stays selected when focus moves to the editor.
    Click-At 100 200
    Start-Sleep -Milliseconds 600
    $bmp2 = Grab ""
    $col2 = @(Panel-Colors $bmp2 ($tx + $ts[0] - (Scale 12)) ($ty + 2) ($ty + $rowH * 2))
    Expect "$tag.selected-keeps" ($col2 -contains $selHex) ("the selected row keeps its fill with focus in the editor (colors {0})" -f ($col2 -join ","))
    # The right-click menu: look at the screen just below and right of the pointer.
    [Hp]::CursorToClient($script:hwnd, ($tx + (Scale 100)), [int]($ty + $rowH * 0.5))
    Focus-App
    [Hp]::Click($tree, (Scale 100), [int]($rowH * 0.5), $true)
    Start-Sleep -Milliseconds 700
    Start-Sleep -Milliseconds 700
    $sbmp = Grab ""
    $mshot = Join-Path $env:TEMP "hp79-$tag-menu.png"
    $sbmp.Save($mshot)
    # The menu opens at the pointer, so its body is just right of and below the click.
    $mc = $sbmp.GetPixel($tx + (Scale 100) + (Scale 40), [int]($ty + $rowH * 0.5) + (Scale 20))
    $light = ($mc.R -gt 200 -and $mc.G -gt 200 -and $mc.B -gt 200)
    Expect "$tag.menu" ($light -eq $hc) ("the right-click menu is {0} (pixel {1},{2},{3})" -f $(if ($hc) { "light, the system look" } else { "dark" }), $mc.R, $mc.G, $mc.B)
    [Hp]::Key(0x1B)
    Result "$tag.screenshot" "INFO" "$shot, $mshot"
}
$checks["panellook"] = { Panel-Look "panellook" "1E1F22" "2B2D31" "25272B" $false }
$checks["panellookhc"] = {
    $env:NM_FORCE_HC = "1"
    try {
        $c = { param($i) "{0:X2}{1:X2}{2:X2}" -f ($i -band 255), (($i -shr 8) -band 255), (($i -shr 16) -band 255) }
        Panel-Look "panellookhc" (& $c ([Hp]::GetSysColor(5))) (& $c ([Hp]::GetSysColor(15))) (& $c ([Hp]::GetSysColor(15))) $true
    } finally { Remove-Item Env:NM_FORCE_HC -ErrorAction SilentlyContinue }
}

# ---- Run ----

if ($NoRun) { return }

$chosen = if ($Only.Count) { $Only | ForEach-Object { $_ -split "," } } else { $checks.Keys }
$null = Get-Clipboard -Raw   # touch it so a locked clipboard fails early
try {
    foreach ($name in $chosen) {
        if (-not $checks.Contains($name)) { Result $name "FAIL" "no such check; known: $($checks.Keys -join ', ')"; continue }
        try { & $checks[$name] }
        catch { Result $name "FAIL" ("script error: " + $_.Exception.Message) }
        finally { Stop-App }
    }
} finally { Stop-App }

$header = "`n## Run {0}, {1}`n" -f (Get-Date -Format "yyyy-MM-dd HH:mm"), (git -C (Split-Path $PSScriptRoot) rev-parse --short HEAD)
if (-not (Test-Path $Results)) {
    Set-Content -Path $Results -Encoding UTF8 -Value "# Check results`n`nOne section per run of tools\checks.ps1. Each line is time, result, check id, what was seen."
}
Add-Content -Path $Results -Encoding UTF8 -Value ($header + ($script:lines -join "`n"))
Write-Host ("`n{0} lines written to {1}, {2} failed" -f $script:lines.Count, $Results, $script:failed)
exit ([int]($script:failed -gt 0))
