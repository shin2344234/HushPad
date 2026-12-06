# Architecture: Hushpad

Written by /adopt on 2026-12-05 from the code. Per-feature file lists are in the code map in
`docs/adopt/inventory.md`.

## Stack
| Layer | Choice | Why (link DECISIONS.md entry) |
|---|---|---|
| Client | Rust 2024 edition (rustc 1.98), Win32 through the `windows` 0.62 crate, RichEdit (`Msftedit.dll`) as the editor today, to be replaced by Hushpad's own editor control in v1 (D-012) that shapes text with DirectWrite and draws glyph runs through Direct2D (D-015); the rest of the UI draws with GDI. WIC for images [code: Cargo.toml, src/main.rs] | D-001, D-002, D-005, D-012, D-015 |
| Backend / API | None. Single process, no network [code: Cargo.toml has no network crate] | D-001 |
| Database | Encrypted files in `%APPDATA%\Hushpad`. Window placement in `HKCU\Software\Hushpad` [code: src/vault.rs, src/window/placement.rs] | D-003, D-008 |
| Auth | Windows Hello via `KeyCredentialManager`, BIP-39 recovery key, optional per-note password [code: src/hello.rs, src/vault.rs] | D-003, D-004 |
| Hosting / deploy | Inno Setup 6 per-user installer [code: installer/hushpad.iss] | D-008 |
| Build and test (local, no GitHub Actions) | `cargo build --release`, `cargo test`, `tools\build-installer.ps1`, `tools\memscan.ps1`, `tools\hotkey-timing.ps1`, manual checks in `docs/manual-checks.md` | D-009 |

## Components
```mermaid
flowchart LR
  main[main.rs: single instance, message loop, input to lock timer] --> window
  window[window.rs: main window, tab strip, find bar, menus] --> session[window/session.rs: setup, unlock, lock, save, timer]
  window --> settings[window/settings.rs]
  window --> notelock[window/note_lock.rs]
  window --> findall[window/find_all.rs] --> search[search.rs]
  window --> export[window/export.rs]
  window --> placement[window/placement.rs] --> registry[(HKCU registry)]
  window --> tray[tray.rs]
  window --> tabs[tabs.rs]
  window --> editor[editor.rs: one RichEdit per note]
  editor --> markdown[markdown.rs: pulldown-cmark to styled ranges]
  editor --> grid[grid.rs: tables]
  editor --> images[images.rs: WIC]
  window --> autoformat[autoformat.rs: Enter, Tab, shortcuts]
  window --> clipboard[clipboard.rs]
  session --> vault[vault.rs: crypto and files] --> disk[(%APPDATA%\Hushpad)]
  session --> hello[hello.rs: Windows Hello]
  session --> screens[screens.rs: setup, lock, panels]
```

## Data model
### Vault header (`vault.json`)
- Fields: format version, sealed copies of the vault key (Hello, recovery), escrow public key, settings, failed-unlock counter. No note text. [doc: README.md]
- Authentication (HP-80, D-030, D-031): a tag keyed from the vault key covers format, `index_version`, settings and the escrow public key, and unlock fails when it does not match. 1.0.0 candidate vaults have no tag. The first unlock tags them, and `authed` in `index.nm` stops the tag being stripped later. The recovery counter is sealed under a key derived from the Hello wrapping key, and the Hello wrap uses the AAD `wrap:hello:2` once it holds the seal. Settings changed on the lock screen wait in memory until the next unlock. Without Hello, recovery counts wrong keys in the plain `failures` field and deletes the vault folder at the third.
- Who can read / write: Hushpad only. Plain JSON, the key copies are sealed.
- Retention / deletion: deleted by the delete-after-N setting or the uninstaller on Yes.

### Index (`index.nm`)
- Fields: tab order, each note's version number, the images each note uses, the password lock of protected notes. Encrypted with the vault key. [doc: README.md]
- Relationships: lists every note and image.
- Library (F33): the index also holds the shelf tree (id, name, parent shelf) and, for each put-away note, its name, shelf and put-away date, plus the last-used shelf. A note is either in the tab order or in the library, never both. Moving a note between them is one atomic index write. A note opened from the library keeps its old name and shelf so moving it back can offer them. [user: P9.11, P0.41, P0.47]

### Note (`notes\<id>.nm`)
- Fields: markdown text, version number. XChaCha20-Poly1305, file id as associated data. Protected notes use their own key, sealed by password (Argon2id) and by an X25519 escrow key the recovery key opens. [doc: README.md]
- Relationships: owns images.
- Retention / deletion: deleted by Ctrl+W or the tab menu after a confirm, or from the library panel (with its shelf, after a count confirm).

### Image (`images\<id>.nm`)
- Fields: PNG bytes, encrypted with the key of the note it belongs to. [doc: README.md]
- Retention / deletion: removed when no note uses it. [code: src/vault.rs remove_orphan_images]

### Window placement (registry)
- Fields: normal rectangle, maximized flag. No note text. [code: src/window/placement.rs]

### Crash log (`%TEMP%\hushpad-crash.txt`, F26)
- Fields: panic message and source location. Never note text. [doc: README.md] [code: src/main.rs log_panics]
- Who can read / write: Hushpad writes it. The user attaches it to GitHub issues (D-013).
- Retention / deletion: overwritten by the next panic. Windows temp cleanup removes it.

### Exported note (user-chosen `<name>.md` and `<name> images\`, F19)
- Fields: the note's markdown in plain text, and its images as plain files. [code: src/window/export.rs]
- Who can read / write: anyone who can open the folder. Outside the vault on purpose, after a warning.
- Retention / deletion: the user's. A failed export removes what it wrote (P4.3).

### Undo history (memory only, F31)
- Fields: per tab, about 100 steps. Plaintext while unlocked. At lock it is encrypted under the vault key and kept as ciphertext in memory. Never written to disk, gone when Hushpad exits. A password note's history is sealed under the vault key, not the note password, while Hushpad is locked, and it is dropped at the next unlock (HP-89). [user: P9.2, P9.3]

### Settings
- The "Wrap long lines" switch (F20, F31) joins the settings in the vault header. [user: P9.6]

## External services
| Service | Used for | Cost at v1 scale | Failure plan |
|---|---|---|---|
| Windows Hello (OS) | Unlock | None | Recovery key [doc: README.md] |
| Azure Trusted Signing | Signing `hushpad.exe` and the installer (D-013) | No new cost, it is the account the Crimson Desert mods already pay for. [user: P9.12] | Release waits; an unsigned build is not published [user: P0.22] |
| GitHub Releases, Issues, private vulnerability reporting | Distribution and support (D-013) | None | None needed at v1 scale [user: P0.22] |

## Environments and secrets
- Environments: release (`%APPDATA%\Hushpad`) and debug (`%APPDATA%\Hushpad.Debug`, own Hello key, `--sample` temp vault). [doc: README.md]
- Secrets live in: none in the repo. The vault key exists only sealed on disk and in memory while unlocked.

## Build skeleton (first tasks)
Exists: `cargo build --release` (passes, 2026-12-05), `cargo test` (73 passed, 1 ignored), `cargo build` then `tools\hotkey-timing.ps1` and `tools\memscan.ps1` (both pass). The installer builds with `tools\build-installer.ps1`, not re-run during adoption.
