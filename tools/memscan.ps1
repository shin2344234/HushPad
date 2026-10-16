# Checks what note text locking leaves in memory. Starts a debug build with
# the sample vault, optionally types into the open note, scans the process
# for sample text, locks through the debug-only WM_APP+9, and scans again.
#
#   cargo build
#   powershell -ExecutionPolicy Bypass -File tools\memscan.ps1 -Type " Zebra crossing at noon"
#
# Output lines read text|encoding|region|count. Hits in "image" regions are
# the sample notes compiled into the debug executable and are expected.
# Setting NM_SAMPLE_TAB=2 puts the plain note on screen instead of the table.
param([int]$SettleMs = 2500, [string]$Type = "")

Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;

public static class MemScan {
    [StructLayout(LayoutKind.Sequential)]
    struct MBI {
        public IntPtr BaseAddress, AllocationBase;
        public uint AllocationProtect; public ushort PartitionId;
        public UIntPtr RegionSize;
        public uint State, Protect, Type;
    }
    [DllImport("kernel32.dll")] static extern IntPtr OpenProcess(uint a, bool i, int pid);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
    [DllImport("kernel32.dll")] static extern UIntPtr VirtualQueryEx(IntPtr h, IntPtr a, out MBI m, UIntPtr n);
    [DllImport("kernel32.dll")] static extern bool ReadProcessMemory(IntPtr h, IntPtr a, byte[] b, UIntPtr n, out UIntPtr r);
    [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
    delegate bool EnumProc(IntPtr h, IntPtr l);
    [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr p, EnumProc f, IntPtr l);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassNameW(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
    public static IntPtr VisibleEditor(IntPtr main) {
        IntPtr found = IntPtr.Zero;
        EnumChildWindows(main, (h, l) => {
            var c = new StringBuilder(64); GetClassNameW(h, c, 64);
            if (c.ToString() == "RICHEDIT50W" && IsWindowVisible(h)) found = h;
            return true;
        }, IntPtr.Zero);
        return found;
    }
    public static int Editors(IntPtr main) {
        int n = 0;
        EnumChildWindows(main, (h, l) => {
            var c = new StringBuilder(64); GetClassNameW(h, c, 64);
            if (c.ToString() == "RICHEDIT50W") n++;
            return true;
        }, IntPtr.Zero);
        return n;
    }

    static int Count(byte[] hay, int len, byte[] needle) {
        int n = 0;
        for (int i = 0; i + needle.Length <= len; i++) {
            if (hay[i] != needle[0]) continue;
            int j = 1;
            while (j < needle.Length && hay[i + j] == needle[j]) j++;
            if (j == needle.Length) { n++; i += needle.Length - 1; }
        }
        return n;
    }

    // Returns lines "needle|encoding|regionType|count".
    public static List<string> Scan(int pid, string[] needles) {
        var h = OpenProcess(0x0410, false, pid);
        var hits = new Dictionary<string, int>();
        var pats = new List<Tuple<string, string, byte[]>>();
        foreach (var s in needles) {
            pats.Add(Tuple.Create(s, "utf16", Encoding.Unicode.GetBytes(s)));
            pats.Add(Tuple.Create(s, "utf8", Encoding.UTF8.GetBytes(s)));
        }
        long addr = 0;
        MBI m;
        while (VirtualQueryEx(h, new IntPtr(addr), out m, (UIntPtr)Marshal.SizeOf(typeof(MBI))) != UIntPtr.Zero) {
            long size = (long)m.RegionSize.ToUInt64();
            bool readable = m.State == 0x1000 && (m.Protect & 0x100) == 0 && (m.Protect & 0x01) == 0 && m.Protect != 0;
            if (readable && size < (1L << 31)) {
                var buf = new byte[size];
                UIntPtr read;
                if (ReadProcessMemory(h, m.BaseAddress, buf, (UIntPtr)size, out read)) {
                    string type = m.Type == 0x1000000 ? "image" : m.Type == 0x40000 ? "mapped" : "private";
                    foreach (var p in pats) {
                        int c = Count(buf, (int)read.ToUInt64(), p.Item3);
                        if (c > 0) {
                            string k = p.Item1 + "|" + p.Item2 + "|" + type;
                            int old; hits.TryGetValue(k, out old); hits[k] = old + c;
                        }
                    }
                }
            }
            addr = m.BaseAddress.ToInt64() + size;
        }
        CloseHandle(h);
        var lines = new List<string>();
        foreach (var kv in hits) lines.Add(kv.Key + "|" + kv.Value);
        lines.Sort();
        return lines;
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
Start-Sleep -Milliseconds $SettleMs

# The table note is on screen. The Groceries note has a password and is
# never opened. The plain note sits in a background tab.
$needles = @("Bread with a long name", "Plain first line", "Groceries")
if ($Type) {
    $ed = [MemScan]::VisibleEditor($hwnd)
    foreach ($ch in $Type.ToCharArray()) { [void][MemScan]::PostMessageW($ed, 0x0102, [IntPtr][int]$ch, [IntPtr]::Zero); Start-Sleep -Milliseconds 20 }
    Start-Sleep -Milliseconds 1500
    $needles += $Type.Trim()
}
"== unlocked, editors: " + [MemScan]::Editors($hwnd)
[MemScan]::Scan($proc.Id, $needles)
[void][MemScan]::PostMessageW($hwnd, 0x8009, [IntPtr]::Zero, [IntPtr]::Zero)
Start-Sleep -Milliseconds 1500
"== 1.5 s after lock, editors: " + [MemScan]::Editors($hwnd)
[MemScan]::Scan($proc.Id, $needles)
Start-Sleep -Seconds 10
"== 11.5 s after lock"
[MemScan]::Scan($proc.Id, $needles)
"== private bytes MB: " + [math]::Round((Get-Process -Id $proc.Id).PrivateMemorySize64 / 1MB, 1)
Stop-Process -Id $proc.Id -Force
