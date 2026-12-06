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
