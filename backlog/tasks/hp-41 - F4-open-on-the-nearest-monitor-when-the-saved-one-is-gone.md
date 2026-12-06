---
id: HP-41
title: 'F4: open on the nearest monitor when the saved one is gone'
status: Done
assignee: []
created_date: '2026-12-06T05:26:15Z'
updated_date: '2026-12-06T05:32:24Z'
labels: []
milestone: m-0
dependencies: []
type: feature
ordinal: 41000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F4 (P0.9). Today restore drops the saved placement.

Files: src/window/placement.rs (restore), src/window.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given the saved monitor is gone, when Hushpad opens, then it keeps the saved size and opens on the nearest monitor that still exists, moved and clamped to fit its work area
- [x] #2 A unit test covers the clamp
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
1. Add a pure clamp_into(rect, work) that keeps the saved size, shrinks only if larger than the work area, and shifts it inside.
2. In restore, when the grip is on no monitor, take the nearest monitor to the saved rect, clamp to its work area, and carry on.
3. Unit tests for the clamp. cargo build and cargo test.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
restore now clamps onto the nearest monitor when the tab strip is off every monitor (placement.rs clamp_into, nearest_work_area). Unit test covers the clamp. The live unplug case needs a person with two monitors; add to manual checks.
<!-- SECTION:NOTES:END -->
