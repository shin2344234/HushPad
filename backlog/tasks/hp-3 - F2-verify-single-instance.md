---
id: HP-3
title: 'F2: verify single instance'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:04Z'
labels: []
milestone: m-0
dependencies: []
type: task
ordinal: 3000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F2. Inventory: Built (unverified), nothing ran a second launch.

Files: src/main.rs. A failing check becomes a new fix task, not part of this one.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Given Hushpad is running, when it is launched again, then the running copy shows and no second process stays (run and recorded)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
