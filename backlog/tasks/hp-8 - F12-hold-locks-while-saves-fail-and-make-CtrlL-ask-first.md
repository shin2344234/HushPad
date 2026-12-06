---
id: HP-8
title: 'F12: hold locks while saves fail, and make Ctrl+L ask first'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:05Z'
labels: []
milestone: m-0
dependencies:
  - HP-7
type: feature
ordinal: 8000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F12 edge cases (P4.1), risk R-9. Today lock() ignores a failed save_all and wipes the tabs.

Files: src/window/session.rs (lock, save_all), src/window.rs (WM_WTSSESSION_CHANGE, WM_POWERBROADCAST), README.md (threat model).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Given a save is failing, when the lock timer runs out or Windows locks or sleeps, then Hushpad does not lock
- [ ] #2 Given a save is failing, when Ctrl+L is pressed, then Hushpad asks whether to lock and lose the unsaved edits or stay open, with Stay open as the default
- [ ] #3 The README threat model notes that locks are skipped while saving fails (R-9)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
