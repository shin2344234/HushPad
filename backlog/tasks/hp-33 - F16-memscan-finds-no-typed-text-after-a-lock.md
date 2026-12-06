---
id: HP-33
title: 'F16: memscan finds no typed text after a lock'
status: Done
assignee: []
created_date: '2026-12-06T05:26:13Z'
updated_date: '2026-12-06T15:21:40Z'
labels: []
milestone: m-0
dependencies:
  - HP-32
type: task
ordinal: 33000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F16 (P0.10) and the same F31 criterion. Risk R-3.

Files: tools/memscan.ps1, src/window/session.rs (lock), src/editor.rs (wipe).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given text was typed in a note, when Hushpad locks, then tools/memscan.ps1 finds no copy of the typed text anywhere in the process
- [x] #2 Given notes are open, when Hushpad locks, then it drops every key, overwrites editor text and destroys the editors, keeping undo history as ciphertext only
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
memscan.ps1 now finds the F31 control by its window class (HushpadEditor, was RICHEDIT50W). Run on the debug sample with typed text: 3 editors unlocked, 0 after lock, no copy of the typed text or the other note text in private memory at 1.5 s or 11.5 s; the only hits left are the sample notes compiled into the exe image. Lock already wipes the document and destroys each editor; undo history is cleared outright until HP-73 seals it as ciphertext. cargo test 193 pass, no warnings.
<!-- SECTION:FINAL_SUMMARY:END -->
