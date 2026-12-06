---
id: HP-83
title: >-
  SR-4 (Low): stop passing pointers in lParam of WM_SKIP_NOTICE and
  WM_EDITOR_DROP_FILES
status: To Do
assignee: []
created_date: '2026-12-06T19:28:59Z'
labels:
  - security
  - sr-low
milestone: m-0
dependencies: []
documentation:
  - docs/security/2026-12-06-v1.0.0-rc-review.md
priority: low
ordinal: 83000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The review (SR-4) posted WM_APP+14 with lParam 0x10 to the main window from another process and Hushpad exited with 0xC0000005. WM_SKIP_NOTICE calls Box::from_raw on lParam and WM_EDITOR_DROP_FILES reads it as a Vec of paths (src/window.rs:2113 and :2117). Any same-user process can find the window by its fixed class name and post either message.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Posting WM_APP+13 or WM_APP+14 with any lParam from another process does not crash Hushpad
- [ ] #2 Skip notices and dropped files still work as before, checked in the debug build
- [ ] #3 No window message handler in src/ treats lParam from a posted message as a Hushpad pointer
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
