# F31 rerun of the F6 to F11, F22 and F30 criteria (HP-34)

Run on 2026-12-06 against `acb22c3` (the F31 control is the only editor, `Msftedit.dll` is gone). Two kinds of evidence:

- Test: `cargo test` (193 pass), which sends real window messages to a real `HushpadEditor` window.
- Live: the debug sample (`target\debug\hushpad.exe --sample`) driven by real key presses and posted mouse messages, with the result read off a screenshot of the window. `tools\checks.ps1 -Only clipboard,capture` covers F22 and the screen capture edge case and wrote its lines to `docs\check-results.md`.

Result: every criterion passes except the ones listed under "Fails and gaps". Each fail has a task.

## F6 Markdown that renders as you type

- Typed headings, bold, italic, strikethrough, inline code, links, bullets, numbers, tasks, quotes and fenced code render as they are typed, with markers hidden or dimmed. Live (typed through WM_CHAR into a new tab); tests `src/markdown.rs`, `src/editor/inline.rs`, `src/editor/render.rs styled_runs_pick_faces_hide_marks_and_draw_lines`. Pass.
- The caret line shows its raw markdown (live: `**bold**`, `[link](url)`, `![image](nm:...)` and table source show when the caret sits on them). Pass.
- A table draws as a grid over its source (live, sample note; test `src/editor/table.rs draws_borders_rules_and_cell_text`). Pass. Nit: a blank row shows where the `|---|` line was, HP-77.

## F7 Formatting shortcuts

- Ctrl+B, Ctrl+I, Ctrl+E wrapped a double-click selection live. Pass.
- Ctrl+Shift+X: test `formatting_shortcuts_wrap_link_and_set_headings` passes, but the live key press never reached any window on this PC. A plain WinForms window that listens for key downs also never got X with Ctrl+Shift held, so something on this machine swallows the chord system wide. Pass by test only; a person should press it once on the release build.
- Ctrl+K made a link, Ctrl+2 set a heading, Ctrl+0 and Ctrl+3 set a paragraph and a heading, Ctrl+Enter checked a task. Live. Pass.

## F8 Editing rules

- Enter continues bullets, numbers, tasks and quotes, and ends the list on an empty item. Live. Pass.
- Tab and Shift+Tab indent and outdent a list item, and Tab moves between table cells and adds a row from the last cell. Live; test `src/editor/control.rs tab_moves_between_table_cells_and_adds_a_row_past_the_last`. Pass.
- Shift+Enter breaks the line without a bullet. Live. Pass.
- Pasting a URL over selected text made `[docs](https://example.com/x)`. Live. Pass.

## F9 Find in this note

- Ctrl+F opens the bar, F3 and Shift+F3 step, the bar shows "1 of 7", "3 of 7", wraps from the last match to "1 of 7", and Shift+F3 steps back. Live. Pass.
- "No matches" shows for a missing word. Live. Pass.
- Fail: the selected match is not painted until the next repaint, so the editor shows no highlight while the find bar has focus. HP-75.

HP-36 coverage of each F9 criterion:
- Ctrl+F opens the bar, F3 and Shift+F3 select the next and previous match: live run above, plus test `src/editor/doc.rs find_steps_forward_and_back_and_wraps`.
- The bar shows "3 of 7" and F3 on the last match selects the first: live run above, plus tests `find_steps_forward_and_back_and_wraps` and `count_matches_says_which_one_is_selected`. The text comes from `find_step` in `src/window.rs`.
- No match shows "No matches": live run above. The selection does not move because `find_step` selects only on a hit; test `find_with_no_match_leaves_the_selection_alone` (added by HP-36) checks that a miss leaves the selection and returns a 0 count.
- HP-75 stays open for the missing highlight repaint. It is a paint fault, not a find-logic fault, so it does not fail an F9 criterion.

## F10 Search every open note

- Ctrl+Shift+F lists hits in place of the editor, case-insensitive ("4 matches in 2 notes" for "the"), and Enter opens the hit. Live. Pass. Nothing is written to disk by a search (code read: `src/window/find_all.rs` only reads the open notes; test `src/search.rs`).
- Empty box says "Type to search every open note." and no hits says "No matches in your open notes." Live. Pass.
- 60 hits in one note list "First 52 matches in 2 notes", so the 50 per note cap and the "First" prefix work. Live. Pass. The 500 total cap is read from code only (`TOTAL`).
- A password note is skipped: searching "milk" found only the unlocked sample note. Live. Pass.
- The opened hit is not painted selected until a repaint, same cause as F9, HP-75.

## F11 Images

- Pasting a bitmap adds an `![image](nm:...)` line and the picture shows in its place. Live. Pass.
- The caret on the image line shows its markdown. Live. Pass.
- Image files are encrypted on disk and removed when unused: tests `src/vault.rs images_round_trip_and_orphans_get_removed`, `image_files_hold_no_plaintext`. Pass.
- Hiding on sets display affinity 0x11, a screen grab with hiding on no longer shows the window, and off restores it (`checks.ps1 capture`, 3 PASS lines). Teams, Discord and Win+Shift+S stay in the manual list.
- Not met yet: dropping an image file, and the "That file isn't an image Hushpad can show" message on a dropped non-image. The drop is HP-70. Test `src/images.rs load_drop_classifies_files` covers the classifier.

## F22 Private clipboard

`checks.ps1 -Only clipboard`, 4 PASS lines: the copied note text is on the clipboard, the clipboard carries the exclude-from-history and no-cloud formats, another app's copy is left alone after 30 s, and the clipboard is empty 31 s after the copy. The check now selects with Ctrl+A and finds the editor by its class `HushpadEditor`, since it used RichEdit messages before.

## F30 Task box and links

- A plain click on a task box toggled `[ ]` and `[x]` both ways. Live; test `a_plain_click_on_a_task_box_flips_it_as_one_undoable_edit_and_leaves_the_caret`. Autosave follows the same change notice as typing (test `each_edit_sends_en_change_to_the_parent_which_starts_the_autosave`). Pass.
- Ctrl+click opens http, https and mailto and does nothing for file and javascript links: test `ctrl_click_opens_http_https_and_mailto_links_and_a_plain_click_only_places_the_caret`. Pass by test. HP-38 then clicked an http link live: `tools/checks.ps1 -Only tasks` Ctrl+clicks a link to a local TCP listener, and the default browser's request reached it (run of 2026-12-06 10:03 in `docs/check-results.md`). The same run checked the box click both ways with the autosave writing the note, and a plain click on the link opening nothing.
- A plain click on a link only placed the caret and showed the raw link. Live. Pass.

## Fails and gaps

| Item | Task |
| --- | --- |
| Find and Search all select a match without repainting | HP-75 |
| Dropping an image file and the non-image message | HP-70 (already open) |
| Table grid shows a blank row for the hidden delimiter line | HP-77 |
| `checks.ps1` password checks read note text with WM_GETTEXT | HP-76 |
| Ctrl+Shift+X not pressable live on this PC | none, press it once by hand |
