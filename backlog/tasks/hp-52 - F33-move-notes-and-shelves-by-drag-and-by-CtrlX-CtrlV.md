---
id: HP-52
title: 'F33: move notes and shelves by drag and by Ctrl+X, Ctrl+V'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:18Z'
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
- [ ] #1 Given a note or shelf, when it is dragged onto another shelf, or cut with Ctrl+X and pasted there with Ctrl+V, then it moves there
- [ ] #2 When that shelf holds the same name, then Hushpad asks to rename
- [ ] #3 A shelf cannot be moved into itself or one of its own shelves
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
