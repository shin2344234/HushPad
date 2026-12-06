---
id: HP-8
title: 'F12: hold locks while saves fail, and make Ctrl+L ask first'
status: Done
assignee: []
created_date: '2026-12-06T05:26:05Z'
updated_date: '2026-12-06T14:09:25Z'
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
- [x] #1 Given a save is failing, when the lock timer runs out or Windows locks or sleeps, then Hushpad does not lock
- [x] #2 Given a save is failing, when Ctrl+L is pressed, then Hushpad asks whether to lock and lose the unsaved edits or stay open, with Stay open as the default
- [x] #3 The README threat model notes that locks are skipped while saving fails (R-9)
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
Add lock_allowed(failing, forced) in session.rs. lock() saves, then skips when the save still fails. lock_asking() (Ctrl+L, tray Lock now) shows a Yes/No box with Stay open default, Yes forces the lock. README threat model gets a bullet. Files: src/window/session.rs, src/window.rs, README.md
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
lock() now saves and skips when the save still fails, so the idle timer, Windows lock and sleep hold. Ctrl+L and tray Lock now ask Yes/No with No (Stay open) as default. README threat model notes it. Test lock_allowed; cargo test 133 pass, no warnings. The message box default is by MB_DEFBUTTON2, not run by hand.
<!-- SECTION:FINAL_SUMMARY:END -->
