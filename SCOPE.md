# SCOPE: Hushpad

The release fence. Claude reads this before starting any task and refuses work outside the
current release's IN list (`v1: IN`).
Change it on purpose, through `/scope-check`, not mid-task. Log every change at the bottom.

Source tags: `[doc: <path>]` came from a design doc, `[code: <path>]` from the code, and
ASSUMPTION lines wait for the grill to confirm them.

Status: LOCKED v1 (2026-12-05)

## Problem (one sentence)
A Windows user who keeps private notes wants them one keystroke away and unreadable to anyone who
copies the disk, a backup or a synced folder, and today plain-text note apps leave those files in
the clear. [doc: README.md] "Threat model", confirmed P0.28. Today the user keeps these notes in Notepad++. [user: P0.14]

## Target user (v1)
Anyone on their own Windows 11 PC with Windows Hello set up, who keeps private notes in a plain-text
tool such as Notepad++ today and uses the keyboard more than the mouse. A PC without Hello is not
supported in v1, and the README says so. [user: P0.23]

## Core loop
1. Press Ctrl+Alt+N anywhere. Hushpad shows where it was left. [doc: README.md]
2. If locked, Windows Hello unlocks it. [doc: README.md]
3. Type in a note tab. Markdown renders as you type and saves 500 ms after typing stops. [doc: README.md] [code: src/window.rs SAVE_DELAY_MS]
4. Press Ctrl+Alt+N or Esc to hide it. [doc: README.md]
5. The lock timer, Ctrl+L, or Windows locking or sleeping locks it again. [doc: README.md]

## v1: IN
<!-- Each ID has a section of the same name in docs/PRD.md. Ticked means Built in docs/adopt/inventory.md. -->
- [x] F1: Global show/hide shortcut
- [ ] F2: Single instance (Built, unverified)
- [ ] F3: Tray icon and menu (Built, unverified)
- [ ] F4: Window placement and maximize (Partial)
- [ ] F5: Notes in tabs (Partial: library in Ctrl+W confirm, P0.46)
- [x] F6: Markdown that renders as you type
- [x] F7: Formatting shortcuts
- [x] F8: Editing rules for lists, tables and links
- [ ] F9: Find in this note (Built, unverified)
- [x] F10: Search every open note
- [ ] F11: Images (Partial: over-200 MB message, P4.4)
- [ ] F12: Encrypted vault and autosave (Partial: save-failure handling, P4.1)
- [ ] F13: First-run recovery key and Hello setup (Partial: stop screen without Hello, P9.7)
- [ ] F14: Windows Hello unlock (Built, unverified)
- [x] F15: Recovery key unlock
- [ ] F16: Locking (Partial: RichEdit residue, P0.10)
- [x] F17: Note passwords
- [ ] F18: Wrong-key backoff and erase (Partial)
- [ ] F19: Export (Partial: clean up after a failed export, P4.3)
- [ ] F20: Settings page (Partial: wrap switch, P9.6)
- [ ] F21: Hide from screen capture (Built, unverified)
- [ ] F22: Private clipboard (Built, unverified)
- [x] F23: Migration from Note Master
- [ ] F24: Installer and uninstaller (Partial: MinVersion, P0.13)
- [x] F25: Debug builds and test scripts
- [ ] F26: Crash log (Built, unverified)
- [ ] F27: Size and memory targets (Partial)
- [ ] F28: Drag tabs to reorder (Partial: keyboard move, P0.32)
- [ ] F29: Close (x) and new (+) buttons on the tab strip (Partial: library in close confirm, P0.46)
- [ ] F30: Click a task box to check it, Ctrl+click a link to open it (Built, unverified, kept P0.4)
- [ ] F31: Hushpad's own editor control in place of RichEdit (Missing, P0.12)
- [ ] F32: High contrast (Missing, P0.20)
- [ ] F33: Library: put notes away in named folders and reopen them (Missing, P0.34)

## v1: OUT (explicitly not building)
<!-- Each needs a reason. These come from the README's threat model. -->
- Defense against malware running as the same Windows account while Hushpad is unlocked, because nothing in the process can stop it. [doc: README.md]
- Hiding from capture tools with driver access or a phone camera, because `WDA_EXCLUDEFROMCAPTURE` doesn't reach them. [doc: README.md]
- Encrypted export, because export writes plain markdown on purpose and warns first. [doc: README.md]
- A webview or Electron shell, because the app is one native executable. [doc: README.md]
- Sync between PCs, because the Hello key belongs to one PC's TPM. [user: P0.28]

## LATER (parked for a later release)
<!-- /idea creates [LATER] tasks, or a line here before Backlog.md is set up. Promote into a release only after the current one ships. -->
- Screen reader support (UI Automation text patterns in the F31 editor). [user: P0.20]
- IME composition (IMM32 or TSF) in the F31 editor, for Chinese, Japanese and Korean input. v1 takes finished characters only. [user: P9.1]
- Import unsaved Notepad++ tabs from its backup folder into Hushpad. Suggested by Claude (P0.31), not pulled into v1.

## v1 is done when
v1 is a new tagged release. The 16 October installer in use today was a pre-release. [user: P0.5]
- [ ] Every check in `docs/manual-checks.md` has a dated pass in the results file: scripted checks on a debug build of the tagged commit, and the short Hello and sign-in list on the release build. [user: P0.5, P0.7]
- [ ] `cargo test` passes with a test for the recovery-key backoff and the erase-after-N path. [user: P0.5]
- [ ] The README's exe size and tray memory numbers are measured from the v1.0.0 release build. No budget applies. [user: P0.1, P0.29]
- [ ] `tools\build-installer.ps1` produces an installer from the tagged commit. [user: P0.5]
- [ ] The README and the release page say plainly that Hushpad has had no outside security review, and list the threat model's limits. [user: P0.19]
- [ ] `hushpad.exe` and the installer are signed (D-013), `signtool verify /pa` passes on both, and they are on a GitHub release for `v1.0.0` with private vulnerability reporting turned on. [user: P0.21, P0.22]
- [ ] Before the CVP review, a cleanup pass removes dead code, RichEdit leftovers and unused crate features, and simplifies what it can without changing behavior. A report in `docs/size-report.md` puts the baseline (release exe size, and release-build private memory in the tray and visible, measured before F31 work starts) beside the same numbers for the v1.0 candidate. There is no limit; the difference is reported. [user: P9.14]
- [ ] The CVP-account security review of the release candidate is in `docs/security/`, and every High or Critical finding is fixed or accepted in `docs/DECISIONS.md` (D-014). [user: P0.24, P0.25]

## Change log
- 2026-12-05: scaffolded by /adopt from README.md, docs/manual-checks.md and the code (complete mode, v1)
- 2026-12-05: locked for v1 by /scope-check after the /grill gaps, phase 9 and phase 4 passes (D-016)
