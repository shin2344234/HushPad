# Times show and hide through WM_HOTKEY on the debug sample. Measures until
# IsWindowVisible flips, and until a sent WM_NULL comes back, which means
# the UI thread has finished handling the toggle. Sample mode is debug only,
# so these numbers are an upper bound for the optimized build.
#
#   cargo build
#   powershell -ExecutionPolicy Bypass -File tools\hotkey-timing.ps1
param([int]$Rounds = 20)

Add-Type -TypeDefinition @'
using System;
using System.Diagnostics;
using System.Runtime.InteropServices;

public static class HotkeyTiming {
    [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] static extern IntPtr SendMessageTimeoutW(IntPtr h, uint m, IntPtr w, IntPtr l, uint f, uint t, out IntPtr r);

    // Returns {ms until visibility matches, ms until the UI thread answers}.
    public static double[] Toggle(IntPtr hwnd, bool wantVisible) {
        var sw = Stopwatch.StartNew();
        PostMessageW(hwnd, 0x0312, (IntPtr)1, IntPtr.Zero);
        while (IsWindowVisible(hwnd) != wantVisible) {
            if (sw.ElapsedMilliseconds > 3000) return new double[] { -1, -1 };
        }
        double visible = sw.Elapsed.TotalMilliseconds;
        IntPtr r;
        SendMessageTimeoutW(hwnd, 0, IntPtr.Zero, IntPtr.Zero, 0, 3000, out r);
        return new double[] { visible, sw.Elapsed.TotalMilliseconds };
    }
}
'@

$exe = Join-Path $PSScriptRoot "..\target\debug\note-master.exe" | Resolve-Path
Get-Process note-master -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq "$exe" } | Stop-Process -Force
Start-Sleep -Milliseconds 500
$proc = Start-Process $exe -ArgumentList "--sample" -PassThru
$hwnd = [IntPtr]::Zero
for ($i = 0; $i -lt 50 -and $hwnd -eq [IntPtr]::Zero; $i++) {
    Start-Sleep -Milliseconds 100
    $proc.Refresh()
    $hwnd = $proc.MainWindowHandle
}
Start-Sleep -Milliseconds 2000

# The sample opens visible, so the first toggle hides it.
[void][HotkeyTiming]::Toggle($hwnd, $false)
Start-Sleep -Milliseconds 300
$show = @(); $shown = @(); $hide = @()
for ($i = 0; $i -lt $Rounds; $i++) {
    $r = [HotkeyTiming]::Toggle($hwnd, $true); $show += $r[0]; $shown += $r[1]
    Start-Sleep -Milliseconds 200
    $r = [HotkeyTiming]::Toggle($hwnd, $false); $hide += $r[0]
    Start-Sleep -Milliseconds 200
}
function Stats($name, $xs) {
    $s = $xs | Sort-Object
    "{0,-26} median {1,6:N2} ms   p90 {2,6:N2} ms   max {3,6:N2} ms" -f $name, $s[[int]($s.Count / 2)], $s[[int]($s.Count * 0.9)], $s[-1]
}
"$Rounds rounds, debug build"
Stats "visible after hotkey" $show
Stats "UI thread done after show" $shown
Stats "hidden after hotkey" $hide
Stop-Process -Id $proc.Id -Force
