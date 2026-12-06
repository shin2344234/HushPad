---
id: HP-22
title: 'F31: drag between tabs and take drops from other apps'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:09Z'
labels: []
milestone: m-0
dependencies:
  - HP-21
type: feature
ordinal: 22000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F31 drag scope (P9.5).

Files: new editor module, src/window.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Given Hushpad text is dragged, when it is dropped on another Hushpad tab, then it lands there
- [ ] #2 When Hushpad text is dropped on another app, then nothing happens
- [ ] #3 Given text is dragged in from another app, when it is dropped, then it is inserted at the drop point
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
