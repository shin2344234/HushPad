---
id: HP-4
title: 'F3: verify tray icon and menu'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:04Z'
labels: []
milestone: m-0
dependencies: []
type: task
ordinal: 4000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F3. Inventory: Built (unverified).

Files: src/tray.rs, src/window.rs (WM_TRAY). A failing check becomes a new fix task.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Given Hushpad is running, when the tray icon is left-clicked, then Hushpad shows or hides as it does with the shortcut (run and recorded)
- [ ] #2 Given Hushpad is running, when the tray icon is right-clicked, then a menu opens with the lock timer, Lock now, Settings and Exit (run and recorded)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
