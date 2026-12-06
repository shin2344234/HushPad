---
id: HP-51
title: 'F33: rename, delete and new shelf in the panel'
status: Done
assignee: []
created_date: '2026-12-06T05:26:18Z'
updated_date: '2026-12-06T16:42:40Z'
labels: []
milestone: m-0
dependencies:
  - HP-49
type: feature
ordinal: 51000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F33.

Files: new library panel module, src/vault.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given an item is selected, when F2, Del or Ctrl+Shift+N is pressed, or the same command is chosen from the right-click menu, then it is renamed, deleted, or gets a new shelf inside it
- [x] #2 Deleting a note asks to confirm; deleting a shelf that holds anything asks with a count and Yes deletes all of it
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
Panel rename, delete and new shelf. F2, Del and Ctrl+Shift+N, and the right-click menu, rename in place, delete with a confirm (a count for a shelf that holds anything) and add a shelf. Vault gained rename_shelf, rename_library_note, delete_library_note, delete_shelf, shelf_counts, each one index write that rolls back on failure. Verified: cargo test 206 pass (new library_items_rename_and_delete), checks.ps1 -Only manage 15 PASS, library/close/panel/open still 22 PASS, no build warnings. D-025.
<!-- SECTION:FINAL_SUMMARY:END -->
