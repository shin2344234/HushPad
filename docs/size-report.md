# Size report

## Baseline before F31 (HP-1)

Measured on 2026-12-05 from master at commit 4ce0c96, before any F31 code.

| Measure | Value |
| --- | --- |
| `target/release/hushpad.exe` from `cargo build --release` | 964,096 bytes |
| SHA-256 of that exe | CE55E895BCD29B3F83C21E8E87B3D2F880C0A93589A3521195F0588F5F50DE06 |
| Private memory, window visible | 2,625,536 bytes (about 2.5 MiB) |
| Private memory, hidden in the tray | 2,625,536 bytes (about 2.5 MiB) |
| Working set, visible / tray | 19,156,992 / 19,165,184 bytes |

The release profile is `opt-level = "s"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true` (D-008).

### How memory was measured

1. Started the release exe with `APPDATA` pointed at an empty scratch folder, so it ran against a new vault and never opened the real one. The saved window placement key was backed up and restored afterwards.
2. Let it sit 5 seconds, then read `PrivateMemorySize64` and `WorkingSet64` from `Get-Process`, twice per state.
3. Sent `WM_HOTKEY` (id 1) to the main window to hide it to the tray, waited 5 seconds, and read both values twice. Sent it again to show the window and read once more (2,637,824 bytes private).
4. Stopped the process by its PID.

### Limits of this baseline

The vault was empty and never unlocked, so the window showed the first-run screen, not notes. Memory with a vault unlocked and notes open will be higher. Visible and tray private memory are identical here because hiding the window frees no private bytes. Use the same method on an unlocked sample vault for the v1.0 comparison in HP-60, or note any change of method there.

## v1.0 candidate against the baseline (HP-60)

Measured on 2026-12-06 from master at commit 62f08a9, after F31 replaced RichEdit and the HP-59 cleanup. The release exe came from `cargo build --release` with the profile above and no change to it.

| Measure | Baseline (4ce0c96) | Candidate (62f08a9) | Difference |
| --- | --- | --- | --- |
| `target/release/hushpad.exe` | 964,096 bytes | 1,147,904 bytes | +183,808 bytes (+19.1%) |
| Private memory, window visible | 2,625,536 bytes (2.50 MiB) | 2,682,880 bytes (2.56 MiB) | +57,344 bytes (+2.2%) |
| Private memory, hidden in the tray | 2,625,536 bytes (2.50 MiB) | 2,682,880 bytes (2.56 MiB) | +57,344 bytes (+2.2%) |
| Working set, visible / tray | 19,156,992 / 19,165,184 bytes | 20,004,864 / 20,029,440 bytes | +847,872 / +864,256 bytes |

SHA-256 of the candidate exe: 9E4B3FBAD0C2FEAA0985BF1BC665681B2434750D5798877DC9DE875BC8C54E45.

The exe grew because the editor now ships its own text layout, caret, selection, undo, markdown drawing and DirectWrite and Direct2D calls, where the baseline handed all of that to the RichEdit control in Windows. Idle memory barely moved.

### How it was measured

The same method as the baseline, so the two columns compare. A new empty `APPDATA` folder gave a first-run vault, the exe ran from `target/release`, and `Get-Process` gave `PrivateMemorySize64` and `WorkingSet64` twice after 5 seconds visible and twice after `WM_HOTKEY` (id 1) hid it to the tray. Every reading in a state was identical. A second `WM_HOTKEY` showed the window again (2,682,880 bytes private). The process was stopped by its PID.

### Limits

As in the baseline, the vault was never unlocked, so the window showed the first-run screen. Unlocking needs Windows Hello on a real vault and the debug sample vault runs only in debug builds, so memory with notes open was not measured. Typing, images and undo history will raise it. The README states the figures above and says they are for a release build in the tray.

## Signed v1.0.0 release (HP-61)

Measured on 2026-12-06 on the signed `target/release/hushpad.exe` from tag v1.0.0 (32d2ca1), the same file as the release asset. It is 1,192,200 bytes, 44,296 more than the unsigned build because of the Authenticode signature. The method is the one above, with a new empty `APPDATA` folder.

| Measure | Value |
| --- | --- |
| Private memory, visible and hidden in the tray | 2,691,072 bytes (2.57 MiB) |
| Working set, visible / tray | 19,243,008 / 19,283,968 bytes |

That is 8,192 bytes more private memory than HP-60 measured. Both readings in each state were identical, and showing the window again left private memory at 2,691,072 bytes. The README figures, about 1.1 MB for the exe and about 2.6 MB in the tray, still hold.
