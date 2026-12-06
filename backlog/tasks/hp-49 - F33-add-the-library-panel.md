---
id: HP-49
title: 'F33: add the library panel'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:17Z'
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
- [ ] #1 Given Hushpad is unlocked, when the open-book button just left of the settings gear is clicked or Ctrl+O is pressed, then the library panel opens or closes
- [ ] #2 The panel shows on the right side of the window with the shelf tree and its notes, each note by name only
- [ ] #3 When the pointer rests on a note, then a tooltip shows the date it was put away
- [ ] #4 Given the library is empty, when the panel opens, then it says a note can be put here from its tab's right-click menu
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
