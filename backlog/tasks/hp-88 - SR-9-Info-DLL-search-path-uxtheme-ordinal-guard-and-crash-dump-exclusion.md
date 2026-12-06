---
id: HP-88
title: 'SR-9 (Info): DLL search path, uxtheme ordinal guard and crash dump exclusion'
status: Done
assignee: []
created_date: '2026-12-06T19:29:20Z'
updated_date: '2026-12-06T20:05:47Z'
labels:
  - security
  - sr-info
milestone: m-0
dependencies: []
documentation:
  - docs/security/2026-12-06-v1.0.0-rc-review.md
priority: low
ordinal: 88000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The review (SR-9 items 2, 3 and 5) listed hardening gaps. uxtheme.dll and windows.ui.dll load by bare name (src/window/library_panel.rs:235, src/hello.rs:136) and SetDefaultDllDirectories is never called. uxtheme ordinals 135 and 136 are called through transmute with no Windows build check (library_panel.rs:238 and :242, see D-029). Windows Error Reporting writes full dumps to %LOCALAPPDATA%\CrashDumps when a LocalDumps key is set, and they may hold note text.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Hushpad calls SetDefaultDllDirectories with LOAD_LIBRARY_SEARCH_SYSTEM32 at startup and the bare-name loads still work
- [x] #2 The uxtheme ordinal calls run only on Windows builds known to export SetPreferredAppMode and FlushMenuThemes at those ordinals
- [x] #3 Editor buffers are excluded from Windows Error Reporting dumps, or the README says crash dumps may hold note text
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
Files: src/main.rs, src/window/library_panel.rs, README.md. 1) SetDefaultDllDirectories(SYSTEM32) first in main. 2) Guard uxtheme ordinals 135/136 by build >= 18362 via RtlGetVersion, unit test. 3) README note: crash dumps may hold note text (control.rs is held by HP-83).
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
main calls SetDefaultDllDirectories(SYSTEM32) first; uxtheme ordinals 135/136 run only on build >= 18362 (RtlGetVersion, tests added); README says WER dumps may hold note text (D-401). Verified: cargo test 230 pass, release build no warnings, debug --sample launched with a window.
<!-- SECTION:FINAL_SUMMARY:END -->
