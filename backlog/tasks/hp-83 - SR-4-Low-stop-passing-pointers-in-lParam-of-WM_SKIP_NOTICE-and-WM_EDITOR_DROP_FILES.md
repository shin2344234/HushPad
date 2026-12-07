---
id: HP-83
title: >-
  SR-4 (Low): stop passing pointers in lParam of WM_SKIP_NOTICE and
  WM_EDITOR_DROP_FILES
status: Done
assignee: []
created_date: '2026-12-06T19:28:59Z'
updated_date: '2026-12-07T00:26:18Z'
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
- [x] #1 Posting WM_APP+13 or WM_APP+14 with any lParam from another process does not crash Hushpad
- [x] #2 Skip notices and dropped files still work as before, checked in the debug build
- [x] #3 No window message handler in src/ treats lParam from a posted message as a Hushpad pointer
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
Posted WM_APP+13 and WM_APP+14 with lParam 0x10, 0x7fff0000 and 1 to the running debug build (--sample): still alive after 2 s. Messages now carry no data; notices and dropped files wait in thread-local queues. New unit test covers the drop queue; 235 tests pass, release build has no warnings. AC#2 (real drag and skip notice in the app) was not driven live here; it is covered by the existing File drop manual checks 1 to 3 in docs/manual-checks.md and needs Seth.

AC#2 verified by Seth on 7 December 2026: file drop manual checks 1 to 3 passed in the debug build (one PNG, PNG plus text file with skip warning and no Explorer freeze, two PNGs).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
WM_SKIP_NOTICE and WM_EDITOR_DROP_FILES now carry no data in lParam. Skip notices and dropped files wait in thread-local queues, so a forged post no longer reaches a pointer. Forged posts left the debug build running, 235 tests pass, and Seth confirmed real drops and skip notices by hand.
<!-- SECTION:FINAL_SUMMARY:END -->
