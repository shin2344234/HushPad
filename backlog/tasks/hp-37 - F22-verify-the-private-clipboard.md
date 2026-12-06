---
id: HP-37
title: 'F22: verify the private clipboard'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:14Z'
labels: []
milestone: m-0
dependencies:
  - HP-32
type: task
ordinal: 37000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F22. Inventory: Built (unverified). Manual check "Clipboard". A failing check becomes a fix task.

Files: src/clipboard.rs, src/window.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Given text is copied from Hushpad, then it pastes normally and stays out of Win+V history (run and recorded)
- [ ] #2 When 30 s pass and no other app has replaced it, then it is cleared (run and recorded)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
