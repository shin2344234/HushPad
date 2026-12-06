---
id: HP-36
title: 'F9: verify find in this note'
status: Done
assignee: []
created_date: '2026-12-06T05:26:14Z'
updated_date: '2026-12-06T15:37:24Z'
labels: []
milestone: m-0
dependencies:
  - HP-32
type: task
ordinal: 36000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F9. Inventory: Built (unverified). Verify on the new control. A failing check becomes a fix task.

Files: src/window.rs, src/editor.rs (find).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each F9 criterion and edge case has a test or a recorded run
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
Each F9 criterion maps to the HP-34 live run or a unit test. Added test find_with_no_match_leaves_the_selection_alone and a coverage list in docs/f31-rerun.md. HP-75 (repaint) stays open.
<!-- SECTION:FINAL_SUMMARY:END -->
