---
id: HP-39
title: 'F21: verify hiding from screen capture'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:14Z'
labels: []
milestone: m-0
dependencies: []
type: task
ordinal: 39000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F21. Inventory: Built (unverified). Manual check "Screen capture". A failing check becomes a fix task.

Files: src/window.rs (apply_capture, apply_window_settings).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Given hiding is on, when Teams or Discord shares the screen or Win+Shift+S captures it, then note text never shows (run and recorded)
- [ ] #2 Given hiding is off, then Hushpad appears (run and recorded)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
