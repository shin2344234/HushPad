---
id: HP-95
title: Fix the checks.ps1 failures on 3bdaf51 before the v1.0.0 tag
status: To Do
assignee: []
created_date: '2026-12-06T22:11:34Z'
labels:
  - release
dependencies: []
priority: high
ordinal: 95000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The full tools/checks.ps1 run on 3bdaf51 (debug build, 6 December 2026 16:11, section in docs/check-results.md) had 16 FAILs; the run on 0bb72dc passed the same checks. capture.sample-off, capture.on and capture.off-again read the display affinity one step behind (0x11 at open, 0x0 after turning hiding on, 0x11 after turning it off), likely since HP-84 or HP-88. findpaint.* (changed share 0.00%) and panellook.*/panellookhc.* (saw 121212) look like screen grabs of a window still hidden from capture, so they may follow from the capture fault. recovery stopped with a script error because vault.json was gone after the wrong keys: the sample has no Hello, so D-031 (HP-80) erases after three wrong keys and the script still expects the old 1, 2, 4, 8 second waits. Decide per failure whether the app or the script is wrong; fix the app for real regressions.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 capture.* pass: the window's display affinity matches the setting at open, after turning hiding on and after turning it off
- [ ] #2 recovery check matches the no-Hello rule in D-031 and passes, or the app is fixed if it is wrong
- [ ] #3 findpaint.* and panellook.* and panellookhc.* pass
- [ ] #4 A full tools/checks.ps1 run on the fixed commit has no FAIL
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
