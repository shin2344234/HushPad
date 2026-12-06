---
id: HP-50
title: 'F33: open a note from the library'
status: Done
assignee: []
created_date: '2026-12-06T05:26:18Z'
updated_date: '2026-12-06T16:35:19Z'
labels: []
milestone: m-0
dependencies:
  - HP-49
type: feature
ordinal: 50000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F33.

Files: new library panel module, src/window.rs, src/window/note_lock.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given the panel is open, when a note is double-clicked or Enter is pressed on the selected one, then the note moves out into a tab, so only one copy exists
- [x] #2 When the arrow keys are pressed, then the selection moves through the tree
- [x] #3 When an opened note is moved back, then its old shelf and name are offered
- [x] #4 Given a note has its own password, when it is opened from the library, then it asks for that password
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
Double-click and Enter on a library note open it into the tab after the active one, in one index write, so only one copy exists. A password note opens locked and asks its own password. The Move to library dialog offers the old name and shelf. Verified live with tools/checks.ps1 -Only open (7 PASS), library, close and panel still pass, cargo test 205 pass.
<!-- SECTION:FINAL_SUMMARY:END -->
