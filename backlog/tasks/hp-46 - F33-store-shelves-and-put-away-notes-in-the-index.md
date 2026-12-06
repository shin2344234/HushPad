---
id: HP-46
title: 'F33: store shelves and put-away notes in the index'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:17Z'
labels: []
milestone: m-0
dependencies:
  - HP-32
type: feature
ordinal: 46000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F33, ARCHITECTURE Index > Library (P9.11). Built on the new editor (R-8).

Files: src/vault.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The index holds the shelf tree (id, name, parent), each put-away note's name, shelf and put-away date, and the last-used shelf, encrypted like note text
- [ ] #2 A note is in the tab order or the library, never both, and moving it between them is one atomic index write
- [ ] #3 Shelves nest to any depth
- [ ] #4 Unit tests cover a move in, a move out and a reload
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
