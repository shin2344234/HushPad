---
id: HP-4
title: 'F3: verify tray icon and menu'
status: Done
assignee: []
created_date: '2026-12-06T05:26:04Z'
updated_date: '2026-12-06T05:39:05Z'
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
- [x] #1 Given Hushpad is running, when the tray icon is left-clicked, then Hushpad shows or hides as it does with the shortcut (run and recorded)
- [x] #2 Given Hushpad is running, when the tray icon is right-clicked, then a menu opens with the lock timer, Lock now, Settings and Exit (run and recorded)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance criteria all verified, not assumed
- [x] #2 Builds and runs without new warnings
- [x] #3 Tests added or updated for changed behavior
- [x] #4 No work outside the task's scope
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Run debug sample build, find the tray icon, left click toggles, right click shows menu. Record result.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Ran target\debug\hushpad.exe --sample. The icon sits in the hidden-icons flyout. Real mouse clicks on it (SetCursorPos and mouse_event): left click hid the visible window, the next showed it and made it foreground, the next hid it again. Right click opened a popup menu (read through UI Automation): Show or hide, Lock now, Settings, Lock after: 5 minutes (submenu holds the lock timer), Exit. Did not click Exit or Settings. No code changed, so no test added; cargo build had no warnings.
<!-- SECTION:NOTES:END -->
