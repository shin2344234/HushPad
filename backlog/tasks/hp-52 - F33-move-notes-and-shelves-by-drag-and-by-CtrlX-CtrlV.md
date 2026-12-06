---
id: HP-52
title: 'F33: move notes and shelves by drag and by Ctrl+X, Ctrl+V'
status: Done
assignee: []
created_date: '2026-12-06T05:26:18Z'
updated_date: '2026-12-06T16:57:49Z'
labels: []
milestone: m-0
dependencies:
  - HP-51
type: feature
ordinal: 52000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F33.

Files: new library panel module, src/vault.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given a note or shelf, when it is dragged onto another shelf, or cut with Ctrl+X and pasted there with Ctrl+V, then it moves there
- [x] #2 When that shelf holds the same name, then Hushpad asks to rename
- [x] #3 A shelf cannot be moved into itself or one of its own shelves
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
Rows in the library panel move by drag onto a shelf, or Ctrl+X then Ctrl+V. A name the shelf already holds asks to rename (Yes moves it as 'Name (2)' and opens the name for typing). A shelf cannot go into itself or one of its shelves. Added Vault::move_library_note and move_shelf (one index write each, rolled back on failure), D-026, test library_items_move_and_shelves_refuse_loops, and tools/checks.ps1 -Only move (9 PASS, real mouse drags and keys). cargo test 207 pass, no warnings; manage, library, panel, open checks still pass.
<!-- SECTION:FINAL_SUMMARY:END -->
