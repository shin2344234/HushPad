---
id: HP-93
title: >-
  SR-13 (Info): show a message when another process holds the single-instance
  mutex
status: To Do
assignee: []
created_date: '2026-12-06T19:49:14Z'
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
- [ ] #1 When the mutex exists but no Hushpad window answers, or the window belongs to a process whose image path is not Hushpad, a second start shows a message instead of exiting silently
- [ ] #2 A normal second start still brings the running Hushpad window forward, checked in the debug build
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
