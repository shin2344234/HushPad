# Decisions: Hushpad

Short log so nobody (human or agent) re-argues a settled question.
Newest at the bottom. Never edit an old entry; add a new one that supersedes it.
D-001 to D-009 were inferred by /adopt from the code and git history on 2026-12-05.

## D-001: Native Rust with Win32, no webview (2026-10-16, commit 8135fba)
- **Context:** inherited from existing code.
- **Decision:** One Rust executable using the `windows` crate directly. [code: Cargo.toml] [doc: README.md "no webview"]
- **Consequences:** Small exe and low memory. Windows only.

## D-002: Windows RichEdit as the editor (2026-10-16, commit 5ba0acb)
- **Context:** inherited from existing code.
- **Decision:** One RichEdit control per note, restyled from its markdown after each edit. Markdown parsed with `pulldown-cmark`. [code: src/editor.rs, src/markdown.rs]
- **Consequences:** RichEdit frees buffers without wiping them, which the README lists as a known limit.

## D-003: Vault crypto (2026-10-16, commit 00cad1f)
- **Context:** inherited from existing code.
- **Decision:** Random 256-bit vault key, XChaCha20-Poly1305 per file with the file id as associated data, BIP-39 recovery key stretched with Argon2id at 256 MiB and 3 passes. [code: src/vault.rs] [doc: README.md]
- **Consequences:** No recovery without the Hello key or the 24 words.

## D-004: Windows Hello through a signed fixed challenge (2026-10-16, commit 00cad1f)
- **Context:** inherited from existing code.
- **Decision:** A TPM-backed Hello key signs a fixed challenge, and the SHA-256 of the signature wraps the vault key, the scheme KeePassXC uses. [code: src/hello.rs]
- **Consequences:** The Hello copy is tied to this PC's TPM and is as strong as the Hello PIN.

## D-005: Images through WIC (2026-10-16, commit 0ec1a36)
- **Context:** inherited from existing code.
- **Decision:** Decode and encode images with Windows Imaging Component, store them as encrypted PNG. [code: src/images.rs]
- **Consequences:** No image crate in the build.

## D-006: Per-note passwords with recovery escrow (2026-10-16, commit 0ec1a36)
- **Context:** inherited from existing code.
- **Decision:** A protected note has its own key, sealed by an Argon2id password key and by an X25519 escrow key that only the recovery key opens. [code: src/vault.rs] [doc: README.md]
- **Consequences:** The 24 words open any note. A short note password is the weak point.

## D-007: Rename from Note Master to Hushpad (2026-10-16, commit 07ab14c)
- **Context:** inherited from existing code.
- **Decision:** New name, data folder moved from `%APPDATA%\NoteMaster` on first start. [code: src/vault.rs move_old_dir]

## D-008: Window placement in the registry, per-user Inno Setup installer (2026-10-16, commits 2db85bd and 0749f6c)
- **Context:** inherited from existing code.
- **Decision:** Placement saves to `HKCU\Software\Hushpad` so it works while locked. The installer runs without admin into `%LOCALAPPDATA%\Programs`. [code: src/window/placement.rs, installer/hushpad.iss]

## D-009: Release profile tuned for size (2026-10-16)
- **Context:** inherited from existing code.
- **Decision:** `opt-level = "s"`, LTO, one codegen unit, `panic = "abort"`, stripped. Dependencies build at opt-level 2 in debug so Argon2 at 256 MiB stays usable. [code: Cargo.toml]

## D-010: Use the project kit workflow (2026-12-05)
- **Context:** Hushpad was built without a scope doc or task board. Adopted with /adopt in complete mode.
- **Decision:** SCOPE.md as the fence, Backlog.md for tasks, /grill and /scope-check before building.
- **Alternatives considered:** ad hoc prompting; Task Master; Beads.
- **Consequences:** New features go through /idea and a scope change, not straight into code.

## D-011: Claude scripts the manual checks, with a short human list and a results file (2026-12-05)
- **Context:** `docs/manual-checks.md` needs a person, and none of its checks has a recorded result. v1 ships only after they pass (P0.5).
- **Decision:** Claude turns the checks into scripts beside `tools/memscan.ps1` and `tools/hotkey-timing.ps1`. Scripts drive a debug build on the debug test vault, which skips Windows Hello, and send it the Windows lock, sleep and sign-in events. Screen-capture hiding is checked through the Windows capture APIs that screen-sharing apps use, not a live Teams or Discord call. Steps that need a real Hello prompt or a real Windows sign-in stay on a short list (about six steps) that Seth runs once on the release build before tagging. Every run, scripted or by hand, writes a dated pass/fail line per check to a results file, and v1 is tagged only when every line for the release build passes. [user: P0.6, P0.7]
- **Alternatives considered:** counting simulated events as full proof; Seth running the Hello, lock, sleep and sign-in sections in full by hand; no record of results.
- **Consequences:** The real Hello prompt and the real sign-in path still get one human pass per release. Before writing a UI driver, look for a maintained Windows UI automation tool first.

## D-012: Replace RichEdit with Hushpad's own editor control (2026-12-05)
- **Context:** After a lock, RichEdit leaves up to 3 copies of typed note text in memory it freed without wiping (R-3). The user wants this fixed before v1 (P0.10).
- **Decision:** Hushpad replaces RichEdit (`Msftedit.dll`) with a text control it writes itself, whose buffers it owns and overwrites before freeing. [user: P0.11]
- **Alternatives considered:** restart the process on lock, so Windows zeroes the dead process's pages (about a day); hook `msftedit.dll`'s heap frees to zero them (small, but relies on RichEdit internals); a half-day spike of both.
- **Consequences:** Weeks of work. Live markdown rendering, formatting shortcuts, list and table editing, find, images, task and link clicks, the clipboard path and IME, undo, selection and accessibility all move onto new code (F6 to F11, F22, F30). The 73 existing tests cover parsing and formatting logic, not the control.

## D-013: GitHub Releases, signed with the mods' Azure Trusted Signing account; Issues plus private security reports (2026-12-05)
- **Context:** v1 is a free public release (P0.16). An unsigned installer from a new publisher gets a SmartScreen warning.
- **Decision:** The installer goes on GitHub Releases. `hushpad.exe` and `hushpad-setup-1.0.0.exe` are both signed the way the Crimson Desert mods are: signtool with the Azure Trusted Signing dlib, a `private\signing.json` that holds the endpoint, account and certificate profile and no secrets, the Azure CLI login as the credential, and the Microsoft timestamp server. The pattern to copy is `release-kit`'s `scripts/sign.ps1` in `C:\working\cd mods`, including its warnings: use the signtool that ships beside the dlib, write `signing.json` without a BOM, and sign the exe before the installer is built. Bugs go to GitHub Issues with a template that asks for the crash log and warns against pasting note text. Security flaws go to GitHub's private vulnerability reporting. [user: P0.22]
- **Alternatives considered:** unsigned with a SmartScreen note in the README; winget; no support.
- **Consequences:** Signing needs `az login` on this machine. `private\` must stay out of git.

## D-014: Claude security review from Seth's CVP account on the release candidate (2026-12-05)
- **Context:** Seth wants the app reviewed for security flaws and weak or broken encryption before v1 (P0.24).
- **Decision:** One review, run by Seth in a Claude session on his CVP account using the Mythos model, against the v1.0.0 release candidate. The report goes to `docs/security/` with the date in its name. Each finding becomes a Backlog task. v1.0.0 is tagged only when every High or Critical finding is fixed or accepted in writing in this file. [user: P0.24, P0.25, P0.26]
- **Alternatives considered:** review now and again on the candidate; review now only.
- **Consequences:** Only Seth's other Claude account has CVP access. Sessions on the account this repo is normally worked from must not run the review or write a report in `docs/security/`. They stop and ask Seth to run it from the CVP account, and `CLAUDE.md` says so. [user: P0.27] Findings arrive late, so a serious one pushes the tag back. The review is by Claude, not an independent auditor, so the README still says Hushpad has had no outside review (P0.19). The review runs on the candidate after the cleanup pass and size report (P9.14), so it reads the smaller code.

## D-015: The F31 editor draws with DirectWrite glyph runs through Direct2D (2026-12-05)
- **Context:** D-012 replaces RichEdit but did not say how the new control draws text. The rest of Hushpad draws with GDI `DrawTextW`. Any Windows text API that takes a string can keep a copy of note text in memory Hushpad cannot wipe, which the F31 memscan criterion would catch. The Win+. emoji panel stays in v1 (P9.1).
- **Decision:** The editor shapes text itself with `IDWriteTextAnalyzer` and draws only glyph runs through Direct2D, so the renderer receives glyph indices and never the note text. Line wrap, hit testing and caret placement are Hushpad code. [user: P9.8]
- **Alternatives considered:** `IDWriteTextLayout`, which does wrap and hit testing but keeps its own copy of each line's text; GDI with Uniscribe and `ExtTextOutW` glyph indices, which matches the rest of the app but draws emoji in black and white.
- **Consequences:** Color emoji work. The `windows` crate needs the DirectWrite and Direct2D features. More editor code (shaping, wrap, hit testing), which adds to R-6. The rest of the UI stays on GDI. Whether `IDWriteTextAnalyzer` itself keeps text after a call is checked by memscan, not assumed.
- **Answer (HP-2, 2026-12-06):** No copy stays. A throwaway program (`examples/hp2_spike.rs`) shaped a 27-character marker with `IDWriteTextAnalyzer::GetGlyphs` and `GetGlyphPlacements`, drew the glyph run with `ID2D1RenderTarget::DrawGlyphRun` onto a WIC bitmap target (1225 dark pixels, so the draw was real), wiped its own UTF-16 buffer, and scanned every committed region of its own process for the marker as UTF-16 and UTF-8. With the buffer live the scan found exactly that one buffer (positive control). After shaping, drawing and the wipe it found 0 hits, and still 0 after releasing every COM object. Three runs gave the same result. Not covered: `AnalyzeScript` (its callback object needs `#[implement]`, which needs the `windows-core` crate as a direct dependency, so the spike used the default script analysis), non-ASCII and emoji text, a window or GPU render target (the glyph-run call takes only glyph indices either way), and memory in other processes. HP-11 should check `AnalyzeScript` with memscan on the real build.

## D-016: Scope locked for v1 (2026-12-05)
- **Context:** /scope-check scored every required readiness item green after the /grill gaps, phase 9 and phase 4 passes. Item 24 (scale) stays yellow and is listed in the PRD open questions.
- **Decision:** v1 is F1 to F33 as listed in SCOPE.md: F1 global show/hide shortcut, F2 single instance, F3 tray icon and menu, F4 window placement and maximize, F5 notes in tabs, F6 markdown that renders as you type, F7 formatting shortcuts, F8 editing rules for lists, tables and links, F9 find in this note, F10 search every open note, F11 images, F12 encrypted vault and autosave, F13 first-run recovery key and Hello setup, F14 Windows Hello unlock, F15 recovery key unlock, F16 locking, F17 note passwords, F18 wrong-key backoff and erase, F19 export, F20 settings page, F21 hide from screen capture, F22 private clipboard, F23 migration from Note Master, F24 installer and uninstaller, F25 debug builds and test scripts, F26 crash log, F27 size and memory targets, F28 drag tabs to reorder, F29 close and new buttons on the tab strip, F30 click a task box and Ctrl+click a link, F31 Hushpad's own editor control, F32 high contrast, F33 library.
- **Alternatives considered:** none at lock time. Cuts were made during the interview (LATER: screen readers, IME composition, Notepad++ import).
- **Consequences:** Changes to v1 now go through /scope-check as park, swap or accept, with a change log line and a DECISIONS entry.

## D-200: A failed first-run Hello enroll keeps the new vault in memory and shows the needs-Hello screen (2026-12-06)
- **Context:** F13 (P9.7) needs the notes screen closed until Hello enrolls. `Vault::create` writes the vault before Hello is asked, so a failed or cancelled enroll leaves a vault with only a recovery wrap.
- **Decision:** `Work::Setup` with a Hello error holds the vault in a `PENDING` static and shows `Screen::NeedsHello` with Try again and Open sign-in options (`ms-settings:signinoptions`). Try again re-runs the enroll on that vault. A cancelled prompt is treated like any other failure. If Hushpad exits on that screen, the vault stays on disk without a Hello wrap, and the next start shows the lock screen with the recovery key, which sets Hello up again after unlocking (F15). Decided by Claude, not yet reviewed by Seth.
- **Alternatives considered:** deleting the half-made vault on a failed enroll, which would force a new recovery key but removes files on a path that could also be hit by a transient error.
- **Consequences:** The in-session rule holds. After a restart in that state, the recovery key opens an empty vault.

## D-300: HP-2 adds the DirectWrite and Direct2D features as dev-dependencies only (2026-12-06)
- **Context:** D-015 needs the `windows` crate's DirectWrite and Direct2D features, and P9.14 says no crate feature without asking Seth. Seth approved them for the HP-2 spike in chat on 6 December 2026 with the words "hp-2 yes".
- **Decision:** The spike's features (`Win32_Graphics_Direct2D`, `Win32_Graphics_Direct2D_Common`, `Win32_Graphics_DirectWrite`, `Win32_Graphics_Dxgi_Common`, plus `Win32_System_Diagnostics_Debug` for the scan) sit under `[dev-dependencies.windows]`, so the app build does not get them. The spike lives in `examples/hp2_spike.rs`, which `cargo build --release` does not compile, so it is not in the app (HP-2 criterion 3). HP-11 moves the Direct2D and DirectWrite features into `[dependencies]` when it first draws in the app.
- **Alternatives considered:** adding the features to `[dependencies]` now, which would grow the app build before any app code uses them.
- **Consequences:** `Cargo.lock` did not change. The example stays in the repo as a record of the method until the pre-review cleanup pass decides whether to archive it.

## D-017: Scripted checks run on the debug sample, and what stays by hand (2026-12-06)
- **Context:** HP-57 (F25, D-011) scripts the manual checks. The debug sample vault has no Windows Hello wrap, so its lock screen takes the recovery key, which is the all-zero phrase. The debug build shares the sign-in registry value and the default shortcut with the installed copy.
- **Decision:** `tools\checks.ps1` drives the debug sample with window messages, real keys on a focused window, and the sample's own settings page, and appends dated PASS, FAIL and SKIP lines to `docs\check-results.md`. The recovery check uses a copy of the sample vault started with `--vault`, so a restart keeps the failure count. Real Hello, signing out, Teams and Discord sharing, the snipping tool, Win+V itself, a real Win+L and sleep, the installer and the tray menu stay on the human list (HP-58). The script never toggles the sign-in setting and never presses the old shortcut, because both belong to the installed copy too. Windows lock and sleep are checked by posting the same messages Windows sends. Decided by Claude, not yet reviewed by Seth.
- **Alternatives considered:** UI Automation for the custom-drawn window (it exposes nothing), and a scratch registry value for the sign-in setting (the debug build writes the same `Hushpad` value as the installed copy, so there is no safe way to test it from the script).
- **Consequences:** A passing run shows the code paths and window state, not what a viewer or Windows itself shows. The script needs the keyboard to itself for about 10 minutes.

## D-301: HP-11 moves the Direct2D and DirectWrite features into the app and shapes with the default script analysis (2026-12-06)
- **Context:** D-300 said HP-11 moves the features into `[dependencies]` when it first draws in the app. P9.14 needs Seth's OK for each crate feature, and Seth gave it in chat on 6 December 2026 ("Yes, move them"). `IDWriteTextAnalyzer::AnalyzeScript` needs a COM callback object, which needs the `windows-core` crate as a direct dependency.
- **Decision:** `Win32_Graphics_Direct2D`, `Win32_Graphics_Direct2D_Common`, `Win32_Graphics_DirectWrite` and `Win32_Graphics_Dxgi_Common` are now in `[dependencies.windows]`. The dev-dependency block keeps only `Win32_System_Diagnostics_Debug` for the spike. `src/editor/render.rs` shapes each line with `DWRITE_SCRIPT_ANALYSIS::default()`, which is right for Latin text. Mixed scripts and right-to-left text need `AnalyzeScript`. That waits for a separate OK to add `windows-core`. Decided by Claude, not yet reviewed by Seth.
- **Alternatives considered:** adding `windows-core` now, which breaks P9.14 without an OK.
- **Consequences:** No new crate, and `Cargo.lock` did not change. Non-Latin scripts shape without script-specific rules until `AnalyzeScript` is added.

## D-302: A caret is a row and a glyph column, with no caret after the last glyph of a wrapped row (2026-12-06)
- **Context:** HP-13 needs a caret and hit testing before the editor control exists (HP-32). `ShapedLine` holds glyph data and no text (D-015), so a caret cannot be a text offset yet.
- **Decision:** `src/editor/caret.rs` holds `Caret { row, col }` over the wrapped rows, where `col` sits before glyph `col`. `ShapedLine` gains `wrapped`, true on every row of a line except its last. A wrapped row allows columns up to one less than its glyph count, because the spot after its last glyph is column 0 of the next row. Up, Down, PageUp and PageDown keep a goal x until a sideways key or a click. HP-14 maps a glyph column to a buffer offset. Decided by Claude, not yet reviewed by Seth.
- **Alternatives considered:** storing a UTF-16 offset in the caret now, which needs a glyph to text map that `ShapedLine` does not carry.
- **Consequences:** A ligature makes glyph columns and characters differ, so HP-14 needs the cluster map kept per row.

## D-303: The editor window tells its parent about an edit with EN_CHANGE, and a ShapedLine keeps byte offsets (2026-12-06)
- **Context:** HP-14 needs typing to start the 500 ms autosave, and a caret column has to map to a buffer offset (D-302). The autosave path in `window.rs` already runs from RichEdit's EN_CHANGE: it marks the tab dirty and unsaved, then `schedule_format` calls `schedule_save`, and each call restarts `TIMER_SAVE`.
- **Decision:** `src/editor/control.rs` sends the same WM_COMMAND with EN_CHANGE to its parent after each edit, so HP-32 changes nothing in the save path and `schedule_save` stays private. `ShapedLine` gains `starts`, the byte offset each glyph begins at, and `end`, the byte offset after the row. They are numbers, not text, so D-015 still holds. `Document` (`src/editor/doc.rs`) keeps the caret as a row and column and converts with those two fields. Typing takes WM_CHAR and WM_IME_CHAR as text, joins surrogate pairs, ignores other control characters, and treats Delete as a WM_KEYDOWN. The window swallows WM_IME_STARTCOMPOSITION and strips the composition and candidate flags from WM_IME_SETCONTEXT, and uses no Imm or TSF call. Decided by Claude, not yet reviewed by Seth.
- **Alternatives considered:** a callback that calls `schedule_save` directly, which would skip the dirty flags. Storing UTF-16 offsets, which needs a second conversion on every edit.
- **Consequences:** A caret between a base letter and a combining mark lands inside a cluster, since each glyph is a caret stop. Selection, word moves and Ctrl chords are left to HP-17 and later tasks. A real input method and the Win+. panel are checked by hand once the control is on screen (docs/manual-checks.md).

## D-304: Wrap off keeps one row per line and shows a horizontal scrollbar from SetScrollInfo (2026-12-06)
- **Context:** HP-16 turns wrap off for the F31 editor. HP-35 adds the settings switch, so the control needs an entry point and no setting yet.
- **Decision:** `Document::set_wrap` reshapes with `Renderer::shape` (no wrapping) when off. `Scroll` gains `left`, kept 0 while lines wrap, and `reveal_x` scrolls sideways just far enough to show the caret. The scrollable width is the widest row plus 1 pixel, so the caret after the last glyph fits. `control::set_wrap(hwnd, bool)` is the entry point for HP-35. The window shows the standard horizontal scrollbar (`ShowScrollBar`, `SetScrollInfo`, WM_HSCROLL) only while wrap is off, and the thumb position comes from `GetScrollInfo` so a long line is not cut to 16 bits. The wheel stays vertical. Decided by Claude, not yet reviewed by Seth.
- **Alternatives considered:** drawing a scrollbar by hand, which is more code and ignores the system's look. Shift+wheel for sideways scrolling, which the criteria do not ask for.
- **Consequences:** The vertical scrollbar is not part of this task. Drawing must subtract `Document::left()` from x when it is switched on (HP-32).

## D-305: windows-core is approved as a direct dependency for AnalyzeScript (2026-12-06)
- **Context:** D-301 left `AnalyzeScript` waiting for an OK to add `windows-core`, which its COM callback object needs. HP-64 holds that work.
- **Decision:** Seth approved `windows-core` as a direct dependency in chat on 6 December 2026. HP-64 may add it. No other crate or feature comes with this approval.
- **Alternatives considered:** keeping `DWRITE_SCRIPT_ANALYSIS::default()` for v1, which shapes mixed and right-to-left text without script-specific rules.
- **Consequences:** `Cargo.toml` and `Cargo.lock` gain one entry when HP-64 runs. `windows` already pulls `windows-core` in, so the size cost is expected to be small, and HP-64 should measure it against `docs/size-report.md`.

## D-306: Dragging selected text moves it on release, and Ctrl at release makes it a copy (2026-12-06)
- **Context:** HP-21 adds drag to move and Ctrl+drag to copy inside one note. The criteria do not say when Ctrl is read, what happens on a drop inside the selection, or what stays selected.
- **Decision:** A plain left press on selected text starts a drag and leaves the selection alone. Nothing changes until the button comes up. A press that never moved is a click and puts the caret there. On release, the text moves to the point under the pointer, or with Ctrl held at that moment a copy goes there. The placed text ends up selected. A drop inside or at the edge of the selection changes nothing. Shift, Alt and double or triple clicks keep their selecting behavior. The drag adds no cursor change and no drop marker, and the move is one change event, so autosave sees it once. Decided by Claude, not yet reviewed by Seth.
- **Alternatives considered:** reading Ctrl at press time, which stops the user from changing their mind mid-drag. A drop marker and a copy cursor, which are polish beyond the criteria.
- **Consequences:** Drag between tabs and drops from other apps (HP-22) build on `drag_press` and `drag_drop`.

## D-307: Undo steps group a word with the spaces after it, and keep 100 steps per note (2026-12-06)

Decided by Claude, not yet reviewed by Seth. Each note's `Document` owns a `History` in `src/editor/undo.rs`. Typed text joins the step before it while the caret is where that step ended, and a letter typed after spaces starts a new step, so one Ctrl+Z removes a word and the spaces after it. A run of Backspace or Delete joins the same way, split at the change between spaces and other text. Cut, paste and a drag move or copy are one step each. History keeps 100 steps and drops the oldest. A new edit clears redo. Ctrl+Y and Ctrl+Shift+Z redo. Step text is stored in `Buffer`, so every copy is overwritten before it is freed, and `wipe` drops the history. HP-24 keeps the history encrypted across a lock.

## D-308: Inline markdown marks hide off the caret's line, with one style flag per byte (2026-12-06)

Decided by Claude, not yet reviewed by Seth. After each edit `Document` parses the note with `markdown::parse` and `src/editor/inline.rs` turns the spans into one flag byte per byte of text: bold, italic, strike, code, link and syntax mark. The renderer shapes each stretch of equal flags as its own run, in the bold, italic, bold italic or Consolas face (the body face if Consolas is missing), and tags each glyph with its flags. A mark is the `**`, `~~`, backtick, `[` and `](url)` syntax around those spans. Marks are left out of the glyphs except on the caret's line, where they stay and draw dimmed. Glyph offsets still count bytes of the note, so the caret, selection and hit testing work as before. Moving the caret to another line reshapes the rows once. Strike draws a line through the text, and a link draws in a link color with an underline. Heading hashes, list bullets and quotes are block syntax and stay for HP-26. A CRLF is parsed as a space and a line feed so it never reads as a blank line. The alternative, hiding marks with a zero-width glyph per mark, would leave a caret column for every hidden byte.

## D-309: Block markdown renders as bold headings, italic quotes, dim bullets and fences, and monospace code (2026-12-06)

Decided by Claude, not yet reviewed by Seth. `src/editor/inline.rs` flags block syntax the same way it flags inline syntax (D-308), with no new face and no new crate. A heading's text is bold at every level, and its hashes are marks, so they hide off the caret's line. Quote text is italic and its `>` shows dimmed on every line. A list bullet or number, a rule and a code fence line draw dimmed on every line. The body of a fenced block draws in the code face. A finished task's text is struck and dimmed, and its bullet is a mark, so a task line leads with its `[ ]` box. The caret line keeps the same styles and shows its marks dimmed (D-308), which is its raw markdown. A heading level 1 and 2 look alike because a size change needs a second font size and its line height; that waits for a later task. Tables and images stay as HP-27 and HP-28 handle them. The alternative, replacing a bullet with a drawn dot, would add a glyph that is not in the text.

## D-310: A table draws as a grid over its hidden source, and shows raw while the caret is in it (2026-12-06)

Decided by Claude, not yet reviewed by Seth. The source lines of a table stay in the text, shaped and given offsets like any other line, so the caret, selection, undo and save work as before. A new look flag, `HIDE`, makes the renderer advance over a glyph without drawing it, and `Document` sets it on every byte of a table. `src/editor/table.rs` shapes each cell once into glyph data, with no note text, and sizes each column to its widest cell plus 10 px a side, at least 40 px. `table::draw` paints the grid with Direct2D: a bold header on a fill, a rule for the delimiter row, a line under each body row, column dividers, and cell text aligned by the delimiter row. Each source row is one text row tall, so `Document::table_rows` gives the grid its row bounds from the shaped rows. While the caret is in the table, from the first row start to the last row end, `HIDE` is cleared and the raw source shows, as the RichEdit editor did. A table's source line that is wider than the view wraps and makes its grid row taller. The alternative, drawing cell text from the note directly, would hand note text to the renderer, which D-015 rules out. Clicking a grid cell is not mapped yet, because the hidden text sits where the glyph advances put it, not under the grid columns.

## D-311: An image draws as a picture over its hidden line, with blank rows for its height (2026-12-06)

Decided by Claude, not yet reviewed by Seth. An image alone on its line keeps its `![image](nm:id)` text, shaped with `HIDE` set like a table's source, so offsets, the caret and undo work as before. Rows are one text line tall, so a picture needs more rows than its line has. `Document::shape_rows` adds blank rows under the line, each with no glyphs and its offset set to the line's end, until the picture and an 8 px gap fit. A caret that moves down into them is on the image line, so the line turns raw, the blank rows go and the picture stops drawing. The caret on the line from the first column to the line's end shows the raw markdown, the same rule as tables (D-310). `Document` decodes a note's pictures through `images::decode`, which caps the pixels at 2560 on the longest side, keeps them by id, and drops the ones the note stops using so their pixels are wiped. An image whose bytes are missing, or any image while the note is locked, stays plain text. The picture is shown at its own size, shrunk to the view width less 24 px and to 420 px tall, scaled with the font. `image::draw` copies the decoded pixels into a Direct2D bitmap on each paint, which is fine for a few pictures and is the first thing to cache if scrolling gets slow. `Document::insert_image` puts the markdown on a line of its own at the caret, for the paste and drop code that HP-32 wires in. The alternative, rows of different heights, would change every row lookup in `Document` and the caret code.

## D-312: The new control flips a task box on the press and opens a link on Ctrl+press (2026-12-06)

Decided by Claude, not yet reviewed by Seth. `Document` keeps the tasks and links of its last parse, and finds the glyph drawn under the pointer, so a click on blank space or on hidden marks hits nothing. A plain press on a task box's `[ ]` or `[x]` flips it as one undoable edit (`Document::toggle_task_at`), leaves the caret and selection where they were, and starts no drag or capture. A Ctrl+press on a link opens its target, and a plain press on a link only places the caret, as in F30. Only `http://`, `https://` and `mailto:` open. The window code's `open_url` stays where it is because the window lane owns `src/window.rs`, so `src/editor/control.rs` has its own copy of the same eight lines. HP-32 deletes the window one when it switches the control on. Link targets are held in `Zeroizing` strings, so they wipe when the parse is replaced and when the note wipes. The control answers WM_SETCURSOR itself, with the hand over a task box, or over a link while Ctrl is held, and the I-beam elsewhere. The press, not the release, flips the box because RichEdit's old path did the same on WM_LBUTTONDOWN. The alternative, flipping on the release, would need a second code path for a drag that starts on a box.

## D-313: The new control runs the autoformat rules on a converted copy, and Enter and Tab run in WM_CHAR (2026-12-06)

Decided by Claude, not yet reviewed by Seth. `src/autoformat.rs` reads the note as UTF-16 with a lone CR between lines, the way RichEdit stored it, and its tests pin that. The new buffer is UTF-8 with LF, so `Document::format` converts the text for each rule (`rule_units`, a CRLF counts as one break), maps the rule's UTF-16 edit back to bytes, applies it, and records it as one undo step with the selection the rule asked for. This leaves `autoformat.rs` and its tests unchanged, and it copies the note once per key press that runs a rule. Enter and Tab run from WM_CHAR, not WM_KEYDOWN, because TranslateMessage sends a WM_CHAR for them even when WM_KEYDOWN returns 0, and the rule has to decline before the plain character goes in. Shift+Enter and Shift+Tab arrive there as well. A rule that declines (Enter outside a list, Tab outside a list or table) falls through to `Document::char`. Ctrl+B, I, E, Shift+X, K, 0 to 6 and Ctrl+Enter run from WM_KEYDOWN in `control.rs`. A URL pasted over a selection goes through `paste_link` first. `window.rs` still has its own `autoformat_key` for the RichEdit path, which HP-32 deletes. The alternative, porting `autoformat.rs` to UTF-8 with LF, would rewrite about 650 lines and their tests for no change in behavior.

## D-314: Undo history is sealed under the vault key at a lock and kept in memory only (2026-12-06)

Decided by Claude, not yet reviewed by Seth. At a lock, `Document::seal_history` encodes the undo and redo steps into one exact-size buffer, passes it to a cipher the caller supplies, drops the plaintext steps (each text copy is already wiped by `Buffer`), and wipes the encoded buffer. The caller passes `Vault::seal_blob`, which encrypts with XChaCha20-Poly1305 under the vault key and a fresh nonce, with the note's id as associated data so a history cannot be opened for another note. The vault key stays private to `src/vault.rs`. The result, `Sealed`, is bytes with no serializer and no path to disk, so a quit drops it and the vault file format does not change. After the next unlock the window gives each note its `Sealed` and `Document::restore_history` opens it with `Vault::open_blob`. A history that does not open (wrong key, damaged bytes) comes back empty, so Ctrl+Z has nothing to undo and nothing else breaks. A note that was locked with its own password has no editor text to undo against, so it keeps no history. The window must keep the `Sealed` values in a map by note id, outside the tabs, because `unlock` builds new editors. That wiring lives in `src/window/session.rs` `lock` and `unlock` and waits for HP-32, which switches the control on (D-312). The alternative, keeping the history in plaintext across the lock, would leave typed text in memory with no key needed.

## D-315: Find and Search all read the new control through `Document` in UTF-16 units (2026-12-06)

Decided by Claude, not yet reviewed by Seth. `Document::find`, `count_matches`, `selection_units`, `select_and_reveal` and `search_units` take and return UTF-16 unit offsets over the note as UTF-16 with one CR per line break, the text `src/search.rs` already reads. The find bar, `find_all.rs` hits and `search::snippet` keep their offsets unchanged, so HP-32 swaps only the editor calls in `src/window.rs` and `src/window/find_all.rs`. Matching is the same case-folding `search::find_all` uses for Search all, so Ctrl+F and Ctrl+Shift+F agree. Each call makes one wiping copy of the text and maps units to bytes, which is cheap next to a keypress and keeps the buffer itself free of a second index. F3 on the last match wraps to the first, Shift+F3 on the first wraps to the last, and a miss moves nothing. The window edits wait for HP-32 (D-312, D-313). The alternative, byte offsets, would have forced every `Hit` and snippet to change.
