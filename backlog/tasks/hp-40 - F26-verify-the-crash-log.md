---
id: HP-40
title: 'F26: verify the crash log'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:15Z'
labels: []
milestone: m-0
dependencies: []
type: task
ordinal: 40000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F26. Inventory: Built (unverified), no run. A failing check becomes a fix task.

Files: src/main.rs (log_panics).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Given Hushpad is running, when it panics, then the panic's message and location, never note text, are written to hushpad-crash.txt in the temp folder (run and recorded)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
