---
id: HP-34
title: 'F31: rerun the F6 to F11, F22 and F30 criteria on the new control'
status: Done
assignee: []
created_date: '2026-12-06T05:26:13Z'
updated_date: '2026-12-06T15:36:17Z'
labels: []
milestone: m-0
dependencies:
  - HP-32
type: task
ordinal: 34000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F31 (P0.12). A failing criterion becomes a fix task.

Files: tests and checks only.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every criterion of F6 to F11, F22 and F30 is run on the new control and its result recorded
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
Reran F6 to F11, F22, F30 on the F31 control: 193 tests pass, live debug sample driven by keys and screenshots, checks.ps1 clipboard and capture pass. Results in docs/f31-rerun.md. Fails became tasks: HP-75 (find and search-all selection not repainted), HP-70 (image file drop, already open), HP-77 and HP-76 ([LATER]). Ctrl+Shift+X passes by test only; this PC swallows the chord.
<!-- SECTION:NOTES:END -->
