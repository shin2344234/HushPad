# Interview log: Hushpad

Maintained by /grill. This is how the interview resumes after /clear or a new session.
"State" is rewritten after every answer. "Answers" is append-only: never edit or delete an old entry.

## State
- Mode: adopt-complete
- Release: v1
- Current phase: 4 (edge-case pass after /scope-check found readiness items 6, 7 and 8 short). Agenda: save failure (done P4.1), Hello cancelled at unlock (done P4.2), export write failure (done P4.3), bad or huge image (done P4.4), find or search with no match (done P4.5), Library save failure (done P4.6). Flow lines for F31 and F33 and the four doc mismatches fixed. Phase summary confirmed by the user ("looks good", 2026-12-05). Given/When/Then rewrite of PRD criteria done by Claude with no change in meaning. Next: /scope-check.
- Phases complete: gaps (summary confirmed by the user 2026-12-05), 9 (scorecard 2026-12-05), 4 (edge cases, confirmed 2026-12-05; all 132 PRD criteria now in Given/When/Then form). Stack, data model and build skeleton checked in phase 9.
- Gaps progress: open questions answered through P0.47 (F28 and F29 criteria confirmed, F33 Library designed). Gaps done (P0.1 to P0.50). Phase 9 started with the F31 deep dive: IME settled (P9.1), undo depth settled (P9.2). Undo storage settled (P9.3). Selection settled (P9.4). Drag scope settled (P9.5). Wrap and scrolling settled (P9.6). F31 deep dive complete. Core-loop walk done (install, first run, show, type, hide, lock, unlock). Gaps settled: first run without Hello (P9.7), editor drawing stack (P9.8, D-015). Build skeleton is the passing Exists line. Data model (P9.11) and signing cost (P9.12) settled. Readiness scorecard done (P9.13): every required item green. Phase 9 complete. Next: /scope-check.
- Last updated: 2026-12-05

## Raw idea
Adopted from an existing app. Summary of the design docs: Hushpad is a small native Windows notes
app that a global shortcut shows and hides, with markdown that renders as you type in tabs, kept
encrypted on disk until Windows Hello or a 24-word recovery key unlocks it.

Sources: `README.md`, `docs/manual-checks.md`, `tools/memscan.ps1`, `tools/hotkey-timing.ps1`.
The README was written after the build, so there is no separate statement of intent. The status
of every feature is in `docs/adopt/inventory.md`.

## Answers
<!-- Format per entry:
### P<phase>.<n> <short question>
**Q:** ...
**A:** <user's answer, close to their words>
**Follow-ups / decisions:** ...
-->

### P0.1 D1: README exe size versus the build
**Q:** The README says about 920 KB and the 2026-12-05 release build is 964,096 bytes. Update the README, find what grew, or drop the number?
**A:** Update the README.
**Follow-ups / decisions:** The code is right. F27's size criterion now uses the measured size, and the README line 5 fix is listed as missing work on F27 in the inventory.

### P0.2 F28: tab drag to reorder
**Q:** Tab drag is in the code and no doc. Keep and document, list as OUT, or remove?
**A:** Keep and document.
**Follow-ups / decisions:** F28 gets a PRD section and an IN line, status Built. Its three criteria are ASSUMPTION (from code), to confirm with the other features' lists.

### P0.3 F29: tab strip x and + buttons
**Q:** The x (delete behind the Ctrl+W confirm) and + (new note) buttons are in the code and no doc. Keep and document, keep + and drop x, list as OUT, or remove?
**A:** Keep and document.
**Follow-ups / decisions:** F29 gets a PRD section and an IN line, status Built. Criteria are ASSUMPTION (from code).

### P0.4 F30: task-box click and Ctrl+click links
**Q:** A plain click toggles a task box and Ctrl+click opens a link. Keep as is, move task toggling to Ctrl+click, list as OUT, or remove? Risk raised: a stray click can check a task unnoticed.
**A:** Keep both as is.
**Follow-ups / decisions:** F30 gets a PRD section and an IN line. Status Built (unverified), since no unit test covers the click path. Criteria are ASSUMPTION (from code).

### P0.5 What "done" means for v1
**Q:** Is v1 the 16 October installer already in use, a new tagged build after the manual checks pass, or a tag on current master without the checks?
**A:** A new tagged build.
**Follow-ups / decisions:** The October installer counts as a pre-release. SCOPE "v1 is done when" lines for manual checks, the backoff and erase tests, and the installer from the tagged commit are confirmed. The README memory figure stays ASSUMPTION until the tray measurement is settled (F27).

### P0.6 Who runs the manual checks
**Q:** Some checks need Teams or Discord, a second account or a second device. Will you run them all yourself, and should each run be recorded with a date and result?
**A:** "you should devise ways to do all the tests yourself"
**Follow-ups / decisions:** Claude scripts the checks. Open follow-up: the steps that need a real Windows Hello prompt or a Windows sign-in cannot be done by Claude, since they need Seth's face, fingerprint, PIN or password. Asked whether those stay as a short manual list.

### P0.7 Human-only steps and a results record
**Q:** How are the real Hello and real sign-in steps handled, and should every run leave a dated pass/fail record that the v1 tag depends on?
**A:** Simulate the events, plus a short list for Seth. Yes, a results file.
**Follow-ups / decisions:** Recorded as D-011. Scripts drive a debug build on the test vault and send lock, sleep and sign-in events. Capture hiding is checked through the Windows capture APIs. About six steps needing real Hello or sign-in stay for Seth, run once on the release build before tagging. SCOPE "done when" and R-2 updated.

### P0.8 Built (unverified) features in daily use
**Q:** F2, F3, F9, F13, F14, F20, F21, F22, F24 and F26 have no test or recorded check. Has any misbehaved in use since 16 October?
**A:** "i havent really used it. its just been running but i havent had any issues with it"
**Follow-ups / decisions:** No evidence for or against. The features stay Built (unverified). The D-011 scripted checks must cover them, including F2, F3, F9, F13, F20 and F26, which `docs/manual-checks.md` does not mention today. Note for phase 9 and the success metric: the app has had almost no real use.

### P0.9 Partial features: F4 lost monitor, F18, F27
**Q:** F4: when the saved monitor is gone, open on the nearest monitor at the saved size, center on primary, or keep what the code does?
**A:** Nearest monitor.
**Follow-ups / decisions:** New F4 criterion; the code currently drops the saved placement (`placement.rs` `restore`), so F4 stays Partial with this as missing work. F18's missing tests are already a v1 gate (P0.5). F27's tray memory gets measured by the D-011 scripts.

### P0.10 R-3: RichEdit residue after lock
**Q:** RichEdit leaves up to 3 copies of typed note text in freed memory after a lock. Accept for v1, spike a cheap mitigation for half a day, or fix before v1?
**A:** Fix before v1.
**Follow-ups / decisions:** Challenged: a full fix may mean replacing RichEdit, weeks of work, and it adds a second hard piece to v1. Accepted as the user's call. F16 gains a criterion (memscan finds no typed text after lock) and drops to Partial. The SCOPE OUT line for RichEdit buffers is removed. R-3 is now a v1 blocker. The approach is still open.

### P0.11 How to remove the RichEdit residue
**Q:** Restart the process on lock, hook RichEdit's frees, write Hushpad's own editor control, or spike the first two?
**A:** Own editor control.
**Follow-ups / decisions:** Recorded as D-012. ARCHITECTURE and R-3 updated. Size flag raised next: this rewrites the editor behind F6 to F11, F22 and F30.

### P0.12 Which release gets the custom editor
**Q:** Ship v1 with the restart-on-lock fix and the editor in v2, make v1 wait for the editor, or ship v1 on RichEdit with the residue stated?
**A:** v1 waits for the editor.
**Follow-ups / decisions:** Challenged on size (weeks, rebuilds F6 to F11, F22, F30). Accepted. New feature F31 added to v1 IN, status Missing, with a PRD section. Risk R-6 added. F31 needs a phase 4 deep dive (IME, undo, selection, screen reader).

### P0.13 Supported Windows versions
**Q:** README says Windows 11, the installer allows Windows 10. Which does v1 support?
**A:** Windows 11 only.
**Follow-ups / decisions:** PRD platforms line updated. F24 drops to Partial: the installer's MinVersion must rise to 10.0.22000. Logged as C1 in sources.md.

### P0.14 Success metric for v1
**Q:** A month after v1, what concrete thing tells you it worked? Where do the notes live today?
**A:** "using it instead of notpad++"
**Follow-ups / decisions:** The current workaround is Notepad++, now in the SCOPE problem line. The metric still needs a measurable form; follow-up asked.

### P0.15 Measurable form of the metric
**Q:** No new private note files from Notepad++ in 30 days, Hushpad opened on 20 of 30 days, or the user's judgment?
**A:** No new private notes.
**Follow-ups / decisions:** PRD section 6 metric set: 30 days after the v1 tag, private notes moved into Hushpad and no new private note file saved from Notepad++, checked by modified dates.

### P0.16 Audience and price
**Q:** Just me and free, a free public release, or paid?
**A:** Free, public release.
**Follow-ups / decisions:** The SCOPE target user ("one person on their own PC") now has to cover strangers too. That opens distribution channel, code signing (SmartScreen warns on unsigned installers), a support channel, and competitors. Asked one at a time.

### P0.17 Competitors
**Q:** Why would a stranger pick Hushpad over Standard Notes, Joplin, Notepad++ with NppCrypt or Obsidian with an encryption plugin?
**A:** "i dont know, will my app do anything differently or more securely than those apps?"
**Follow-ups / decisions:** Claude checked (2026-12-05). Joplin encrypts only for sync, and its local SQLite database is plaintext (discourse.joplinapp.org/t/is-the-local-database-unencrypted/35084). Standard Notes encrypts local data, and a passcode encrypts the keys on desktop (standardnotes.com/help/79). Notepad++ "session snapshot and periodic backup" keeps recovery copies of changed documents (community.notepad-plus-plus.org/topic/21782). Positioning question asked next.

### P0.18 Positioning for the public release
**Q:** Encrypted swap for Notepad++, hardened private notes, or a personal tool shared as is?
**A:** Hardened private notes.
**Follow-ups / decisions:** Challenged: strangers expect a security review behind that claim, and v1 has none. Accepted. PRD competitors line written. Risk R-7 added. Follow-up asked on review versus an "unaudited" statement.

### P0.19 Outside review
**Q:** State it's unaudited, wait for a paid outside review, or ask for community review?
**A:** State it's unaudited.
**Follow-ups / decisions:** New SCOPE "done when" line. R-7 mitigation updated. Still open from P0.16: distribution channel, code signing, support channel.

### P0.20 Accessibility
**Q:** Keyboard plus high contrast with screen readers LATER, full with UI Automation in the new editor, or nothing stated?
**A:** Keyboard and high contrast.
**Follow-ups / decisions:** The code reads no high-contrast setting, so F32 added as Missing. Screen readers go to LATER and the README must say so. PRD NFR line written.

### P0.21 Version number
**Q:** Ship the public v1 as 1.0.0 or 0.2.0?
**A:** 1.0.0.
**Follow-ups / decisions:** PRD section 7 records version 1.0.0 and tag `v1.0.0`. `Cargo.toml` still says 0.1.0 and must change before tagging.

### P0.22 Channel, signing and bug reports
**Q:** GitHub unsigned, GitHub signed, or winget too? And how do strangers report bugs?
**A:** "github signed, use the same signing as my crimson desert mods". Issues plus private security reports.
**Follow-ups / decisions:** Claude read `release-kit`'s sign.ps1: Azure Trusted Signing through signtool and its dlib, `az login` as the credential. Recorded as D-013. New SCOPE "done when" line for signed binaries on a GitHub release.

### P0.23 Target user for a public v1
**Q:** Same profile for any person, also PCs without Hello, or shared and work PCs too?
**A:** Same profile, any person.
**Follow-ups / decisions:** SCOPE target user rewritten. No-Hello PCs are unsupported and the README must say so.

### P0.24 Security review before v1
**Q:** (raised by the user while the remaining assumptions were pending)
**A:** "before this is finished i want to use my claude CVP account to review the app for any security issues and any places where the safety and encryption is weak or broken."
**Follow-ups / decisions:** A Claude security review run from Seth's CVP account becomes a v1 gate. Claude in this session cannot switch to that account, so Seth starts that review there. An AI review is not an independent audit, so the P0.19 "no outside review" statement still applies. Timing asked next.

### P0.25 Review timing and findings
**Q:** Review now and on the tag, now only, or the release candidate only? Report and tasks, or report only?
**A:** Release candidate only. Report file plus tasks.
**Follow-ups / decisions:** Recorded as D-014 and a SCOPE "done when" line. A finding late in the cycle can push the tag back.

### P0.26 Review model
**Q:** (added by the user)
**A:** "the cvp review will be with mythos"
**Follow-ups / decisions:** D-014 now names the Mythos model on the CVP account.

### P0.27 Which account runs the review
**Q:** (added by the user)
**A:** "make sure that the cvp review can only be ran on my other account since this one doesnt have cvp access."
**Follow-ups / decisions:** D-014 and a new `CLAUDE.md` section say sessions on this account never run the review or write its report. They stop and ask Seth. Fixing findings here is allowed.

### P0.28 Remaining assumptions
**Q:** Are these right: the problem sentence; sync OUT; offline and English only; F2 second launch shows the running copy, F5 deleting the last note leaves one empty note, F1 a taken shortcut shows as a failure in settings?
**A:** "all right"
**Follow-ups / decisions:** All confirmed. ASSUMPTION tags removed from the matching lines in SCOPE.md and PRD.md.

### P0.29 Memory number
**Q:** Report what v1 measures, a 5 MB budget, or keep 3.5 MB as a budget?
**A:** Report what v1 measures.
**Follow-ups / decisions:** SCOPE "done when" and F27 now say the README states measured size and memory for v1.0.0, with no budget.

### P0.30 Unsaved-document workflow
**Q:** (raised by the user while F28's criteria were pending)
**A:** "i tend to use notepad++ by creating a new document and never saving it to disk and keeping it in memory. I want to make sure this is a first class feature and safe and secure."
**Follow-ups / decisions:** Claude pointed out that Notepad++'s "session snapshot and periodic backup", on by default, keeps copies of unsaved documents on disk in plain text so they survive a restart. Asked which behavior Seth means: survive restarts (the encrypted vault) or never touch the disk.
Claude checked this PC: Notepad++ has `isSnapshotMode="yes"` and `%APPDATA%\Notepad++\backup` holds 22 files (counted, not opened).

### P0.31 Which behavior for the unsaved-document workflow
**Q:** Every note encrypted and surviving restarts (as today), also memory-only notes, or memory-only by default?
**A:** Every note, encrypted.
**Follow-ups / decisions:** No new feature. F5 and F12 already give it: Ctrl+T, type, no file name or save, autosaved encrypted. The README must say so and warn about Notepad++'s plain-text backup folder. Suggestion parked in LATER: import unsaved Notepad++ tabs.

### P0.32 F28 criteria and keyboard reorder
**Q:** Are F28's three criteria right, and should Ctrl+Shift+PgUp/PgDn move the current tab?
**A:** "yes to all"
**Follow-ups / decisions:** Criteria confirmed. New criterion for the keyboard move. The code ignores Shift there today, so F28 is Partial.

### P0.33 F29 criteria
**Q:** Are F29's criteria right (+ opens a new note like Ctrl+T; x deletes through the Ctrl+W confirm; x acts on release)?
**A:** 1 and 3 yes. On 2: "The user needs a way to keep a tab but still close it. can you create a note vault and let the user right click a tab and vault the note with a name for later retrieval? Make sure that the vault has a useable folder structure."
**Follow-ups / decisions:** All three criteria confirmed. The request is a new feature: put a note away under a name, inside folders, and bring it back later. "Vault" already names the encrypted store, so the feature needs its own word. Asked first whether it ships in v1.

### P0.34 Release for putting notes away
**Q:** LATER as v1.1, v1 minimal, or v1 full?
**A:** v1, full.
**Follow-ups / decisions:** Challenged on size: it needs a new folder screen on top of the weeks-long F31. Accepted. F33 added to v1 IN as Missing, with a stub PRD section. Risk R-8 added for scope growth. Flow questions follow, one at a time.

### P0.35 Name for F33
**Q:** Library, Archive, Shelf or Drawer? (Vault already names the encrypted store.)
**A:** Library.
**Follow-ups / decisions:** F33 is "Library". Menu wording to settle in the flow.

### P0.36 F33 flow: moving a note to the library
**Q:** After "Move to library...", what happens click by click? Prefilled name, picking or creating a folder, a name already taken?
**A:** "after clicking move to library it should ask what you want to name it and what shelf to put it in."
**Follow-ups / decisions:** Folders in the library are called shelves. The dialog asks for a name and a shelf. Prefill, creating a shelf in the dialog, nesting and duplicate names still open.

### P0.37 F33 shelf nesting
**Q:** Nested shelves, one level, or two levels?
**A:** Nested shelves.
**Follow-ups / decisions:** Any depth. Criterion added.

### P0.38 F33 dialog prefill and new shelves
**Q:** What is filled in when the dialog opens? How is a new shelf made while moving a note?
**A:** Empty name, last shelf. A "New shelf" button in the dialog.
**Follow-ups / decisions:** Two criteria added. With no shelf used yet, the library root is selected. ASSUMPTION

### P0.39 F33 duplicate names
**Q:** A name already on that shelf: ask to rename, auto-number, or allow duplicates?
**A:** Ask to rename.
**Follow-ups / decisions:** Criterion added. Case-insensitive comparison, the Windows convention, is ASSUMPTION.

### P0.40 F33 opening the library
**Q:** How is the library opened, what does it look like, how does a note come back, and does it leave the library?
**A:** "a hotkey or an icon next to the new note plus icon, I'm thinking an open library book icon unless you have a better idea"
**Follow-ups / decisions:** Open-book icon beside +, plus a shortcut. Claude agreed with the icon and found Ctrl+O unused. Shortcut, layout and what happens on reopen still open.

### P0.41 F33 shortcut and reopen
**Q:** Ctrl+O, Ctrl+Shift+O or Ctrl+Shift+L? On reopen, does the note move out, stay linked, or open as a copy?
**A:** Ctrl+O. Moves out.
**Follow-ups / decisions:** Criteria updated. On moving a reopened note back, the dialog offers its old shelf and name, which refines P0.38's empty-name rule for that case. This was part of the chosen option, so it is confirmed.

### P0.42 F33 library panel
**Q:** Does the library replace the editor or open a window? What is on it, and how is a note opened?
**A:** "add a library button to the left of the settings button that opens a panel on the right that outlines the library where you can open a note from there."
**Follow-ups / decisions:** A right-side panel with the shelf tree and notes. The button now sits left of the settings gear, which differs from P0.40 (beside +). Asked which.

### P0.43 F33 button place and opening a note
**Q:** Book button left of the gear, next to +, or both? Open a note by double-click or Enter, or single click?
**A:** Left of the gear. Double-click or Enter.
**Follow-ups / decisions:** Replaces P0.40's placement. Pressing the button or Ctrl+O again closes the panel. ASSUMPTION

### P0.44 F33 library actions and shelf delete
**Q:** Which actions does the panel offer? What happens when a shelf with contents is deleted?
**A:** Rename (F2), move by drag and drop, delete (Del), new shelf (Ctrl+Shift+N). Delete a full shelf behind a confirm with a count.
**Follow-ups / decisions:** Criteria added. Ctrl+X and Ctrl+V give a keyboard move. Two ASSUMPTIONs: a name clash on move asks to rename, and a shelf can't move into itself.

### P0.45 F33 search and note rows
**Q:** Search names and text, names only, or fold into Ctrl+Shift+F? What does each note row show?
**A:** Names and text. Name only, with the date in a tooltip.
**Follow-ups / decisions:** Criteria added. Password-protected notes match by name only.

### P0.46 Close confirm and the library
**Q:** On x or Ctrl+W with text: Library/Delete/Cancel, keep Delete/Cancel, or x moves and Ctrl+W deletes?
**A:** Library, Delete, Cancel.
**Follow-ups / decisions:** Move to library is the default button. F5 and F29 criteria changed, both now Partial.

### P0.47 F33 defaults
**Q:** Library metadata encrypted in the vault; locking closes and clears the panel; an empty-library message; moving the last tab leaves an empty note; per-note passwords carry into the library. Right?
**A:** "yes to all"
**Follow-ups / decisions:** Five criteria added. F33's flow is complete apart from its ASSUMPTION lines.

### P0.48 F33 assumptions
**Q:** Name clash on move asks to rename and a shelf can't move into itself; a second press closes the panel; names match regardless of case; the first move selects the library top. Right?
**A:** "yes to all"
**Follow-ups / decisions:** All four confirmed and their ASSUMPTION tags removed from the PRD.

### P0.49 F30 criteria
**Q:** Plain click toggles a task box and autosaves; Ctrl+click opens http, https and mailto links only; a plain click on a link places the cursor. Right?
**A:** "yes"
**Follow-ups / decisions:** Confirmed.

### P0.50 F32 live switch
**Q:** Should switching high contrast change Hushpad's colors right away, without a restart?
**A:** "right away"
**Follow-ups / decisions:** Confirmed. Both gap lists are now empty, so the grill moves to phase 9.

### P9.1 F31 IME input
**Q:** IMEs see every keystroke and some keep learning dictionaries of typed text on disk. What should the new editor do with IME input in v1: plain characters only, basic IMM32 composition, full TSF, or block IMEs?
**A:** Plain chars only.
**Follow-ups / decisions:** The editor takes finished characters through WM_CHAR, so the Win+. emoji panel and simple input work. No composition window and no TSF text store. CJK composition goes to LATER.

### P9.2 F31 undo depth and lifetime
**Q:** Per tab wiped on lock, per tab kept across a lock, unlimited until lock, or single-step?
**A:** Per tab, survives lock.
**Follow-ups / decisions:** Each tab keeps its own history, about 100 steps, typing grouped by word, Ctrl+Z and Ctrl+Y. History must still be readable after unlock. Challenged: plaintext history in memory while locked would fail the F31 memscan criterion, so it has to be encrypted at lock. Where it lives is the next question (P9.3).

### P9.3 F31 where undo history lives while locked
**Q:** Encrypted in memory until app exit, in the vault file so it survives a restart, or in memory with a time limit?
**A:** Memory, until app exit.
**Follow-ups / decisions:** At lock, each tab's history is encrypted under the vault key and kept as ciphertext in memory, and the plaintext buffers are wiped. Unlock decrypts it. Quitting Hushpad or restarting Windows drops it. The vault format does not change.

### P9.4 F31 selection extras
**Q:** Baseline selection is in (Shift+arrows, Ctrl+Shift+arrows, Shift+Home/End, mouse drag, double-click word, Ctrl+A). Which extras ship in v1: triple-click paragraph, drag to move text, Alt+drag column select, Shift+click extends?
**A:** All four.
**Follow-ups / decisions:** Challenged: column select is new work RichEdit never did, and drag-and-drop adds OLE, so this grows R-8. Accepted. Whether text may be dragged out to other apps is the next question (P9.5).

### P9.5 F31 drag scope
**Q:** Within Hushpad only, into and out of Hushpad, or within one note only?
**A:** Within Hushpad only.
**Follow-ups / decisions:** Drag moves or copies text inside a note and between Hushpad tabs. Dropping outside Hushpad does nothing. Text dropped in from other apps goes into the note.

### P9.6 F31 scrolling and line wrap
**Q:** Always wrap at the window edge, wrap prose but let code and tables scroll sideways, or wrap by default with a settings toggle?
**A:** Wrap toggle in settings.
**Follow-ups / decisions:** Wrap is on by default. A switch on the F20 settings page turns it off, which adds a horizontal scrollbar. The wheel follows the Windows lines-per-notch setting and the caret stays in view while typing, in both modes. Challenged: two layout modes to build and test, adding to R-8. Accepted. Tables and images need no separate F31 question, since F31 already requires the F7, F8 and F11 criteria to pass on the new control. F31 deep dive complete.

### P9.7 First run without Windows Hello (core-loop walk gap)
**Q:** A new user's PC has no Hello PIN, face or fingerprint. Explain and stop, ask for the recovery key at every unlock, or check for Hello before showing the key?
**A:** Explain and stop.
**Follow-ups / decisions:** After the recovery key, a screen says Hushpad needs Windows Hello, with a button that opens Settings > Sign-in options (`ms-settings:signinoptions`) and a Try again button. The notes screen does not open until Hello enrolls. This changes shipped behavior: `src/window/session.rs` `Work::Setup` unlocks today and tells the user to use the recovery key until Hello works. F13 moves to Partial. The recovery key still unlocks an existing vault when Hello breaks later (F15).

### P9.8 F31 drawing stack (core-loop walk gap)
**Q:** D-012 doesn't say how the editor draws text. DirectWrite glyph runs, DirectWrite text layouts, or GDI with Uniscribe?
**A:** DirectWrite glyph runs.
**Follow-ups / decisions:** Recorded as D-015. Hushpad shapes with `IDWriteTextAnalyzer` and draws glyph runs through Direct2D, so the renderer never holds note text. Color emoji work. Wrap and hit testing are Hushpad code, which adds to R-6.

### P9.9 Copy and paste with other apps (raised by the user)
**Q:** (Unprompted) "keep in mind i will want to copy and paste into and out of hushpad."
**A:** Copy and paste must work both ways with other apps.
**Follow-ups / decisions:** Already in v1: F22 covers copy out, and paste in works through RichEdit today. P9.5 blocks only drag and drop out, not the clipboard. Added an F31 criterion that the new editor keeps Ctrl+C, Ctrl+X, Ctrl+V and Shift+Insert working with other apps, with copies going through the F22 private path.

### P9.10 F22 clipboard clear time
**Q:** Text copied out of Hushpad clears after 30 s unless replaced. Keep 30 s, make it a setting, clear on lock, or never clear?
**A:** Keep 30 s.
**Follow-ups / decisions:** F22 ships as built. No change.

### P9.11 Where Library data lives (readiness gap, data model)
**Q:** Shelf tree and put-away note entries inside the encrypted `index.nm`, or a new `library.nm`?
**A:** Inside index.nm.
**Follow-ups / decisions:** ARCHITECTURE data model updated. A note is in the tab order or the library, never both, and a move is one atomic index write. Undo history (memory only) and the wrap setting added to the data model too.

### P9.12 Signing cost (readiness, integrations)
**Q:** Does signing Hushpad with the mods' Azure Trusted Signing account add any cost?
**A:** No new cost.
**Follow-ups / decisions:** ARCHITECTURE external services table updated.

### P9.13 Readiness scorecard
**Q:** (Scored by Claude after the walk.)
**A:** All 18 required items green. Recommended: 24 (scale) yellow, with no launch or 6-month user estimate. It is listed in PRD open questions.
**Follow-ups / decisions:** Next step is /scope-check.

### P9.14 Simple, small and low memory before the CVP review
**Q:** (Unprompted) "keep the code as simple as possible and as small and low memory usage as possible when 1.0 is reached before we to the CVP review." Asked what gates the review: cleanup pass plus no growth over 10%, hard budgets, cleanup pass only, or a guideline.
**A:** "cleanup pass and looks at difference between current numbers and v1.0"
**Follow-ups / decisions:** A cleanup pass runs before the D-014 review. A report compares today's numbers with the v1.0 candidate's, with no limit (P0.29 still holds). Today's memory figure is from the debug build while visible, so the baseline must be measured on the release build, in the tray and visible, before F31 work starts. Added to SCOPE "done when" and to CLAUDE.md as a rule for every task.

### P4.1 F12/F16 save failure, then a lock
**Q:** Today a lock wipes the tabs even when the save just failed (`session.rs` `lock` ignores `save_all`'s result), losing edits silently. Block the lock and keep retrying, lock anyway keeping the edits as ciphertext, or lock anyway with a warning?
**A:** Block lock, keep retrying.
**Follow-ups / decisions:** While a save is failing, the timer and the Windows lock or sleep triggers skip the lock. A red bar in the window says notes aren't saved yet. Ctrl+L asks whether to lock and lose the unsaved edits or stay open, with Stay open as the default. Saves retry every 5 s. Hiding still works. Challenged: after Win+L, notes stay unlocked in a hidden window for as long as saving fails. Accepted, recorded as R-9. F12 moves to Partial.

### P4.2 F14 Hello cancelled or failed at unlock
**Q:** Today Hushpad stays on the lock screen with Windows' reason in red, offers "Unlock with Windows Hello" and "Use recovery key", and a cancel doesn't count toward the backoff. Keep as built?
**A:** Keep as built.
**Follow-ups / decisions:** Documented as F14's edge case from the code. No change, so F14 stays Built (unverified).

### P4.3 F19 export failing partway
**Q:** Images are written before the .md, so a failure leaves unencrypted images behind. Remove what it wrote, leave the files and name them, or keep as built?
**A:** Remove what it wrote.
**Follow-ups / decisions:** A failed export deletes the image files and the images folder it created, then says nothing was left behind. Overwrite already asks first (`OFN_OVERWRITEPROMPT`), documented from the code. F19 moves to Partial.

### P4.4 F11 bad or huge images
**Q:** Non-images and files over 200 MB are skipped with one message; up to 20 MB keeps original bytes; bigger is re-encoded to PNG at 4096 px max; display decodes at 2560 px max. Keep, keep and fix the message, or change limits?
**A:** Keep, fix the message.
**Follow-ups / decisions:** Limits stay. A file over 200 MB gets its own message. F11 moves to Partial for that message.

### P4.5 F9 and F10 with no match
**Q:** "No matches" or "3 of 7" in the find bar with wrap-around; search-all shows a prompt when empty, "No matches in your open notes." on none, caps at 50 per note and 500 total, skips password-locked notes, and leaves library notes to the library panel. Keep as built?
**A:** Keep as built.
**Follow-ups / decisions:** Documented from the code. No status change.

### P4.6 F33 Library save failure
**Q:** A library action is one index write. On failure, undo the action and say so, or apply it and retry like notes?
**A:** Undo the action, say so.
**Follow-ups / decisions:** Screen and disk never disagree. The tab stays open or the note stays where it was, and a message names the reason and says nothing was moved. Edge-case agenda complete.

## Assumptions awaiting confirmation
- [x] (answered P0.32) F28 criteria (ASSUMPTION from code), plus whether Ctrl+Shift+PgUp/PgDn should move the current tab for keyboard-only use (P0.20).
- [x] (answered P0.33) F29 criteria (ASSUMPTION from code).
- [x] (answered P0.48) F33: a name clash on move asks to rename; a shelf can't move into itself or its own shelves. ASSUMPTION (P0.44)
- [x] (answered P0.48) F33: a second press of the book button or Ctrl+O closes the library panel. ASSUMPTION (P0.43)
- [x] (answered P0.48) F33: note names on a shelf compare without regard to case. ASSUMPTION (P0.39)
- [x] (answered P0.48) F33: with no shelf used yet, the dialog selects the library root. ASSUMPTION (P0.38)
- [x] (answered P0.36 to P0.47) F33 (P0.34, named Library P0.35): click-by-click flow, folder operations, search, edge cases.
- [x] (answered P0.49) F30 criteria (ASSUMPTION from code).
- [x] (answered P0.50) F32: switching high contrast on or off updates Hushpad without a restart.
- [x] (target user answered P0.23) The problem statement and target user in SCOPE.md (one person, own PC, Hello set up, keyboard first). The problem statement half is confirmed in P0.28.
- [x] (answered P0.28) Sync between PCs is OUT for v1.
- [x] (answered P0.28) The app is offline only and English only.
- [x] (answered P0.28) F2: a second launch shows the running copy and leaves no second process.
- [x] (answered P0.28) F5: deleting the last note leaves one empty note.
- [x] (answered P0.28) F1: a taken shortcut shows up as a failure in settings.
- [x] (answered P0.29) The README's memory number in SCOPE.md "v1 is done when" must match a fresh build. (The other three lines were confirmed in P0.5, and the size half in P0.1.)

## Open questions
Drift and conflicts first.
- [x] (answered P0.1) D1: the README says the exe is about 920 KB, and the 2026-12-05 release build is 964,096 bytes. Update the README, or find out what grew?
- [x] (answered P0.2) F28: tab drag to reorder is in the code and no doc. Keep and document it, list it as OUT, or remove it?
- [x] (answered P0.3) F29: the tab strip's x and + buttons are in the code and no doc. The x deletes the note behind a confirm. Keep and document, list as OUT, or remove?
- [x] (answered P0.4) F30: clicking a task box checks it, and Ctrl+click on a link opens the browser. Keep and document, list as OUT, or remove?
- [x] (answered P0.5) What does "done" mean for v1? Is it the 16 October installer already in use, or a new tagged build after the manual checks pass?
- [x] (answered P0.6, P0.7) Should the manual checks become a recorded pass/fail run before release, and who runs the ones that need Teams, Discord or a second account?
- [x] (answered P0.8) Built (unverified) features to confirm work as documented: F2, F3, F9, F13, F14, F20, F21, F22, F24, F26.
- [x] (answered P0.9) Partial features to settle: F4 (restore on the right monitor), F18 (recovery-key backoff and erase have no unit test), F27 (release memory in the tray not measured).
- [x] (answered P0.10) R-3: RichEdit keeps up to three copies of typed note text in freed memory after locking. Accept for v1 as the README says, or look for a fix?
- [x] (answered P0.13) Platforms: the README says Windows 11 for the app, the installer allows Windows 10. Which is supported?
- [x] (answered P0.14, P0.15) Success metric for v1 (rubric item 19): none in the docs.
- [x] (answered P0.16, P0.17, P0.18) Monetization (item 20) and competitors (item 26): not in the docs. Personal tool, free?
- [x] (answered P0.20) Accessibility (screen readers, high contrast) is not mentioned anywhere. In or out for v1?
- [x] (answered P0.22) Public release (P0.16): distribution channel and code signing, and how strangers report bugs.
- [x] (answered P0.21) Version number: `Cargo.toml` still says 0.1.0. What version does v1 ship as?
