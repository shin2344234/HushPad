# Hushpad

Hushpad is a small, locked-down notes app for Windows 11. I wrote it to keep notes on my work PC that nobody but me can read. Every note is encrypted on disk, and only my Windows Hello sign-in or my 24-word recovery key can open them. IT, a backup, or anyone who copies the folder gets only encrypted files.

That protection covers notes at rest. While Hushpad is unlocked, software with admin rights on the PC can read the screen and memory like it can for any app. Hushpad locks itself when idle to keep that window short. The [security section](#security) lists exactly what it does and doesn't defend against.

[![Download Hushpad for Windows 11](https://img.shields.io/badge/Download-Hushpad%20for%20Windows%2011-2563eb?style=for-the-badge&logo=windows)](https://github.com/shin2344234/HushPad/releases/latest)

On the download page, click `hushpad-setup-<version>.exe` under Assets and run it. No admin rights or GitHub account needed.

![A note in Hushpad with headings, tasks, a table, links, a quote and a code block](docs/screenshots/note.png)

What stands out:

- Small. One 1.2 MB executable with no runtime or webview. It uses about 2.6 MB of private memory while locked in the tray.
- No network. Hushpad has no networking code. It never syncs, phones home or sends telemetry.
- Strong encryption. XChaCha20-Poly1305 with a random 256-bit key. The recovery key and note passwords go through Argon2id at 256 MiB.
- Windows Hello unlock. The key comes from a signature made by your PC's TPM, so a copied vault won't open on another machine without the recovery key.
- Per-note passwords. Lock a single note behind its own password on top of the vault.
- Tamper and rollback warnings. Hushpad refuses to open edited vault settings and warns when a file or the whole folder is swapped for an older copy.
- Locks fast and wipes memory. It locks on an idle timer, when Windows locks, and on sleep. Locking wipes the keys and the note text from memory.
- Hidden from screen capture. Snipping Tool, screen recorders, Teams and Discord sharing see a blank window.
- Safer clipboard. Copied text stays out of clipboard history and cloud clipboard, and Hushpad clears it after 30 seconds.
- Markdown editor. Headings, lists, tasks, tables, links and pasted images render as you type, in tabs, with search across all notes.
- One shortcut. Ctrl+Alt+D shows and hides it from anywhere.

| A note with its own password | Search across all notes |
|---|---|
| ![The password panel of a locked note](docs/screenshots/locked-note.png) | ![Search results for "budget" across all notes](docs/screenshots/search.png) |

The screenshots come from a debug build's throwaway `--sample` vault filled with made-up notes.

## Install

Download `hushpad-setup-<version>.exe` from the [latest release](https://github.com/shin2344234/HushPad/releases/latest) and run it. It installs into `%LOCALAPPDATA%\Programs\Hushpad` for your account only and needs no admin rights. By default it starts hidden in the tray when you sign in.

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

## Security

Nobody outside the project has reviewed Hushpad's code or encryption. Don't put notes in it that you can't afford to expose.

### Files on disk

Everything is in `%APPDATA%\Hushpad`:

- `vault.json` holds the format version, the sealed copies of the vault key, the settings and the failed-unlock counter. It holds no note text.
- `index.nm` is the encrypted note list: tab order, each note's version number, which images each note uses, and which notes have a password.
- `notes\<id>.nm` is one encrypted note, and `images\<id>.nm` is one encrypted image. Titles come from inside the note, so file names reveal nothing.

### Encryption

- A random 256-bit vault key encrypts every file with XChaCha20-Poly1305, with a new random nonce on every write.
- Each file's id is bound in as associated data. A note file copied over another one fails to decrypt instead of opening as the wrong note.
- The vault key is never written to disk in the clear. Each unlock method seals its own copy of it.
- Images use the key of the note they belong to.

### Unlocking

- Windows Hello signs a fixed challenge with a key held in this PC's TPM. The SHA-256 of that signature is the key that opens the Hello copy of the vault key. KeePassXC uses the same scheme.
- The recovery key is a 24-word BIP-39 phrase holding 256 bits. Argon2id at 256 MiB and 3 passes stretches it before it opens its copy of the vault key.
- A note with its own password has its own random key, which the vault key does not wrap. Argon2id at 256 MiB and 3 passes turns the password into the key for one copy. The other copy is sealed to an X25519 escrow key that only the recovery key opens, so the 24 words open every note.

### Tamper and rollback checks

- A tag keyed from the vault key covers the format version, the settings, the escrow public key and the note list version in `vault.json`. If any of them is edited outside Hushpad, it refuses to open the vault.
- Each note carries a version number, and the encrypted note list records the newest one. Swapping in an older copy of a note file brings up a warning.
- The highest note list version this PC has opened is also kept in the registry under `HKCU\Software\Hushpad`. Restoring an older copy of the whole folder brings up a warning too.

### Guessing limits

- After a wrong recovery key or note password, the next try waits 1 second, then 2, 4 and so on, up to 5 minutes.
- The counts are saved to disk, so restarting Hushpad doesn't reset them.
- The recovery key's counter is sealed with a key from the Windows Hello copy, so editing `vault.json` doesn't reset it either. That's why the recovery screen asks for Windows Hello first.
- An optional setting erases the vault after a chosen number of wrong recovery keys in a row.
- If Windows Hello isn't available, the recovery key still works, but the third wrong one erases the vault.

### Locking and memory

- Hushpad locks after a set idle time, from 30 seconds to never. The default is 5 minutes. With any timer set, it also locks when Windows locks or sleeps.
- Locking drops the vault key and every note key from memory, overwrites the editor text, and destroys the editor.
- The editor is Hushpad's own control. It keeps note text in buffers that are overwritten before they're freed or resized, and it draws through DirectWrite without keeping a copy.
- `tools\memscan.ps1` searches Hushpad's memory after it locks. It found no copy of typed note text, other notes, a typed recovery phrase or a note password, including notes that mix Latin, Hebrew and Arabic.
- The recovery key and note password fields are standard Windows password fields, which keep their text scrambled.
- The memory that holds the editor's text is excluded from Windows Error Reporting crash dumps.
- If a save fails, Hushpad holds off locking until a save works, because locking would lose the unsaved edits. Ctrl+L asks first, with Stay open as the default.

### Screen and clipboard

- The window is hidden from screenshots, screen recordings and screen sharing by default (`WDA_EXCLUDEFROMCAPTURE`). Snipping Tool, screen recorders, Teams and Discord honor it.
- Copied text is marked so Windows keeps it out of clipboard history, cloud clipboard and clipboard monitors. Hushpad clears the clipboard 30 seconds later.

### Saving

- Saves run half a second after typing stops.
- Each save writes a temp file and then replaces the old file with it. A crash leaves either the old version or the new one, never half of each.

### What Hushpad can't protect against

- Malware running as you while Hushpad is unlocked. It can read the window, the memory and your keystrokes. Lock Hushpad when you step away.
- The page file and hibernation file, where Windows can write process memory. BitLocker on the system drive covers both.
- Crash dumps beyond the editor's text. The clipboard, DirectWrite's layout data and a password field's scrambled text can still land in one. Delete dumps in `%LOCALAPPDATA%\CrashDumps` and never share one.
- The find box, library search box and library names, which the memory scan doesn't cover.
- A phone camera, or capture tools with driver access.
- Third-party clipboard managers that ignore the Windows clipboard flags.
- Offline guessing. The erase setting only stops guessing inside Hushpad, and someone with a copy of the vault can keep guessing on their own machine. The recovery key's 256 bits make that hopeless. A short note password is the weak point, and Argon2id only slows it down.
- Anyone who can sign in to Windows with your Hello PIN.
- Other programs asking Windows Hello. The Hello key belongs to your Windows account, so a program running as you can ask for it, even while Hushpad is closed. You still have to approve the Hello prompt, so decline one you didn't expect.
- Exported notes. They're plain markdown files, and the export dialog says so before it writes anything.

The Hello key lives in this PC's TPM. On a new PC, or after a Hello PIN reset, unlock once with the recovery key, and Hushpad sets Hello up again.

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

## License

Hushpad's source is public under the [PolyForm Noncommercial License 1.0.0](LICENSE.md). You can read, build, change and share it for any noncommercial purpose, including personal use and use by charities, schools and government bodies. Selling it, or using it in a business, needs a separate commercial license from me. Contact me through [my GitHub profile](https://github.com/shin2344234) to arrange one. The icon has its own MIT license, described above.

## Support

If Hushpad is useful to you, you can buy me a coffee at [buymeacoffee.com/sethwalker234](https://buymeacoffee.com/sethwalker234).
