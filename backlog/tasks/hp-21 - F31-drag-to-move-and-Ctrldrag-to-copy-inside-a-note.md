---
id: HP-21
title: 'F31: drag to move and Ctrl+drag to copy inside a note'
status: Done
assignee: []
created_date: '2026-12-06T05:26:09Z'
updated_date: '2026-12-06T13:15:14Z'
labels: []
milestone: m-0
dependencies:
  - HP-18
type: feature
ordinal: 21000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F31 (P9.4).

Files: new editor module.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given text is selected, when it is dragged, then it moves
- [x] #2 When it is dragged with Ctrl held, then it is copied
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance criteria all verified, not assumed
- [x] #2 Builds and runs without new warnings
- [x] #3 Tests added or updated for changed behavior
- [x] #4 No work outside the task's scope
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added Document::drag_press, drag_move and drag_drop in doc.rs, wired to WM_LBUTTONDOWN, WM_MOUSEMOVE and WM_LBUTTONUP in control.rs. D-306 records the choices. Test dragging_selected_text_moves_it_and_ctrl_drag_copies_it drives the window messages; cargo test passes 133, cargo build has no warnings.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Selected text moves when dragged and is copied with Ctrl held at release. Verified by a window-message test and a full cargo test run (133 passed). No drop marker or cursor change; that is left out of scope.
<!-- SECTION:FINAL_SUMMARY:END -->
