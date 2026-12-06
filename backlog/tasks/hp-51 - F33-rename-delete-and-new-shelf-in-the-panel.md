---
id: HP-51
title: 'F33: rename, delete and new shelf in the panel'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:18Z'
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
- [ ] #1 Given an item is selected, when F2, Del or Ctrl+Shift+N is pressed, or the same command is chosen from the right-click menu, then it is renamed, deleted, or gets a new shelf inside it
- [ ] #2 Deleting a note asks to confirm; deleting a shelf that holds anything asks with a count and Yes deletes all of it
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
