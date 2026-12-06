---
id: HP-34
title: 'F31: rerun the F6 to F11, F22 and F30 criteria on the new control'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:13Z'
updated_date: '2026-12-06T15:05:50Z'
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
- [ ] #1 Every criterion of F6 to F11, F22 and F30 is run on the new control and its result recorded
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
HP-22: once the control is on, also run the F31 drag checks live: drag selected text onto another tab (it lands at that tab's caret and the tab becomes current), let go over another program (nothing happens), and drag text in from another program such as Notepad (it lands at the drop point). Tests cover these through a stubbed pointer lookup and a fake data object only.
<!-- SECTION:NOTES:END -->
