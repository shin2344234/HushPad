---
id: HP-93
title: >-
  SR-13 (Info): show a message when another process holds the single-instance
  mutex
status: Done
assignee: []
created_date: '2026-12-06T19:49:14Z'
updated_date: '2026-12-06T19:58:29Z'
labels:
  - security
  - sr-info
milestone: m-0
dependencies: []
documentation:
  - docs/security/2026-12-06-v1.0.0-rc-review-addendum.md
priority: low
ordinal: 93000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The second review pass (SR-13) found that when the instance mutex already exists, Hushpad posts WM_SHOW_REQUEST to any window of class "Hushpad" and exits quietly (src/main.rs:107 to 117). Any same-user process can create the mutex first, so Hushpad never starts and shows nothing, or register a fake window of that class. The reviewer created "Local\Hushpad.Debug.SingleInstance" from PowerShell and the debug build exited with code 0 within four seconds.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 When the mutex exists but no Hushpad window answers, or the window belongs to a process whose image path is not Hushpad, a second start shows a message instead of exiting silently
- [x] #2 A normal second start still brings the running Hushpad window forward, checked in the debug build
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance criteria all verified, not assumed
- [x] #2 Builds and runs without new warnings
- [x] #3 Tests added or updated for changed behavior
- [x] #4 No work outside the task's scope
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
main.rs now posts the show request only when the window found by class belongs to a process running this exe (OpenProcess + QueryFullProcessImageNameW, same features already enabled). Otherwise a message box says another program holds the lock. Verified in the debug build: a PowerShell-held mutex gave the message box (no exit 0); a normal second start exited at once with the first still running and no dialog. Unit test for the path compare added (222 pass).
<!-- SECTION:NOTES:END -->
