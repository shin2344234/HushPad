# Hushpad

If Hushpad is useful to you, you can buy me a coffee at [buymeacoffee.com/sethwalker234](https://buymeacoffee.com/sethwalker234).

Hushpad is a notes app for Windows 11. Notes are markdown in tabs, and they stay encrypted on disk until Windows Hello or a 24-word recovery key unlocks them. Ctrl+Alt+D shows and hides it. It's one 1.2 MB executable and uses about 2.6 MB of memory in the tray.

## Install

Run `hushpad-setup-<version>.exe`. It installs into `%LOCALAPPDATA%\Programs\Hushpad` for your account only and needs no admin rights. By default it starts hidden in the tray when you sign in.

To uninstall, go to Settings > Apps. The uninstaller asks whether to delete your notes, and the default is No.

## Use

The first run shows the recovery key once. Write it down. After that, Windows Hello unlocks Hushpad. You need the recovery key on a new PC, after a Windows reinstall, or after a PIN reset. If you lose both Hello and the recovery key, nobody can get the notes back.

| Keys | Action |
|---|---|
| Ctrl+Alt+D | Show or hide Hushpad |
| Ctrl+T, Ctrl+W | New note, delete note |
| Ctrl+Tab, Ctrl+PgUp, Ctrl+PgDn | Switch notes |
| Ctrl+F, F3, Shift+F3 | Find in this note |
| Ctrl+Shift+F | Search all notes |
| Ctrl+B, Ctrl+I, Ctrl+E, Ctrl+Shift+X | Bold, italic, code, strikethrough |
| Ctrl+K | Link |
| Ctrl+1 to Ctrl+6, Ctrl+0 | Heading level, plain text |
| Ctrl+Enter | Check or uncheck a task |
| Tab, Shift+Tab | Indent a list item, or move between table cells |
| Ctrl+L | Lock |
| Ctrl+, | Settings |
| Esc | Hide |

Paste a screenshot or drop an image file to add a picture. Right-click a tab to export the note or give it its own password. Settings has the lock timer, lock on Windows lock or sleep, hiding from screenshots, start at sign-in, the shortcut, and erasing the vault after too many wrong recovery keys.

## How notes are stored

Everything is in `%APPDATA%\Hushpad`. Each note and image is its own encrypted file, and file names reveal nothing about the contents. `vault.json` holds settings and the sealed vault keys, but no note text.

A random 256-bit vault key encrypts every file with XChaCha20-Poly1305. Windows Hello unlocks one copy of that key through a TPM-backed signature. The recovery key, run through Argon2id at 256 MiB, unlocks another copy. A note with its own password gets its own key. The recovery key can open those notes too.

Hushpad warns you if a note file, or the whole folder, is replaced with an older copy. Wrong recovery keys and note passwords wait longer after each miss, up to 5 minutes, and restarting doesn't reset the wait. Each save writes a temp file and then swaps it in, so a crash never leaves a half-written note.

## Security limits

Nobody outside the project has reviewed Hushpad's code or encryption. Don't put notes in it that you can't afford to expose.

Hushpad protects notes at rest. Someone who copies the vault folder sees only ciphertext. Locking wipes the keys and the note text from memory.

It does not protect against these:

- Malware running as you while Hushpad is unlocked. It can read the window, the memory and your keys. Lock Hushpad when you step away.
- The page file and hibernation file, which can hold memory Windows swapped out. BitLocker covers them.
- Crash dumps. Hushpad keeps the editor's text out of them, but the clipboard and some layout data can still end up in one. Don't share a dump.
- Phone cameras, and capture tools with driver access. Screenshot hiding blocks Snipping Tool, screen recorders, Teams and Discord.
- Third-party clipboard managers. Hushpad keeps copied text out of Windows clipboard history and clears it after 30 seconds.
- Offline guessing. The erase setting only stops guessing inside Hushpad. A copied vault can be attacked elsewhere. The recovery key is too long to guess, but a short note password is not.
- Anyone who knows your Windows Hello PIN. Any program running as you can also ask Hello for the key, so decline a Hello prompt you didn't expect.
- Exported files, which are not encrypted.

While a save is failing, Hushpad won't auto-lock, because locking would lose the unsaved edits.

## Build

You need Rust 1.98 or later with the MSVC toolchain.

```
cargo build --release
cargo test
```

`tools\build-installer.ps1` builds the exe and the installer. It needs Inno Setup 6 (`winget install JRSoftware.InnoSetup`).

Debug builds use their own vault in `%APPDATA%\Hushpad.Debug` and never touch your real notes. `--sample` opens a throwaway vault with sample notes. `tools\memscan.ps1` checks that locking leaves no note text in memory. Checks that need a person are in [docs/manual-checks.md](docs/manual-checks.md).

Start Hushpad from Explorer or a normal terminal. Some packaged apps redirect `%APPDATA%`, and a Hushpad started from inside one creates a second, separate vault.

## Icon

The icon is the Locked with pen emoji from Microsoft's [Fluent Emoji](https://github.com/microsoft/fluentui-emoji), under the MIT license in [assets/fluent-emoji/LICENSE](assets/fluent-emoji/LICENSE). Rebuild `assets/hushpad.ico` with `python tools/make-icon.py`.
