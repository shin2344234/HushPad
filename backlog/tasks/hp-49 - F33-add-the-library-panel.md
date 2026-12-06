---
id: HP-49
title: 'F33: add the library panel'
status: Done
assignee: []
created_date: '2026-12-06T05:26:17Z'
updated_date: '2026-12-06T16:28:39Z'
labels: []
milestone: m-0
dependencies:
  - HP-46
type: feature
ordinal: 49000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F33.

Files: src/window.rs, src/tabs.rs (button placement), new library panel module.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given Hushpad is unlocked, when the open-book button just left of the settings gear is clicked or Ctrl+O is pressed, then the library panel opens or closes
- [x] #2 The panel shows on the right side of the window with the shelf tree and its notes, each note by name only
- [x] #3 When the pointer rests on a note, then a tooltip shows the date it was put away
- [x] #4 Given the library is empty, when the panel opens, then it says a note can be put here from its tab's right-click menu
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance criteria all verified, not assumed
- [x] #2 Builds and runs without new warnings
- [x] #3 Tests added or updated for changed behavior
- [x] #4 No work outside the task's scope
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add src/window/library_panel.rs: a SysTreeView32 docked on the right (shelves and notes by name, TVS_INFOTIP tooltip with the put-away date, empty message painted in the main window).
2. tabs.rs: open-book button left of the gear. window.rs: Ctrl+O toggle, layout narrows the editor, WM_NOTIFY for tooltips.
3. tools/checks.ps1 -Only panel.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Files: src/window.rs, src/tabs.rs, src/window/library_panel.rs, tools/checks.ps1
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added the library panel: a right-docked tree view (src/window/library_panel.rs) opened by the open-book button left of the gear or Ctrl+O, shelves and notes by name, a put-away date tooltip, and a message for an empty library. Verified live with tools/checks.ps1 -Only panel (8 PASS); library and close checks still pass; 205 tests pass.
<!-- SECTION:FINAL_SUMMARY:END -->
