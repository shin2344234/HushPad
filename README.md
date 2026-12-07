# Hushpad

Hushpad is a small Windows 11 notes app. A global shortcut shows and hides it. Notes are markdown that renders as you type, they live in tabs, and they're encrypted on disk until Windows Hello or a 24-word recovery key unlocks them.

It's one native executable of about 1.1 MB with no webview. A release build sitting in the tray uses about 2.6 MB of private memory.

## Installing

Run `hushpad-setup-<version>.exe`. It installs for your Windows account only, into `%LOCALAPPDATA%\Programs\Hushpad`, so it needs no admin rights. It adds a Start menu shortcut and, unless you untick it, starts Hushpad hidden in the tray when you sign in. If Hushpad is running, setup waits for you to exit it from the tray.

Uninstall from Settings, under Apps. The uninstaller removes the sign-in entry and the saved window position, then asks whether to delete your notes too, with No as the default. A silent uninstall always keeps them. Windows keeps the Hello key, so a later reinstall that finds the old notes unlocks them with Hello as before.

## Using it

Press Ctrl+Alt+D to show or hide the window. It reopens where you last left it, on the same monitor and at the same size, maximized if it was. The tray icon does the same with a left click, and its right-click menu holds the lock timer, Lock now, Settings and Exit. If the window is in view, the shortcut hides it. If other windows cover it, the shortcut brings it forward.

The first run shows a 24-word recovery key once, then asks Windows Hello to confirm it's you. After that, each unlock asks Windows Hello. The recovery key is the fallback when Hello can't help, for example after a Windows reinstall, on a new PC, or when the PIN was reset. Lose both and the notes are gone. Nobody can recover them.

| Keys | What they do |
|---|---|
| Ctrl+T, Ctrl+W | New note, delete note |
| Ctrl+Tab, Ctrl+PgUp, Ctrl+PgDn | Switch notes |
| Ctrl+F, F3, Shift+F3 | Find in this note |
| Ctrl+Shift+F | Search every open note |
| Ctrl+B, Ctrl+I, Ctrl+E, Ctrl+Shift+X | Bold, italic, code, strikethrough |
| Ctrl+K | Link |
| Ctrl+1 to Ctrl+6, Ctrl+0 | Heading level, plain paragraph |
| Ctrl+Enter | Check or uncheck the task on this line |
| Tab, Shift+Tab | Indent a list item, or move between table cells |
| Shift+Enter | Line break without continuing a list or table |
| Ctrl+L | Lock |
| Ctrl+, | Settings |
| F11 | Maximize or restore |
| Esc | Hide |

Enter continues lists, numbered lists, tasks, quotes and table rows. Pressing Enter on an empty item ends the list. Pasting a URL over selected text makes a link.

Paste a screenshot or drag an image file onto a note to add it. The note gets an `![image](nm:...)` line, and the picture shows in its place. Put the caret on that line to see the markdown.

Right-click a tab to export the note, give it its own password, lock it again, remove its password, or delete it. A note with a password stays locked after Hushpad unlocks, and needs its password or the recovery key each time.

The gear at the top right opens settings: the lock timer from 30 seconds to never, locking when Windows locks or sleeps, hiding from screenshots, starting at sign-in, the show-or-hide shortcut, and erasing the vault after a chosen number of wrong recovery keys in a row.

## How notes are stored

Everything lives in `%APPDATA%\Hushpad`:

- `vault.json` holds the format version, the sealed copies of the vault key, settings, and the failed-unlock counter. It has no note text. A tag keyed from the vault key covers the settings, the escrow public key and the index version, and the counter is sealed with a key from the Windows Hello copy. Hushpad refuses to open a vault whose tagged fields were edited outside it.
- `index.nm` is the encrypted note list: tab order, each note's version number, the images each note uses, and the password lock of protected notes.
- `notes\<id>.nm` holds one encrypted note. Titles come from the note text, so file names reveal nothing.
- `images\<id>.nm` holds one encrypted image.

Hushpad used to be called Note Master, and kept its vault in `%APPDATA%\NoteMaster`. The first start after the rename moves that folder here. Unlocking keeps using the old Windows Hello key until Hello is next set up, which then deletes it.

A random 256-bit vault key encrypts every file with XChaCha20-Poly1305 and a fresh random nonce per write. The file's id goes in as associated data, so a note file copied over another one fails to decrypt instead of showing the wrong note. Each note carries a version number, and the index records the newest one, so restoring an older copy of a file brings up a warning. The highest note list version this PC has seen is also kept in the registry under `HKCU\Software\Hushpad`, so restoring a whole older copy of the vault folder warns too. On a PC that has never opened the vault there is nothing to compare, so no warning shows.

The vault key is never written in the clear. Each unlock method seals its own copy. Windows Hello signs a fixed challenge with a TPM-backed key, and the SHA-256 of that signature is the key that opens the Hello copy. KeePassXC uses the same scheme. The recovery key is a BIP-39 phrase holding 256 bits, stretched with Argon2id at 256 MiB and 3 passes before it opens its copy.

A note with its own password has a separate random key that the vault key doesn't wrap. Argon2id at the same cost turns the password into the key that opens one copy. The second copy is sealed to an X25519 escrow key whose private half only the recovery key opens, so the 24 words open any note. Vaults created before note passwords existed get the escrow key the next time they're unlocked with the recovery key. Images take the key of the note they belong to.

Wrong recovery keys and wrong note passwords wait 1 second after the first miss, then 2, 4 and so on up to 5 minutes. The counts live on disk, so restarting doesn't reset them. The recovery key's count is sealed with a key from the Windows Hello copy, so the recovery screen asks Windows Hello first, and editing the file doesn't reset it. If Windows Hello isn't available, the recovery key still works, but the third wrong one erases the vault. Windows Hello applies its own lockout to the PIN.

Saves happen half a second after typing stops. Every write goes to a temporary file that then replaces the old one, so a crash leaves the previous version or the new one, never half of each.

## Threat model

Hushpad has had no outside security review. No independent person or firm has audited its code or its encryption. Treat the limits below as the full list of what it does and does not defend against, and keep notes you can't afford to expose out of it.

Hushpad protects notes at rest. Someone who gets the vault folder from a stolen laptop, a backup, a sync service or a copied drive sees only ciphertext. Without the vault key, Windows Hello on this PC, or the recovery key, the notes stay sealed. Locking drops the vault key and every note key from memory, overwrites the editor text, and destroys the editor controls.

These are the limits:

- While Hushpad is unlocked, anything running as your Windows account can read its memory, its window, or your keystrokes. Hushpad can't defend against malware once you've unlocked it. Lock when you step away, or set a short timer.
- The editor is Hushpad's own control, not a Windows one. It keeps note text in buffers that are overwritten before they are freed, and draws it through DirectWrite without keeping a copy. In `tools\memscan.ps1` runs, locking left no copy of the typed text or of other notes in Hushpad's private memory. The recovery key field and the note password fields are standard Windows password fields, which keep their text scrambled, and the scan found no copy of a typed recovery phrase or note password after unlocking or locking. The scan covers the debug build's sample vault, the text of note password and recovery key entry, and note text. It does not cover the find box, the library search box, the library dialog names, the clipboard, crash dumps, the page file or the hibernation file. Windows can also write process memory to the page file or the hibernation file. BitLocker on the system drive covers both.
- Screenshot hiding uses `WDA_EXCLUDEFROMCAPTURE`. Snipping Tool, screen recorders and the screen sharing in Teams and Discord honor it. A phone camera doesn't, and neither do capture tools that run with driver access.
- Copied text carries the formats that keep it out of Windows clipboard history and cloud clipboard, and Hushpad clears it after 30 seconds. Third-party clipboard managers may ignore those formats.
- The erase-after-wrong-keys setting stops guessing inside Hushpad only. Someone who copied the vault files can keep guessing on their own machine. The recovery key's 256 bits make that hopeless. A short note password is the weak point, and Argon2id only slows guessing down.
- The Windows Hello copy of the vault key is only as strong as the Hello PIN or biometric on this PC. Anyone who can sign in to your Windows account with your PIN can unlock Hushpad too.
- Windows ties the Hello key to your Windows account, not to Hushpad. A program running as you can ask Windows Hello for the vault key at any time, even while Hushpad is locked or closed. It still needs your approval at a Hello prompt. Decline any Hello prompt you didn't expect, and treat one that appears while Hushpad is closed as a sign something else on the PC is asking.
- While a save is failing, Hushpad skips locking, because locking would wipe edits that exist only in memory. The idle timer, Windows locking and sleep all wait until a save succeeds, so an unlocked vault can stay open in that time. Ctrl+L and Lock now ask first, and Stay open is the default.
- Exported files aren't encrypted. The export dialog says so before writing anything.
- The Windows Hello key belongs to this PC's TPM. A new PC, or a reset Hello PIN, needs the recovery key once, and Hushpad then sets Hello up again.

## Building

Hushpad needs Rust 1.98 or later with the MSVC toolchain on Windows 10 or 11.

```
cargo build --release
```

The executable lands in `target\release\hushpad.exe`. `tools\build-installer.ps1` builds it and then the installer, which lands in `installer\Output`. That script needs Inno Setup 6, from `winget install JRSoftware.InnoSetup`. `cargo test` runs the unit tests, which cover the vault crypto, the markdown parser, the editing rules, search, tables, images and export.

Debug builds run beside an installed release copy without handing off to it. They keep their own vault in `%APPDATA%\Hushpad.Debug` and their own Windows Hello key, so testing never touches real notes. They also take a few extra switches:

- `--sample` opens a throwaway vault in the temp folder with sample notes, an image, and a note with the password `sample`.
- `--vault <dir>` uses another vault folder.
- `NM_SAMPLE_TAB`, `NM_SAMPLE_FIND` and `NM_SAMPLE_SETTINGS` pick the sample tab to open, run a search, or open settings.

Two scripts in `tools` drive a debug build with the sample vault. `memscan.ps1` locks Hushpad and searches its memory for note text, the recovery phrase (`-Recovery`) and a note password (`-Password <text>`), and `hotkey-timing.ps1` times showing and hiding. The checks that need a person, such as screen sharing, sleep and the erase setting, are in [docs/manual-checks.md](docs/manual-checks.md).

If Hushpad ever panics, it writes the message and source location to `hushpad-crash.txt` in the temp folder.

Windows Error Reporting can save a full memory dump of a crashed program. It does so only when a `LocalDumps` registry key is set, and the dump goes to `%LOCALAPPDATA%\CrashDumps`. Hushpad excludes the memory that holds the editor's note text from those dumps. Other copies of text, such as the clipboard, DirectWrite's layout data and a password field's scrambled text, are not excluded, so a dump can still hold some note text. Delete dumps you do not need, and do not share one.

Start Hushpad from a normal terminal or Explorer. Programs launched from inside an MSIX-packaged app, such as some editor and assistant terminals, can see a redirected copy of `%APPDATA%` and end up with a second, separate vault.

## Icon

The icon is the Locked with pen emoji from Microsoft's [Fluent Emoji](https://github.com/microsoft/fluentui-emoji), used under the MIT license in [assets/fluent-emoji/LICENSE](assets/fluent-emoji/LICENSE), on a dark rounded square. `assets/hushpad.svg` is the full-size logo, and `assets/hushpad-small.svg` gives the padlock more room for sizes up to 24 pixels. After changing either, rebuild `assets/hushpad.ico` with `python tools/make-icon.py`, which needs `cargo install resvg`.
