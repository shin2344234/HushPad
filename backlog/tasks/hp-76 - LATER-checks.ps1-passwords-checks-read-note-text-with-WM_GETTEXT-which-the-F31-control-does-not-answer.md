---
id: HP-76
title: >-
  [LATER] checks.ps1: passwords checks read note text with WM_GETTEXT, which the
  F31 control does not answer
status: Done
assignee: []
created_date: '2026-12-06T15:35:39Z'
updated_date: '2026-12-07T00:37:23Z'
labels: []
dependencies: []
ordinal: 76000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by HP-34. tools/checks.ps1 Note-Text (used by passwords.opens, passwords.recovery-key, passwords.set-opens) sends WM_GETTEXT to the editor. The F31 control has no WM_GETTEXT, so those checks cannot read the note. Give the control a WM_GETTEXT answer for the debug build, or read the text another way.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 tools/checks.ps1 Note-Text reads the note without WM_GETTEXT
- [x] #2 powershell tools/checks.ps1 -Only passwords prints PASS for passwords.opens, passwords.recovery-key and passwords.set-opens with no FAIL
- [x] #3 src has no new WM_GETTEXT handler (no extra code in the editor control)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance criteria all verified, not assumed
- [x] #2 Builds and runs without new warnings
- [x] #3 Tests added or updated for changed behavior
- [x] #4 No work outside the task's scope
<!-- DOD:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Note-Text already read the note through Copy-Note (Ctrl+A, Ctrl+C), so no WM_GETTEXT answer was added to the control. Passwords checks now pass 4 runs in a row after lengthening two waits: passwords.opens 3 to 6 s and passwords.set-opens 4 to 8 s (key derivation was racing the read).
<!-- SECTION:FINAL_SUMMARY:END -->
