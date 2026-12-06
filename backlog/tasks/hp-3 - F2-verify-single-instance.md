---
id: HP-3
title: 'F2: verify single instance'
status: Done
assignee: []
created_date: '2026-12-06T05:26:04Z'
updated_date: '2026-12-06T05:36:21Z'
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
- [x] #1 Given Hushpad is running, when it is launched again, then the running copy shows and no second process stays (run and recorded)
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
1. cargo build (debug, separate mutex Local\Hushpad.Debug.SingleInstance and class Hushpad.Debug).
2. Launch hushpad --sample, wait for window, launch a second copy.
3. Check the second process exits and exactly one process remains, window visible/foregrounded.
4. Stop only the PIDs started.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Ran target\debug\hushpad.exe --sample, then a second copy. Second exited code 0, one process left, main window visible and foreground. No code changed, so no test added.
<!-- SECTION:NOTES:END -->
