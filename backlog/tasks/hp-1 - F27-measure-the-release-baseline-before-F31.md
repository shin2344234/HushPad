---
id: HP-1
title: 'F27: measure the release baseline before F31'
status: Done
assignee: []
created_date: '2026-12-06T05:26:04Z'
updated_date: '2026-12-06T05:34:33Z'
labels: []
milestone: m-0
dependencies: []
type: task
ordinal: 1000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F27, SCOPE "v1 is done when" (P9.14). Measure before any F31 code lands, so the cleanup pass can compare.

Files: Cargo.toml (read only), docs/size-report.md (new).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 docs/size-report.md records the size in bytes of target/release/hushpad.exe from cargo build --release, with the date and commit
- [x] #2 It records the release build's private memory with Hushpad in the tray and with it visible, with the date, commit and how it was measured
- [x] #3 No application code changes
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
Partial. Release build of 4ce0c96 is 964,096 bytes (cargo build --release, 2026-12-05). Memory not measured: Seth's installed Hushpad (pid 53388, C:\Users\seth\AppData\Local\Programs\Hushpad) is running, and the single-instance mutex stops a second release copy from starting. Needs that copy exited from its tray icon, then rerun HP-1. docs/size-report.md not written yet.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Wrote docs/size-report.md: release exe 964,096 bytes, private memory 2.5 MiB visible and in the tray, measured at 4ce0c96 on a scratch vault (first-run screen, never unlocked). No application code changed.
<!-- SECTION:FINAL_SUMMARY:END -->
