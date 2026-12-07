# Inventory: Hushpad

Written by /adopt on 2026-12-05. What the app is today, with evidence, against what the design docs
say it should be. /plan-tasks reads the status table; /next reads the code map.
Update a row when a task changes it. Do not rewrite the history at the bottom.

## Sources
See `docs/adopt/sources.md` for every design doc read and the conflicts between them. The only
design docs are `README.md` and `docs/manual-checks.md`, both written after the code, so "Missing"
is unlikely and most of the gap is in what nobody has checked by hand yet.

## Build and run
| Command | Result | First error, if any |
|---|---|---|
| `cargo test --offline` | pass: 73 passed, 1 ignored (`vault::tests::recovery_kdf_timing`), 0 failed, 0 warnings | |
| `cargo build --release --offline` | pass in 43 s, 0 warnings. `target/release/hushpad.exe` is 964,096 bytes | |
| `cargo build --offline` then `tools\hotkey-timing.ps1` | pass. 10 rounds on the debug sample: visible after 0.12 ms median, UI thread done after 6.20 ms median (7.93 ms max), hidden after 0.24 ms median | |
| `tools\memscan.ps1` | pass, run three times. Debug sample started and showed 3 editors. With no typing (sample tab 1, then `NM_SAMPLE_TAB=2`), no note text was left in private memory 1.5 s and 11.5 s after locking, and the editor count went to 0. With `-Type " Zebra crossing at noon"`, the typed text was gone after locking but 3 UTF-16 copies of the on-screen note's text stayed, which is the RichEdit limit README.md already describes. Private bytes 3.3 to 3.7 MB | |
| `tools\build-installer.ps1` | not run. `installer\Output\hushpad-setup-0.1.0.exe` exists from 16 October; rebuilding needs Inno Setup and was not needed to judge the code | |
| `docs/manual-checks.md` | not run. Every check needs a person, Windows Hello, a second device or a sign-out | |

## Feature status
Feature IDs are new. The README has none.

| ID | Feature | Status | Evidence | What is missing |
|---|---|---|---|---|
| F1 | Global show/hide shortcut (Ctrl+Alt+D): hides if in view, brings forward if covered, Esc hides | Built | `src/window.rs` `register_hotkey`, `toggle`, `is_covered`; `tools/hotkey-timing.ps1` run on 2026-12-05 toggled 10 times without a miss | The covered-window case has no automated check |
| F2 | Single instance: a second launch shows the running one | Built | `src/main.rs` mutex and `WM_SHOW_REQUEST` | Run 2026-12-05 (HP-3): a second launch of the debug build exited with code 0, one process stayed, and its window was visible and in front. Release build and tray-hidden case not run |
| F3 | Tray icon: left click toggles, menu with lock timer, Lock now, Settings, Exit | Built | `src/tray.rs`, `src/window.rs` `WM_TRAY` handling | Run 5 December 2026 on the debug sample: real mouse clicks on the tray icon toggle the window and bring it to the front; the right-click menu lists Show or hide, Lock now, Settings, Lock after (submenu) and Exit |
| F4 | Window placement remembered (monitor, size, maximized), F11 and button maximize through Windows | Partial (tested in part) | `src/window/placement.rs` test `text_round_trips_and_rejects_junk`; `src/window.rs` `toggle_maximized` | Only the registry text format is tested; restoring onto the right monitor is unchecked. When the saved monitor is gone, `restore` keeps the saved size and moves onto the nearest monitor, clamped to its work area (HP-41, test `clamp_moves_a_gone_monitors_window_into_the_work_area`). The live move on a real unplugged monitor is unchecked |
| F5 | Notes in tabs: Ctrl+T new, Ctrl+W delete with a confirm, Ctrl+Tab/PgUp/PgDn switch, titles from note text | Partial | `src/tabs.rs` 4 tests, `src/markdown.rs` test `titles`, `src/window.rs` `new_tab`, `close_tab`, `cycle` | Close confirm done (HP-48): `close_tab` asks Move to library (default), Delete, Cancel; `tools/checks.ps1 -Only close` 8 PASS |
| F6 | Markdown that renders as you type: headings, bold, italic, code, strike, links, lists, tasks, quotes, fenced code, tables drawn as grids, raw markdown on the caret line | Built | `src/markdown.rs` 16 tests, `src/editor.rs` 2 tests, `src/grid.rs` | Rendering itself is only checked by eye Rerun on the F31 control (HP-34): see `docs/f31-rerun.md`. |
| F7 | Formatting shortcuts: Ctrl+B/I/E/Shift+X, Ctrl+K link, Ctrl+1 to 6 and Ctrl+0, Ctrl+Enter task toggle | Built | `src/autoformat.rs` tests `wrap_toggles`, `links`, `headings`; `src/editor.rs` `toggle_task_on_caret_line` | Rerun on the F31 control (HP-34): see `docs/f31-rerun.md`. |
| F8 | Editing rules: Enter continues lists, numbers, tasks, quotes, table rows; empty item ends; Tab indents or moves cells; Shift+Enter plain break; URL pasted over a selection makes a link | Built | `src/autoformat.rs` 20 tests (`bullets_continue_and_end`, `tab_moves_through_cells`, `shift_enter_is_plain`, `links` and more) | Rerun on the F31 control (HP-34): see `docs/f31-rerun.md`. |
| F9 | Find in this note: Ctrl+F, F3, Shift+F3 | Verified on the F31 control (HP-36), highlight repaints at once (HP-75) | `src/window.rs` `open_find`, `find_step`; `src/editor.rs` `find`, `count_matches`; new control: `Document::find`, `count_matches`, `select_and_reveal` in `src/editor/doc.rs` (D-315, HP-30; `window.rs` calls them in HP-32), repaint through `control::select_and_reveal` (HP-75) | New control: 5 tests in `doc.rs`. Rerun on the F31 control (HP-34): see `docs/f31-rerun.md`. |
| F10 | Search every open note: Ctrl+Shift+F with a results list | Built | `src/search.rs` 5 tests; `src/window/find_all.rs`; new control: `Document::search_units`, `selection_units`, `select_and_reveal` (D-315, HP-30) | Results list UI not run Rerun on the F31 control (HP-34): see `docs/f31-rerun.md`. |
| F11 | Images: paste a screenshot or drop a file, `nm:` reference line, encrypted on disk, shown in place | Partial | `src/images.rs` 3 tests, `src/vault.rs` tests `images_round_trip_and_orphans_get_removed`, `image_files_hold_no_plaintext` | Paste and drop not run. Drop of a file over 200 MB shows "That file is over 200 MB, so it was skipped." (HP-42, `images::load_drop`, `skip_message`, tests `load_drop_classifies_files`, `skip_messages`). Pasting a copied file is not handled by `on_paste`, which takes only bitmaps Rerun on the F31 control (HP-34): see `docs/f31-rerun.md`. |
| F12 | Encrypted vault: XChaCha20-Poly1305, file id as associated data, version numbers warn on rollback, atomic writes, save 500 ms after typing stops | Partial | `src/vault.rs` tests `files_hold_no_plaintext`, `tampered_or_swapped_notes_are_hidden_not_lost`, `rolled_back_note_warns`, `crash_between_note_and_index_write_keeps_the_newer_note`; `SAVE_DELAY_MS` in `src/window.rs` | Red not-saved bar and 5 s retry built and run on the debug sample vault (`session.rs` `save_next`, `paint_save_bar`; test `failing_saves_show_the_bar_and_retry_every_5_s_until_one_works`). Missing (P4.1, HP-8): a failing save must block timer and Windows locks and make Ctrl+L ask first. Today `session.rs` `lock` wipes tabs after a failed save |
| F13 | First run: 24-word recovery key shown once, then Windows Hello set up; a needs-Hello screen when enroll fails or is cancelled | Built (unverified) | `src/window/session.rs` `setup_screen`, `begin_setup`, `retry_hello`, `setup_next` (tests); `src/screens.rs` `Screen::NeedsHello`; `src/vault.rs` `create` | Screens not run; needs the main lane with Hello (D-200) |
| F14 | Windows Hello unlock (TPM key signs a fixed challenge, SHA-256 of the signature wraps the vault key) | Built (unverified) | `src/hello.rs`; `src/vault.rs` test `hello_and_recovery_unwrap_the_same_key` covers the wrapping, not Hello itself | Hello prompt not run; manual check "Windows lock and sleep" step 4 |
| F15 | Recovery key unlock (BIP-39, Argon2id 256 MiB, 3 passes), sets Hello up again afterwards | Built | `src/vault.rs` tests `recovery_key_opens_and_wrong_key_fails`, `set_hello_replaces_the_old_copy`, `real_kdf_params_are_valid`; field in `src/window.rs` `create` (single-line password style, D-032), checked by `tools\memscan.ps1 -Recovery` | |
| F16 | Locking: Ctrl+L, inactivity timer, Windows lock or sleep; drops keys, overwrites editor text, destroys editors | Verified (memscan, F31 control) | `src/window/session.rs` `lock`, `note_input`; `src/window.rs` `WM_WTSSESSION_CHANGE`, `WM_POWERBROADCAST`; `tools/memscan.ps1` run on 2026-12-05 (see Build and run) | Timer and Windows lock/sleep are manual checks only. Missing: after a lock, memscan must find no typed note text, including RichEdit freed memory (P0.10) |
| F17 | Note passwords: set, remove, relock from the tab menu; escrow so the recovery key opens any note | Built | `src/vault.rs` tests `protected_note_opens_with_password_or_recovery_but_not_the_vault_key`, `note_files_hold_no_plaintext_after_protecting`, `old_vaults_get_escrow_on_recovery_unlock`; `src/window/note_lock.rs` | Tab menu flow not run |
| F18 | Wrong-key backoff (1 s doubling to 5 min, persisted) and erase after N wrong recovery keys | Built | `src/vault.rs` `recovery_failed`, tests `wrong_note_passwords_back_off_and_persist`, `wrong_recovery_keys_back_off_and_persist`, `right_recovery_key_resets_the_count`, `nth_wrong_recovery_key_erases_the_vault`; `src/window/session.rs` `wrong_recovery_key` | Wrong-key screen text not run |
| F19 | Export a note to plain .md, images in a folder beside it, warning first | Partial | `src/window/export.rs` tests `stems_drop_forbidden_characters`, `images_land_beside_the_file_with_working_links`, `a_failed_note_write_leaves_no_images_or_folder`, `a_failed_image_write_keeps_what_was_already_there` | Warning dialog not run. A failed export deletes the files and folder it created and says nothing was left behind (HP-43, tested in temp folders) |
| F20 | Settings page: lock timer, lock on Windows lock/sleep, hide from screenshots, start at sign-in, shortcut, erase after N | Partial | `src/window/settings.rs`, `src/screens.rs` `settings_layout`; `src/vault.rs` test `headers_from_before_new_settings_still_load` | No run. Missing (P9.6): a "Wrap long lines" switch, on by default, for the F31 editor |
| F21 | Hide from screen capture (`WDA_EXCLUDEFROMCAPTURE`) | Built | `src/window.rs` `apply_capture`, `apply_capture_to`, `capture_box` (every message box), `src/window/library_dialog.rs` (HP-84) | Run 6 December 2026 (HP-39): debug sample build, hiding on (checkbox clicked in Settings): `GetWindowDisplayAffinity` returned 0x11 (`WDA_EXCLUDEFROMCAPTURE`) and a screen grab of the window area (`CopyFromScreen`) showed the app behind, not note text. Hiding off (the sample default): affinity 0x0 and the same grab showed Hushpad. Teams, Discord and Win+Shift+S were not run, they use the same compositor flag |
| F22 | Private clipboard: out of clipboard history and cloud clipboard, cleared after 30 s if unchanged | Done (verified, HP-37) | `src/clipboard.rs` `copy_private`, `clear_if_unchanged`; `src/window.rs` `TIMER_CLIPBOARD` | Manual check "Clipboard" Rerun on the F31 control (HP-34): see `docs/f31-rerun.md`. HP-37 ran it on ae87d96: `tools/checks.ps1 -Only clipboard` passed all four, Win+V history read through WinRT held no copied text, and a Notepad paste worked (`docs/check-results.md`). |
| F23 | Rename migration from Note Master: moves `%APPDATA%\NoteMaster`, keeps the old Hello key until re-enrolled, refuses to run beside an old copy | Built | `src/vault.rs` test `old_vault_folder_moves_once`; `src/main.rs` `NoteMaster.Main` check | |
| F24 | Installer: per-user, Start menu entry, optional start at sign-in, waits for a running copy, uninstall asks about notes with No as default | Built | `installer/hushpad.iss`; `installer/Output/hushpad-setup-0.1.0.exe` from 16 October; manual-checks.md says a scripted silent install was run then | Interactive install steps in manual-checks.md. `MinVersion` is 10.0.22000 (HP-44, P0.13) |
| F25 | Debug builds: own vault and Hello key, `--sample`, `--vault`, `NM_SAMPLE_*` switches, memscan and hotkey scripts | Verified | `src/main.rs`, `src/window/session.rs` `use_test_vault`, `start_sample`; `tools/checks.ps1` (HP-57, D-017) ran 42 checks on the sample on 2026-12-06 with 0 failed and the 5 minute spot check skipped, results in `docs/check-results.md` | Scripted checks cover capture, lock timer, Windows lock and sleep, clipboard, note passwords, recovery key delay and erase, export, the new shortcut and tooltips. Real Hello, sign-out, Teams and Discord, Win+V, the installer and the tray stay human (HP-58) |
| F26 | Crash log: panic message and location to `%TEMP%\hushpad-crash.txt` | Built | `src/main.rs` `log_panics` | Run 6 December 2026 (HP-40): a debug build with a temporary panic trigger, on the debug sample vault, exited with code 101 and wrote `%TEMP%\hushpad-crash.txt` holding the message and `src\main.rs:162:84`. Panic messages in the source are fixed strings, none holds note text. The release build was not run, since it would open the real vault; it uses the same hook without the backtrace |
| F27 | Size and memory: one native exe of about 920 KB, about 3.5 MB private memory in the tray | Partial (tested in part) | `target/release/hushpad.exe` built 2026-12-05 is 964,096 bytes (941 KiB). Debug sample, visible, used 3.3 to 3.7 MB private bytes. The release build in the tray was not measured | Missing: the README still says 920 KB and must state the measured size (D1, P0.1) |
| F28 | Drag tabs to reorder | Built | `src/tabs.rs` `slot_at`, `moved_slot`, tests `drag_slots`, `moved_slot_stops_at_the_ends`; `src/window.rs` `Press::Tab { dragging }`, `move_active` | Kept and documented (P0.2). Ctrl+Shift+PgUp/PgDn move the current tab one slot, no wrap (P0.32, HP-45). Live check pending |
| F29 | Tab close (x) and new (+) buttons on the tab strip | Partial | `src/tabs.rs` `close_rect`, `plus_rect`; test `buttons_sit_right_of_the_tab_area` | In no doc. The x button goes through `close_tab`, the same close confirm as Ctrl+W (HP-48), checked live by `-Only close` |
| F30 | Click a task box to check it; Ctrl+click a link to open it in the browser | Done (verified, HP-38) | `src/window.rs` `on_editor_click` (`toggle_task_at`, `open_url`); in the new control `Document::toggle_task_at`, `link_at`, `has_task_at` and WM_LBUTTONDOWN, WM_SETCURSOR in `src/editor/control.rs` (HP-31, tests there, not switched on until HP-32) | In no doc Rerun on the F31 control (HP-34): see `docs/f31-rerun.md`. HP-38 ran `tools/checks.ps1 -Only tasks` on d94b063: 7 PASS, a live Ctrl+click reached a local listener through the default browser. |
| F31 | Hushpad's own editor control in place of RichEdit | Partial | `src/editor/buffer.rs` (wiping text buffer, HP-10), `src/editor/render.rs` (shapes lines, wraps them at a width with `ShapedLine::wrap` and `shape_wrapped` (HP-12), draws glyph runs, read only, HP-11; not switched on), `src/editor/caret.rs` (caret, hit testing, caret keys, HP-13), `src/editor/doc.rs` (typing, Backspace, Delete, Enter, byte offsets, HP-14), `src/editor/control.rs` (window, WM_CHAR, IME suppressed, EN_CHANGE to the parent, wheel by lines per notch, HP-14, HP-15), `src/editor/scroll.rs` (scroll offset, wheel, caret in view, HP-15; sideways offset, HP-16), wrap off with a horizontal scrollbar via `control::set_wrap` (HP-16), keyboard selection in `src/editor/doc.rs` and `control.rs`: Shift+arrows, Ctrl+Shift+arrows, Shift+Home/End, Ctrl+A, Ctrl+Left/Right (HP-17), mouse selection by drag, Shift+click, double-click for a word and triple-click for a line, with a drag growing by words or lines (`Document::mouse_down`, `mouse_drag`, WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_LBUTTONUP, HP-18); Alt+drag selects a rectangle across rows (`Document::rect_down`, `rect_selection`, Alt checked in WM_LBUTTONDOWN, HP-19); copy, cut and paste through the private clipboard: Ctrl+C, Ctrl+X, Ctrl+V, Ctrl+Insert, Shift+Insert, Shift+Delete, WM_COPY, WM_CUT, WM_PASTE, 30 s clear timer (`Document::selected_text`, `cut_selection`, `paste`; `control::copy`, `paste`; `clipboard::read_text`, HP-20); block markdown (headings, quotes, lists, tasks, rules, fenced code) gets style flags in `src/editor/inline.rs` `looks`, and the caret line shows its marks dimmed (HP-26); tables draw as grids over their hidden source, unless the caret is in the table (`src/editor/table.rs` `build` and `draw`, `HIDE` in `render.rs`, `Document::tables`, `table_rows`, HP-27); a click on a drawn cell puts the caret in that cell's source text (`table::hit`, `Row::src`, `Document::hit`, HP-69); images draw as pictures over their hidden line, with blank rows for their height, raw while the caret is on the line, decoded at 2560 px at most (`src/editor/image.rs`, `Document::set_images`, `images`, `insert_image`, `picture`, HP-28); a plain click on a task box flips it as one undoable edit, and a Ctrl+click on an http, https or mailto link opens it (`Document::toggle_task_at`, `link_at`, `control::open_url`, WM_SETCURSOR hand, HP-31); the F7 shortcuts and F8 rules run in the control: Ctrl+B, I, E, Shift+X, K, 0 to 6 and Ctrl+Enter from WM_KEYDOWN, Enter and Tab from WM_CHAR, and a URL pasted over a selection becomes a link (`Document::format`, `toggle_task_on_caret_line`, `control::format_key`, rules in `src/autoformat.rs`, D-313, HP-29); the undo history seals under the vault key and opens again after an unlock (`Document::seal_history`, `restore_history`, `History::seal`, `open`, `Vault::seal_blob`, `open_blob`, D-314, HP-24; `session.rs` lock and unlock call it in HP-32); find and Search all read the control through `Document::find`, `count_matches`, `search_units`, `selection_units`, `select_and_reveal`, in UTF-16 units (D-315, HP-30; `window.rs` and `find_all.rs` call them in HP-32); dragged text dropped on another editor or on a tab lands there (moved, or copied with Ctrl), a drop outside Hushpad changes nothing, and text dragged in from another program lands at the drop point through an OLE drop target (`Document::drag_out`, `drop_text`, `control::end_drag`, `drop_spot`, `DropTarget`, `window.rs` `drop_tab`, D-018, HP-22); the window paints itself with Direct2D: background, selection, visible rows, table grids, pictures and a blinking caret (`src/editor/paint.rs`, `Document::selection_rects`, `caret_point`, WM_PAINT, D-019, HP-74); every note edits in this control and `Msftedit.dll` is no longer loaded: `Editor` in `src/editor.rs` wraps the window, `window.rs` handles `WM_EDITOR_KEY` and `WM_EDITOR_PASTE_IMAGE`, and `Document::load` fills a note without an undo step (D-020, HP-32). The wrap setting applies on create and on the toggle (`Editor::new` takes it, `settings.rs` `Action::ToggleWrap` calls `control::set_wrap`, HP-67). At a lock `session.rs` seals each note's history into `SEALED_HISTORY` before the vault drops, and an unlock restores it after `set_text` (`Editor::seal_history`, `restore_history`, HP-73). Still to do after the switch: image file drops (HP-70) | Added P0.12, D-012. Rebuilds the editing behind F6 to F11, F22 and F30. HP-2: DirectWrite shaping and Direct2D glyph runs keep no copy of the text (D-015, `examples/hp2_spike.rs`) |
| F32 | High contrast: follow Windows high-contrast colors | Done | src/theme.rs, src/tabs.rs, src/screens.rs, src/window.rs (apply_theme), src/editor/paint.rs (Palette) | Tab strip, find bar, settings and lock screen (HP-55). Editor and table grids use the theme palette, selection is solid with highlight text, apply_theme repaints every editor (HP-56). Live check of a theme switch is in docs/manual-checks.md |
| F33 | Put notes away in named folders and reopen them | Done | `src/vault.rs` `add_shelf`, `move_to_library`, `move_from_library`; tests `shelves_nest_and_survive_a_reload`, `a_note_moves_into_the_library_and_back`, `a_failed_index_write_changes_nothing` | Added P0.34. Index data done (HP-46). Move to library dialog done (HP-47): tab menu entry `MENU_LIBRARY`, `window.rs` `move_to_library` and `take_tab`, `src/window/library_dialog.rs` `ask`, `name_taken`, `tree_order`; `tools/checks.ps1 -Only library` 14 PASS. Panel done (HP-49): `src/window/library_panel.rs` `toggle`, `refresh`, `place`, `on_notify`; button `tabs::LIBRARY_BUTTON`, Ctrl+O in `on_editor_key`; `tools/checks.ps1 -Only panel` 8 PASS. Open from the panel done (HP-50): `library_panel.rs` `open_selected` (double-click and Enter), `window.rs` `open_from_library`, `vault.rs` `read_library_note`; the dialog offers the old name and shelf; `tools/checks.ps1 -Only open` 7 PASS. Rename, delete and new shelf done (HP-51): `library_panel.rs` `begin_rename`, `finish_rename`, `delete_selected`, `new_shelf`, `context_menu`; `vault.rs` `rename_shelf`, `rename_library_note`, `delete_library_note`, `delete_shelf`, `shelf_counts`; test `library_items_rename_and_delete`; `tools/checks.ps1 -Only manage` 15 PASS. Move by drag and Ctrl+X, Ctrl+V done (HP-52): `library_panel.rs` `move_into`, `end_drag`, `cut_selected`, `paste_cut`, `tree_proc`; `vault.rs` `move_library_note`, `move_shelf`; test `library_items_move_and_shelves_refuse_loops`; `tools/checks.ps1 -Only move` 9 PASS. Search done (HP-53): `library_panel.rs` `search_edit`, `query`, `on_search_changed`, `search_proc`, filter in `refresh_select`; `search.rs` `library_filter`; test `library_filter_matches_names_shelves_and_text`; `tools/checks.ps1 -Only search` 7 PASS. Clear at lock done (HP-54): `session.rs` `lock_with` calls `library_panel::close`, which clears the rows, the search text, the cut row and any pending rename (`State::wipe_names`); Ctrl shortcuts pass through `search_proc`; a failed index write keeps every row and says "The library couldn't be saved: <reason>. Nothing was moved."; test `locking_wipes_every_name_and_pending_action`; `tools/checks.ps1 -Only locklib` 7 PASS. Look done (HP-79): `library_panel.rs` `draw_row` (custom draw with the tab strip's rounded fills), `apply_look` (dark scroll bar theme, dark popup menus through uxtheme ordinal 135), hover tracking in `tree_proc`; `tabs::fill_round` and `tabs::RADIUS` are now public; debug-only `NM_FORCE_HC` in `theme::refresh`; `tools/checks.ps1 -Only panellook,panellookhc`. F33 is complete |

## Code map
<!-- Per feature: the files that implement it. /next reads only these. -->
### F1
- `src/window.rs` (`register_hotkey`, `toggle`, `is_covered`, `show`, `hide`, `bring_to_front`)
- `src/window/settings.rs` (shortcut capture)
- `tools/hotkey-timing.ps1`
### F2
- `src/main.rs`
### F3
- `src/tray.rs`
- `src/window.rs` (`WM_TRAY`, tray command handling)
### F4
- `src/window/placement.rs`
- `src/window.rs` (`toggle_maximized`, `on_maximize_changed`, `is_maximized`)
### F5
- `src/tabs.rs`
- `src/window.rs` (`new_tab`, `close_tab`, `cycle`, `activate`, `tab_menu`)
- `src/markdown.rs` (`title`)
### F6
- `src/markdown.rs`
- `src/editor.rs`
- `src/grid.rs`
- `src/window.rs` (`schedule_format`, `paint_overlays`, `click_table`)
### F7
- `src/autoformat.rs` (`wrap`, `link`, `heading`)
- `src/editor.rs` (`toggle_task_on_caret_line`)
- `src/window.rs` (`autoformat_key`, `on_editor_key`)
### F8
- `src/autoformat.rs` (`on_enter`, `on_tab`, `paste_link`, `insert_block`)
- `src/window.rs` (`run_autoformat`, `on_paste`)
### F9
- `src/window.rs` (`find_text`, `open_find`, `close_find`, `find_step`)
- `src/editor.rs` (`find`, `count_matches`, `select_and_reveal`)
### F10
- `src/search.rs`
- `src/window/find_all.rs`
### F11
- `src/images.rs`
- `src/editor.rs` (`set_images`, `paint_images`, `load_pictures`)
- `src/vault.rs` (`save_image`, `image_source`, `image_refs`, `remove_orphan_images`)
- `src/window.rs` (`insert_image`, `on_drop_files`, `on_paste`)
### F12
- `src/vault.rs`
- `src/secret.rs`
- `src/window/session.rs` (`save_all`)
- `src/window.rs` (`schedule_save`)
### F13
- `src/window/session.rs` (`setup_screen`, `begin_setup`)
- `src/screens.rs`
- `src/vault.rs` (`create`)
### F14
- `src/hello.rs`
- `src/window/session.rs` (`begin_hello`, `hello_unlock`, `prompt_owner`)
- `src/vault.rs` (`open_with_hello`, `hello_wrapping_key`, `set_hello`)
### F15
- `src/vault.rs` (`open_with_recovery`, `recovery_wrapping_key`)
- `src/window/session.rs` (`submit_recovery`, `set_recovery_mode`, `clear_recovery_edit`)
### F16
- `src/window/session.rs` (`lock`, `note_input`, `unlock`)
- `src/editor.rs` (`wipe`)
- `src/window.rs` (`WM_WTSSESSION_CHANGE`, `WM_POWERBROADCAST`, `WM_DEBUG_LOCK`)
- `src/main.rs` (`is_user_input`)
- `tools/memscan.ps1`
### F17
- `src/window/note_lock.rs`
- `src/vault.rs` (`protect_note`, `unprotect_note`, `open_note`, `close_note`, `note_key_from_*`, escrow functions)
### F18
- `src/vault.rs` (`note_failure`, header counters, `wipe`)
- `src/vault.rs` (`recovery_failed`, `reset_recovery_failures`)
- `src/window/session.rs` (`wrong_recovery_key`)
- `src/window/settings.rs` (erase setting)
### F19
- `src/window/export.rs`
### F20
- `src/window/settings.rs`
- `src/screens.rs` (`settings_layout`)
- `src/vault.rs` (settings in the header)
### F21
- `src/window.rs` (`apply_capture`, `apply_window_settings`)
### F22
- `src/clipboard.rs`
- `src/window.rs` (`on_copy`, `clear_clipboard`)
### F23
- `src/vault.rs` (`move_old_dir`, `default_dir`)
- `src/main.rs`
### F24
- `installer/hushpad.iss`
- `tools/build-installer.ps1`
### F25
- `src/main.rs`
- `src/window/session.rs` (`use_test_vault`, `start_sample`)
- `tools/memscan.ps1`, `tools/hotkey-timing.ps1`
### F26
- `src/main.rs` (`log_panics`)
### F27
- `Cargo.toml` (`[profile.release]`)
### F28
- `src/tabs.rs` (`slot_at`)
- `src/window.rs` (`on_mouse_move`, `on_left_down`, `on_left_up`)
### F29
- `src/tabs.rs` (`close_rect`, `plus_rect`, `button_rect`)
- `src/window.rs` (`strip_hit`, `paint_into`)
### F30
- `src/window.rs` (`on_editor_click`, `open_url`)
- `src/editor.rs` (`toggle_task_at`, `link_at`)

## Drift (code and docs disagree)
| # | Doc says | Code does | Resolved as |
|---|---|---|---|
| D1 | "one native executable of about 920 KB" (`README.md` line 5) | `cargo build --release` on 2026-12-05 gives 964,096 bytes, about 941 KiB or 964 KB (`target/release/hushpad.exe`). Either the code grew after the README line or the toolchain changed | The code is right (P0.1). Update `README.md` line 5 to the measured release size |


## Broken
- Nothing. The release build, the debug build, all 73 unit tests and both scripts passed on 2026-12-05.

## Debt that blocks the next release
- No manual check in `docs/manual-checks.md` has a recorded result. They are the only proof for F14, F16 (timer, Windows lock and sleep), F18 (erase), F21, F22 and F24. Plan (D-011): scripts for most checks, a short human list for real Hello and sign-in, and a dated results file. The scripts must also cover F2, F3, F9, F13, F20 and F26, which no manual check mentions (P0.8).
- The recovery-key backoff and the erase-after-N path have no unit test, and a bug there either lets guessing run fast or erases a vault. `wrong_note_passwords_back_off_and_persist` covers note passwords only.
- No `CHANGELOG`, and the version is still `0.1.0` in `Cargo.toml`, so nothing records which build the 16 October installer holds.

## History
- 2026-12-05: adopted
