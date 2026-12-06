---
id: HP-40
title: 'F26: verify the crash log'
status: Done
assignee: []
created_date: '2026-12-06T05:26:15Z'
updated_date: '2026-12-06T05:44:46Z'
labels: []
milestone: m-0
dependencies: []
type: task
ordinal: 40000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F26. Inventory: Built (unverified), no run. A failing check becomes a fix task.

Files: src/main.rs (log_panics).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given Hushpad is running, when it panics, then the panic's message and location, never note text, are written to hushpad-crash.txt in the temp folder (run and recorded)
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
Ran a debug build with a temporary panic trigger (scratch copy, repo unchanged) on the sample vault. It exited 101 and wrote the message plus src\main.rs:162:84 to %TEMP%\hushpad-crash.txt. Source panic messages are fixed strings, no note text. No code changed, so no new test (DoD 3 n/a).
<!-- SECTION:NOTES:END -->
