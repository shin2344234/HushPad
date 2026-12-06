# PRD: Hushpad

Written by /adopt on 2026-12-05 from `README.md`, `docs/manual-checks.md` and the code. The
README is a user manual written after the build, so most criteria here describe what the code does
today. Lines tagged `ASSUMPTION (from code)` have no doc behind them and wait for the grill to
confirm. Build status for each feature lives in `docs/adopt/inventory.md`.

## 1. Summary
Hushpad is a small Windows 11 notes app. A global shortcut shows and hides it, notes are markdown
that renders as you type in tabs, and they stay encrypted on disk until Windows Hello or a 24-word
recovery key unlocks them. [doc: README.md]

## 2. Users and roles
| Role | Who they are | What they need | Permissions |
|---|---|---|---|
| Owner | The one Windows account Hushpad is installed for [user: P0.23] | Fast private notes on this PC | Everything. There are no other roles [code: src/vault.rs] |

## 3. Core loop
1. Press Ctrl+Alt+N. Hushpad shows on the monitor and at the size it was left. [doc: README.md]
2. Windows Hello unlocks the vault if it is locked. [doc: README.md]
3. Type in a note. Markdown renders as you type, and the note saves 500 ms after typing stops. [doc: README.md]
4. Press Ctrl+Alt+N or Esc to hide. [doc: README.md]
5. The timer, Ctrl+L, or Windows locking or sleeping locks the vault. [doc: README.md]

## 4. Features (this release)

### F1: Global show/hide shortcut
- **Flow:** Ctrl+Alt+N anywhere. Visible and uncovered hides it. Covered brings it forward. Hidden shows it. Esc hides. [doc: README.md]
- **Edge cases:** The shortcut is taken by another app: `register_hotkey` returns false and settings shows it. [code: src/window.rs] [user: P0.28]
- **Acceptance criteria:**
  - [ ] Given Hushpad is hidden, when the shortcut is pressed, then it shows in front. [doc: README.md]
  - [ ] Given it is in view, when the shortcut is pressed, then it hides. [doc: README.md]
  - [ ] Given other windows cover it, when the shortcut is pressed, then it comes forward and stays shown. [doc: README.md]
  - [ ] Given a new shortcut is set in settings, then one press of it works and the old one does nothing. [doc: docs/manual-checks.md]

### F2: Single instance
- **Acceptance criteria:**
  - [ ] Given Hushpad is running, when it is launched again, then the running copy shows and no second process stays. [code: src/main.rs] [user: P0.28]

### F3: Tray icon and menu
- **Acceptance criteria:**
  - [ ] Given Hushpad is running, when the tray icon is left-clicked, then Hushpad shows or hides as it does with the shortcut. [doc: README.md]
  - [ ] Given Hushpad is running, when the tray icon is right-clicked, then a menu opens with the lock timer, Lock now, Settings and Exit. [doc: README.md]

### F4: Window placement and maximize
- **Acceptance criteria:**
  - [ ] Given Hushpad was left on a monitor at a size, or maximized, when it next opens (also after a restart), then it opens the same way. [doc: README.md]
  - [ ] Given the saved monitor is gone (for example a laptop undocked), when Hushpad opens, then it keeps the saved size and opens on the nearest monitor that still exists, moved and clamped to fit its work area. [user: P0.9] Today the code drops the saved placement instead. [code: src/window/placement.rs restore]
  - [ ] Given Hushpad is open, when F11 or the maximize button is used, then Windows maximizes or restores the window, so Win+Up and dragging to the top edge agree with them. [doc: README.md] [code: src/window.rs on_maximize_changed]
  - [ ] Given a placement was saved, then it lives in the registry and holds no note text. [code: src/window/placement.rs]

### F5: Notes in tabs
- **Acceptance criteria:**
  - [ ] Given the vault is unlocked, when Ctrl+T is pressed, then a new note opens. When Ctrl+W is pressed on an empty note, then it closes with no question. When Ctrl+W is pressed on a note with text, then Hushpad asks first, offering Move to library (the default), Delete and Cancel. [doc: README.md] [code: src/window.rs close_tab] [user: P0.46]
  - [ ] Given several notes are open, when Ctrl+Tab, Ctrl+PgUp or Ctrl+PgDn is pressed, then Hushpad switches notes. [doc: README.md]
  - [ ] Given a note has text, then its tab's title comes from that text, skipping image lines. [doc: README.md] [code: src/markdown.rs test titles]
  - [ ] Given only one note is open, when it is deleted, then one empty note is left. [code: src/window.rs close_tab] [user: P0.28]

### F6: Markdown that renders as you type
- **Acceptance criteria:**
  - [ ] Given a note is open, when headings, bold, italic, strikethrough, inline code, links, lists, tasks, quotes, fenced code or tables are typed, then they render while typing, with their markers hidden or dimmed. [doc: README.md] [code: src/markdown.rs tests]
  - [ ] Given the caret is on a line, then that line shows its raw markdown. [doc: README.md]
  - [ ] Given a note holds a table, then the table draws as a grid over its source text. [code: src/grid.rs]

### F7: Formatting shortcuts
- **Acceptance criteria:**
  - [ ] Given text is selected, when Ctrl+B, Ctrl+I, Ctrl+E or Ctrl+Shift+X is pressed, then bold, italic, code or strikethrough toggles on the selection. [doc: README.md] [code: src/autoformat.rs test wrap_toggles]
  - [ ] Given a note is open, when Ctrl+K is pressed, then a link is made. When Ctrl+1 to Ctrl+6 is pressed, then that heading level is set, and Ctrl+0 sets a plain paragraph. [doc: README.md]
  - [ ] Given the caret line holds a task, when Ctrl+Enter is pressed, then the task is checked or unchecked. [doc: README.md]

### F8: Editing rules for lists, tables and links
- **Acceptance criteria:**
  - [ ] Given the caret is in a bullet, numbered list, task, quote or table row, when Enter is pressed, then the item continues on the next line, with numbers incrementing and tasks unchecked. When Enter is pressed on an empty item, then the list ends. [doc: README.md] [code: src/autoformat.rs tests]
  - [ ] Given the caret is in a list item or table cell, when Tab or Shift+Tab is pressed, then the item indents or outdents, or the caret moves between cells. When Tab is pressed in the last cell, then a row is added. [doc: README.md] [code: src/autoformat.rs test tab_past_last_cell_adds_row]
  - [ ] Given the caret is in any line, when Shift+Enter is pressed, then the line breaks without continuing anything. [doc: README.md]
  - [ ] Given text is selected, when a URL is pasted over it, then the text becomes a link. [doc: README.md]

### F9: Find in this note
- **Acceptance criteria:**
  - [ ] Given a note is open, when Ctrl+F is pressed, then the find bar opens. When F3 or Shift+F3 is pressed, then the next or previous match is selected. [doc: README.md]
  - [ ] Given a match is selected, then the find bar shows its place, for example "3 of 7". When F3 is pressed on the last match, then the first match is selected. [user: P4.5] [code: src/window.rs, src/editor.rs find]
- **Edge cases:**
  - [ ] Given the search text has no match, when the user searches, then the find bar shows "No matches" and the selection does not move. [user: P4.5] [code: src/window.rs]

### F10: Search every open note
- **Acceptance criteria:**
  - [ ] Given notes are open, when Ctrl+Shift+F is pressed and text is typed, then every open note is searched, case-insensitive, and the results list in place of the editor. [doc: README.md] [code: src/window/find_all.rs]
  - [ ] Given a search runs, then nothing is written to disk. [code: src/window/find_all.rs]
- **Edge cases:**
  - [ ] Given an empty search box, then the list says "Type to search every open note." Given no hits, then it says "No matches in your open notes." [user: P4.5] [code: src/window/find_all.rs]
  - [ ] Given more than 50 hits in a note or 500 in all, then the list stops there and the summary starts with "First". [user: P4.5] [code: src/window/find_all.rs PER_NOTE, TOTAL]
  - [ ] Given a note is locked with its own password (F17), when every open note is searched, then that note is skipped. Given a note is in the library, then it is searched from the library panel (F33), not here. [user: P4.5] [code: src/window/find_all.rs]

### F11: Images
- **Acceptance criteria:**
  - [ ] Given a note is open, when a screenshot is pasted or an image file is dropped, then an `![image](nm:...)` line is added and the picture shows in its place. [doc: README.md]
  - [ ] Given the caret is on an image line, then the line shows its markdown. [doc: README.md]
  - [ ] Given a note has images, then their files on disk are encrypted. When no note uses an image any more, then its file is removed. [code: src/vault.rs tests]
- **Edge cases:**
  - [ ] Given a dropped or pasted file is not an image WIC can read, then it is skipped with "That file isn't an image Hushpad can show, so it was skipped." [user: P4.4] [code: src/window.rs]
  - [ ] Given a dropped file is over 200 MB, then it is skipped with "That file is over 200 MB, so it was skipped." [user: P4.4]
  - [ ] Given an image is over 20 MB, then it is stored re-encoded as PNG with its longest side at most 4096 px. Smaller images keep their original bytes. [user: P4.4] [code: src/images.rs KEEP_ORIGINAL_MAX, REENCODE_MAX_SIDE]
  - [ ] Given an image is shown, then it is decoded at most 2560 px on the longest side. [user: P4.4] [code: src/images.rs DECODE_MAX_SIDE, test large_images_decode_scaled_but_keep_their_size]

### F12: Encrypted vault and autosave
- **Data touched:** `vault.json`, `index.nm`, `notes\<id>.nm`, `images\<id>.nm` in `%APPDATA%\Hushpad`. [doc: README.md]
- **Acceptance criteria:**
  - [ ] Given notes are saved, then no vault file holds note text in the clear. [code: src/vault.rs test files_hold_no_plaintext]
  - [ ] Given one note file was copied over another, when Hushpad loads it, then it fails to decrypt and the wrong note does not show. [doc: README.md]
  - [ ] Given an older copy of a note file was restored, when Hushpad loads it, then a warning comes up. [doc: README.md]
  - [ ] Given a note is being typed in, when typing stops for 500 ms, then the note saves. Given a crash mid-write, then the file holds the old or the new version, never a mix. [doc: README.md]
- **Edge cases:** Save fails (disk full, antivirus holding a file, folder missing) [user: P4.1]:
  - [ ] Given a save fails, then a red bar in the window says the notes aren't saved yet, and Hushpad retries every 5 s until a save succeeds, which removes the bar. [user: P4.1]
  - [ ] Given a save is failing, when the lock timer runs out or Windows locks or sleeps, then Hushpad does not lock. [user: P4.1]
  - [ ] Given a save is failing, when Ctrl+L is pressed, then Hushpad asks whether to lock and lose the unsaved edits or stay open, with Stay open as the default. [user: P4.1]

### F13: First-run recovery key and Hello setup
- **Acceptance criteria:**
  - [ ] Given no vault exists, when Hushpad runs, then it shows a 24-word recovery key once, then asks Windows Hello to confirm. [doc: README.md]
  - [ ] Given a first run, when Windows Hello is not set up or enrolling fails, then a screen says Hushpad needs Windows Hello, with a button that opens Settings > Sign-in options and a Try again button. The notes screen does not open until Hello enrolls. [user: P9.7]

### F14: Windows Hello unlock
- **Acceptance criteria:**
  - [ ] Given Hushpad is locked, when it is unlocked, then Windows Hello asks, and its prompt opens on Hushpad's monitor in front of Hushpad. [doc: README.md] [doc: docs/manual-checks.md]
- **Edge cases:**
  - [ ] Given the Hello prompt is cancelled or fails, then Hushpad stays on the "Hushpad is locked" screen, shows Windows' reason in red, and offers "Unlock with Windows Hello" and "Use recovery key". The cancel does not count toward the F18 backoff. [user: P4.2] [code: src/screens.rs, src/window/session.rs Work::Hello]

### F15: Recovery key unlock
- **Acceptance criteria:**
  - [ ] Given Hello can't unlock, for example on a new PC or after a PIN reset, when the recovery key is entered, then the vault unlocks and Hushpad sets Hello up again. [doc: README.md]
  - [ ] Given a recovery phrase with a typo, when it is entered, then it fails its checksum and doesn't count as a wrong try. [doc: docs/manual-checks.md]

### F16: Locking
- **Acceptance criteria:**
  - [ ] Given Hushpad is unlocked, when Ctrl+L is pressed, then it locks. Given a lock timer of N seconds, when no key press or click reaches Hushpad, then it locks between N and N+1 seconds after the last one. Using other apps doesn't reset the timer. [doc: docs/manual-checks.md]
  - [ ] Given the lock on Windows lock or sleep setting is on, when Win+L or sleep happens, then Hushpad locks. Given it is off, then Hushpad stays unlocked. [doc: docs/manual-checks.md]
  - [ ] Given notes are open, when Hushpad locks, then it drops every key, overwrites editor text and destroys the editors. [doc: README.md] [code: tools/memscan.ps1] Undo history is the one thing kept, as ciphertext only (F31, P9.3).
  - [ ] Given text was typed in a note, when Hushpad locks, then `tools/memscan.ps1` finds no copy of typed note text anywhere in the Hushpad process, including memory RichEdit freed. [user: P0.10] Today it finds 3 copies (R-3).

### F17: Note passwords
- **Acceptance criteria:**
  - [ ] Given a note is open, when its tab menu is used, then the note can get a password, be locked again, and lose its password. [doc: README.md]
  - [ ] Given a note has a password, when the vault unlocks, then the note stays locked, and it opens with its password or the recovery key. [doc: README.md] [doc: docs/manual-checks.md]

### F18: Wrong-key backoff and erase
- **Acceptance criteria:**
  - [ ] Given a wrong recovery key or wrong note password, when it is entered, then Hushpad waits 1 s, then 2, 4 and so on up to 5 minutes for each further wrong try, and the count survives a restart. [doc: README.md] [doc: docs/manual-checks.md]
  - [ ] Given wrong tries were counted, when the right key is entered, then the count resets. [doc: docs/manual-checks.md]
  - [ ] Given erase after N is set, when the Nth wrong recovery key in a row is entered, then the vault is erased and Hushpad starts over with setup. [doc: docs/manual-checks.md]

### F19: Export
- **Acceptance criteria:**
  - [ ] Given a note is open, when Export is chosen from the tab menu, then Hushpad warns that the file isn't encrypted before writing anything. [doc: README.md]
  - [ ] Given a note has images, when it is exported, then the images land in a folder beside the .md file and its links work. [code: src/window/export.rs test images_land_beside_the_file_with_working_links]
- **Edge cases:**
  - [ ] Given the chosen file exists, when saving, then Windows asks before overwriting it. [user: P4.3] [code: src/window/export.rs OFN_OVERWRITEPROMPT]
  - [ ] Given any write fails partway (disk full, no permission), then Hushpad deletes the image files and images folder this export created and shows "The note couldn't be exported: <reason>. Nothing was left behind." [user: P4.3]

### F20: Settings page
- **Acceptance criteria:**
  - [ ] Given Hushpad is unlocked, when the gear is clicked or Ctrl+, is pressed, then settings opens with the lock timer (30 s to never), lock on Windows lock or sleep, hide from screenshots, start at sign-in, the shortcut, and erase after N wrong keys. [doc: README.md]
  - [ ] Given settings is open, when Esc or Done is pressed, then it closes. [code: src/window/settings.rs]
  - [ ] Given settings is open, then it has a "Wrap long lines" switch, on by default, that controls line wrap in the F31 editor. [user: P9.6]
  - [ ] Given a vault was saved before a setting existed, when Hushpad loads it, then it still loads. [code: src/vault.rs test headers_from_before_new_settings_still_load]

### F21: Hide from screen capture
- **Acceptance criteria:**
  - [ ] Given hiding is on, when Teams or Discord shares the screen or Win+Shift+S captures it, then note text never shows. Given hiding is off, then Hushpad appears. [doc: docs/manual-checks.md]

### F22: Private clipboard
- **Acceptance criteria:**
  - [ ] Given text is copied from Hushpad, then it pastes normally and stays out of Win+V history. When 30 s pass and no other app has replaced it, then it is cleared. [doc: docs/manual-checks.md]

### F23: Migration from Note Master
- **Acceptance criteria:**
  - [ ] Given a `%APPDATA%\NoteMaster` folder exists, when Hushpad first starts after the rename, then it moves the folder once, and unlocking keeps the old Hello key until Hello is set up again. [doc: README.md] [code: src/vault.rs test old_vault_folder_moves_once]
  - [ ] Given an old Note Master copy is running, when Hushpad starts, then it refuses to start. [code: src/main.rs]

### F24: Installer and uninstaller
- **Acceptance criteria:**
  - [ ] Given the installer runs, then it installs per user into `%LOCALAPPDATA%\Programs\Hushpad` with no admin prompt, adds a Start menu entry and optionally starts Hushpad hidden at sign-in. [doc: README.md]
  - [ ] Given Hushpad is running, when the installer runs, then it waits for Hushpad to exit. [doc: docs/manual-checks.md]
  - [ ] Given Hushpad is installed, when it is uninstalled, then the sign-in entry and saved position are removed and the uninstaller asks about notes with No as the default. When the uninstall is silent, then the notes are kept. [doc: README.md]

### F25: Debug builds and test scripts
- **Acceptance criteria:**
  - [ ] Given a debug build, when it runs, then it uses `%APPDATA%\Hushpad.Debug` and its own Hello key, and it runs beside a release copy. [doc: README.md]
  - [ ] Given a debug build, when it runs with `--sample`, `--vault <dir>` or the `NM_SAMPLE_*` variables, then each works. [doc: README.md]

### F26: Crash log
- **Acceptance criteria:**
  - [ ] Given Hushpad is running, when it panics, then the panic's message and location, never note text, are written to `%TEMP%\hushpad-crash.txt`. [doc: README.md] [code: src/main.rs]

### F27: Size and memory targets
- **Acceptance criteria:**
  - [ ] Given a release build, then the exe is about 941 KiB (964,096 bytes on 2026-12-05), and the README states the measured size. [code: target/release/hushpad.exe] [user: P0.1, drift D1]
  - [ ] Given the v1.0.0 release build sits in the tray, when its private memory is measured, then the README states that number. No budget applies. [user: P0.29]

### F28: Drag tabs to reorder
Kept in v1 by the user (P0.2). It was in the code before any doc.
- **Acceptance criteria:**
  - [ ] Given tabs are open, when a tab is pressed and the mouse moves past a small threshold, then a drag starts. When a tab is pressed without movement, then it is only selected. [user: P0.32] [code: src/window.rs DRAG_THRESHOLD]
  - [ ] Given a tab is being dragged, then it moves to the slot under the pointer and stays the active tab. When the pointer is past either end, then the tab clamps to the first or last slot. [user: P0.32] [code: src/tabs.rs slot_at, test drag_slots]
  - [ ] Given tabs were reordered, then the new order is saved to the vault. When Hushpad locks or restarts, then the order comes back. [user: P0.32] [code: src/window.rs order_dirty]
  - [ ] Given several tabs are open, when Ctrl+Shift+PgUp or Ctrl+Shift+PgDn is pressed, then the current tab moves one slot left or right, and the order saves the same way. [user: P0.32] Today the Shift is ignored and these switch tabs. [code: src/window.rs]

### F29: Close (x) and new (+) buttons on the tab strip
Kept in v1 by the user (P0.3). It was in the code before any doc.
- **Acceptance criteria:**
  - [ ] Given the tab strip shows, when the + button to the right of the tabs is clicked, then a new empty note opens, the same as Ctrl+T. [user: P0.33] [code: src/tabs.rs plus_rect, test buttons_sit_right_of_the_tab_area]
  - [ ] Given a tab, when its x button is clicked, then it goes through the same path as Ctrl+W, with no question for an empty note, and Move to library (the default), Delete or Cancel for a note with text. [user: P0.33, P0.46] [code: src/tabs.rs close_rect]
  - [ ] Given the x button is pressed, when the mouse is released over the same button, then the x acts. When the mouse is dragged away before release, then nothing happens. [user: P0.33] [code: src/window.rs Press::Close]

### F30: Click a task box, Ctrl+click a link
Kept in v1 by the user as the code has it (P0.4). It was in the code before any doc.
- **Acceptance criteria:**
  - [ ] Given a note holds a task box, when the box gets a plain click, then it toggles between `[ ]` and `[x]`, and the change autosaves like typed text. [user: P0.49] [code: src/editor.rs toggle_task_at]
  - [ ] Given a note holds an `http://`, `https://` or `mailto:` link, when it is Ctrl+clicked, then it opens with the default handler. Given a link with any other scheme, when it is Ctrl+clicked, then nothing happens. [user: P0.49] [code: src/window.rs open_url]
  - [ ] Given a note holds a link, when it gets a plain click, then the click only places the cursor. [user: P0.49] [code: src/window.rs on_editor_click]

### F31: Hushpad's own editor control
Added to v1 by the user to remove the RichEdit residue (P0.10 to P0.12, D-012). v1 waits for it.
- **Flow:** The editor fills each note tab in the main window, replacing the RichEdit child window in `src/editor.rs`. Keys and characters come in through WM_KEYDOWN and WM_CHAR, the text lives in Hushpad-owned buffers, DirectWrite shapes it and Direct2D draws glyph runs (D-015), and the 500 ms autosave reads it as today (F12). [user: P0.11, P9.1, P9.8]
- **Acceptance criteria:**
  - [ ] Given a note is open, then it is edited in a control Hushpad owns, and `Msftedit.dll` is not loaded in the process. [user: P0.11]
  - [ ] Given a buffer holds note text, including undo history and the clipboard staging copy, when it is freed or resized, then it is overwritten first. [user: P0.10]
  - [ ] Given text was typed, when Hushpad locks, then `tools/memscan.ps1` finds no copy of the typed text in the process. [user: P0.10]
  - [ ] Given the new control is in place, when the criteria of F6 to F11, F22 and F30 are run, then every one passes again. [user: P0.12]
  - [ ] Given a note is open, when text is typed, then it arrives as finished characters through WM_CHAR. When the Win+. emoji panel sends characters, then they go into the note. The editor shows no IME composition window and registers no TSF text store. [user: P9.1]
  - [ ] Given edits were made in a tab, then that tab has its own undo history of about 100 steps, with typing grouped by word. When Ctrl+Z is pressed, then the last step undoes, and when Ctrl+Y is pressed, then it redoes. [user: P9.2]
  - [ ] Given edits were made in a tab before a lock, when Hushpad unlocks and Ctrl+Z is pressed in that tab, then those edits undo. While locked, no plaintext copy of the history is in memory. [user: P9.2]
  - [ ] Given tabs have undo history, when Hushpad locks, then it encrypts each tab's history under the vault key, keeps the ciphertext in memory and wipes the plaintext. When Hushpad unlocks, then it decrypts the history. When Hushpad quits, then the history is dropped, and the vault file format does not change. [user: P9.3]
  - [ ] Given a note is open, when text is selected, then Shift+arrows, Ctrl+Shift+arrows by word, Shift+Home and Shift+End, mouse drag, Shift+click to extend, double-click for a word, triple-click for a paragraph and Ctrl+A for the whole note all work. [user: P9.4]
  - [ ] Given a note is open, when the mouse drags with Alt held, then a rectangle of text across lines is selected. [user: P9.4]
  - [ ] Given text is selected, when it is dragged, then it moves. When it is dragged with Ctrl held, then it is copied. [user: P9.4]
  - [ ] Given text is selected, when Ctrl+C or Ctrl+X is pressed, then the selection goes on the clipboard through the F22 private path and pastes into any other app. Given plain text was copied in any other app, when Ctrl+V or Shift+Insert is pressed, then it pastes at the caret. [user: P9.9]
  - [ ] Given Hushpad text is dragged, when it is dropped inside a note or on another Hushpad tab, then it lands there. When it is dropped on another app, then nothing happens. Given text is dragged in from another app, when it is dropped, then it is inserted at the drop point. [user: P9.5]
  - [ ] Given wrap is on, which is the default, then lines wrap at the window edge. When the "Wrap long lines" switch on the settings page is turned off, then lines stop wrapping and the editor shows a horizontal scrollbar. The setting is remembered. [user: P9.6]
  - [ ] Given a note is open, with wrap on or off, when the mouse wheel turns, then the editor scrolls by the Windows lines-per-notch setting. When the user types, then the caret stays in view. [user: P9.6]

### F32: High contrast
Added to v1 by the user (P0.20). The code reads no high-contrast setting today.
- **Acceptance criteria:**
  - [ ] Given a Windows high-contrast theme is on, when Hushpad draws, then the tab strip, find bar, settings page, lock screen and editor use the theme's system colors. [user: P0.20]
  - [ ] Given Hushpad is running, when high contrast is turned on or off, then Hushpad updates right away, without a restart. [user: P0.50]

### F33: Library
The library holds notes closed from the tab strip but kept, in folders. It is part of the encrypted vault, not a separate store. [user: P0.35]
Added to v1 by the user (P0.33, P0.34), with full folder management and search. Flow and criteria worked out in P0.35 to P0.48.
- **Flow:** Right-click a tab, choose "Move to library...", type a name in the dialog, pick or add a shelf, OK: the tab closes and one index write records the note on its shelf. Later, the open-book button or Ctrl+O opens the panel on the right of the main window. Search or arrow to the note, then double-click or Enter: the note leaves the library and opens as a tab. [user: P0.36, P0.40 to P0.43, P9.11]
- **Acceptance criteria:**
  - [ ] Given a tab, when it is right-clicked, then the menu offers a way to put the note away under a name, which closes the tab without deleting the note. [user: P0.33]
  - [ ] Given notes were put away, then they live in a folder structure the user can manage, and they can be found and reopened later. [user: P0.33, P0.34]
  - [ ] Given a tab, when "Move to library..." is chosen, then Hushpad asks for a name and a shelf (a folder in the library), then closes the tab. [user: P0.36]
  - [ ] Given a shelf, when a shelf is added inside it, then shelves nest to any depth, like folders in Explorer. [user: P0.37]
  - [ ] Given "Move to library..." is chosen, when the dialog opens, then the name is empty and must be filled in, and the shelf used last is selected, or the top of the library when none has been used. [user: P0.38, P0.48]
  - [ ] Given the dialog is open, then it shows the shelf tree with a "New shelf" button. When the button is clicked, then a shelf is added inside the selected one, ready to name. [user: P0.38]
  - [ ] Given the dialog is open, when OK is pressed with a name already used on the chosen shelf, then the dialog stays open with a message that the name is taken, and nothing is overwritten. Names compare without regard to case. [user: P0.39, P0.48]
  - [ ] Given Hushpad is unlocked, when the open-book button just left of the settings gear is clicked or Ctrl+O is pressed, then the library panel opens or closes. [user: P0.40, P0.41, P0.43] [user: P0.48]
  - [ ] Given a note is in the library, when it is opened, then it moves out into a tab, so only one copy exists. When it is moved back, then its old shelf and name are offered. [user: P0.41]
  - [ ] Given the library is opened, then it shows as a panel on the right side of the Hushpad window with the shelf tree and its notes, and a note can be opened from it. [user: P0.42]
  - [ ] Given the panel is open, when a note is double-clicked or Enter is pressed on the selected one, then that note opens. When the arrow keys are pressed, then the selection moves through the tree. [user: P0.43]
  - [ ] Given an item is selected in the panel, when F2, Del or Ctrl+Shift+N is pressed, or the same command is chosen from the right-click menu, then the item is renamed, deleted, or gets a new shelf inside it. [user: P0.44]
  - [ ] Given a note or shelf in the panel, when it is dragged onto another shelf, or cut with Ctrl+X and pasted there with Ctrl+V, then it moves there. When that shelf holds the same name, then Hushpad asks to rename. [user: P0.44, P0.48]
  - [ ] Given a shelf, when it is moved into itself or one of its own shelves, then the move is refused. [user: P0.48]
  - [ ] Given a note is selected, when it is deleted, then Hushpad asks to confirm. Given a shelf holds anything, when it is deleted, then Hushpad asks with a count ("Delete Work and its 12 notes? This can't be undone.") and Yes deletes all of it. [user: P0.44]
  - [ ] Given the panel is open, when text is typed in the search box at its top, then it matches note names, shelf names and note text. A note with its own password (F17) matches by name only. [user: P0.45]
  - [ ] Given the panel lists notes, then each shows its name only. When the pointer rests on one, then a tooltip shows the date it was put away. [user: P0.45]
  - [ ] Given the library holds shelves and notes, then shelf names, note names and the shelf tree are stored encrypted in the vault like note text, and nothing about the library is readable on disk. [user: P0.47]
  - [ ] Given the panel is open, when Hushpad locks, then the panel closes and its names and search text are cleared from memory, as locking does for note text. [user: P0.47]
  - [ ] Given the library is empty, when the panel opens, then it shows a message saying a note can be put here from its tab's right-click menu. [user: P0.47]
  - [ ] Given one tab is open, when it is moved to the library, then one new empty note is left. [user: P0.47]
  - [ ] Given a note has its own password (F17), when it is moved to the library, then it keeps the password, and opening it asks for that password. [user: P0.47]
- **Edge cases:**
  - [ ] Given a library action (move in or out, rename, new shelf, move, delete) whose index write fails, then nothing changes on screen and a message says "The library couldn't be saved: <reason>. Nothing was moved." [user: P4.6]

## 5. Non-functional requirements
- Platforms: Windows 11 x64 only for v1. [user: P0.13] The installer's `MinVersion=10.0` must rise to Windows 11 (10.0.22000). [code: installer/hushpad.iss]
- Performance: hotkey show under 1 ms to visible on the debug build. [code: tools/hotkey-timing.ps1]
- Offline / sync: offline only, no network, no sync. [user: P0.28]
- Security and privacy: see the README's threat model.
- Accessibility: every action works from the keyboard, and the app follows Windows high-contrast colors (F32). Screen readers are LATER, and the README says so. [user: P0.20] Tab reordering (F28) gets Ctrl+Shift+PgUp and Ctrl+Shift+PgDn. [user: P0.32]
- Localization: English only. [user: P0.28]

## 6. Business
- Monetization / pricing: free, released publicly. [user: P0.16] Channel, signing and support are in section 7 (D-013).
- Competitors and how this differs: positioned as hardened private notes. [user: P0.18] Against Joplin (plaintext local database), Obsidian (plain files) and Notepad++ (plain files, backup copies), Hushpad encrypts the whole vault at rest. Against Standard Notes, which also encrypts locally and has sync, phone apps and published audits, Hushpad offers a TPM-held key unlocked by Windows Hello, capture hiding, a clean clipboard, a lock timer and wiped memory, in one native exe. Sources in interview log P0.17.
- Success metric for v1: 30 days after v1 is tagged, the user's private notes have moved from Notepad++ into Hushpad, and no new private note file was saved from Notepad++ in those 30 days, judged by file modified dates. [user: P0.14, P0.15]

## 7. Release
- What "shipped" means: `hushpad-setup-<version>.exe` from `tools\build-installer.ps1`. [doc: README.md]
- Analytics and error reporting: none, only the local crash log. [code: src/main.rs]
- Version: 1.0.0, tagged `v1.0.0`. `Cargo.toml` (0.1.0 today) and the installer name follow it. [user: P0.21]
- Distribution: GitHub Releases. The exe and the installer are signed with the same Azure Trusted Signing account as the Crimson Desert mods (D-013). [user: P0.22]
- README: explains that a Hushpad note never needs a file name or a save, the same as an unsaved Notepad++ tab, and that unlike Notepad++'s session backup the copy on disk is encrypted. It also says Notepad++'s backup folder holds plain-text copies after notes move over. [user: P0.31]
- Support: GitHub Issues with a template that asks for the crash log and warns against pasting note text. Private vulnerability reporting for security flaws. [user: P0.22]

## 8. Open questions
See `docs/idea/interview-log.md`.
- Scale: no estimate of users at launch or after 6 months. Hushpad is offline with no server, so the number changes support load only, not the build. (Readiness item 24, yellow.)
