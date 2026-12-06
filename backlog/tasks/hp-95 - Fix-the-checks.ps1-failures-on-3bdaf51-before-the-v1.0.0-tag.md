---
id: HP-95
title: Fix the checks.ps1 failures on 3bdaf51 before the v1.0.0 tag
status: Done
assignee: []
created_date: '2026-12-06T22:11:34Z'
updated_date: '2026-12-06T22:30:03Z'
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
- [x] #1 capture.* pass: the window's display affinity matches the setting at open, after turning hiding on and after turning it off
- [x] #2 recovery check matches the no-Hello rule in D-031 and passes, or the app is fixed if it is wrong
- [x] #3 findpaint.* and panellook.* and panellookhc.* pass
- [x] #4 A full tools/checks.ps1 run on the fixed commit has no FAIL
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
1. capture: app bug from HP-80. unlock() writes app.settings over the header when they differ, and start_sample never seeds app.settings, so the sample's hide_from_capture=false became the default true. Seed app.settings from the sample header before unlock, add a unit test.
2. findpaint/panellook: expected to follow from 1 (grabs of a window excluded from capture show 121212). Rerun after the fix.
3. recovery: script out of date. The sample has no Hello, so D-031 applies: no waits, count on disk, erase at the third wrong key. Rewrite the check: two wrong keys count 1 and 2 with no wait, restart keeps 2, the third erases. Drop the right-key step, because it re-enrolls Hello and raises a real prompt; right_recovery_key_opens_without_hello covers the reset.
4. -Only runs of capture, recovery, findpaint, panellook, panellookhc, then one full run.

Files: src/window/session.rs, tools/checks.ps1, docs/check-results.md
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
capture.* was an app bug from HP-80: unlock() writes the in-memory settings over the header when they differ, and start_sample never seeded them, so the debug sample's hide_from_capture=false was replaced by the default true. Release builds were not affected, since read_header and setup both seed the in-memory settings. findpaint.* and panellook.* failed only because the window was hidden from capture and pass with the fix. recovery was the script: the sample has no Hello, so D-031 applies. The check now expects counts 1 and 2 with no wait, the count kept across a restart, and an erase at the third key. It no longer tries the right key, because on a vault without Hello that re-enrolls Hello and raises a real prompt; the unit test right_recovery_key_opens_without_hello covers the reset. Tests: the capture and recovery checks in tools/checks.ps1 are the tests for this change, since start_sample needs a live window. -Only run of the five checks passed (16:16), full run on 357b988 passed 140 with 0 FAIL and 1 SKIP (locktimer.5min needs -Long). cargo build has no warnings, cargo test 239 passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The debug sample now seeds its in-memory settings from its header, so unlock keeps capture hiding off. The recovery check follows D-031 without raising a Hello prompt. The full checks.ps1 run on 357b988 has no FAIL.
<!-- SECTION:FINAL_SUMMARY:END -->
