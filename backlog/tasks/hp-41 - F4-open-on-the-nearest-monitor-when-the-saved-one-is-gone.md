---
id: HP-41
title: 'F4: open on the nearest monitor when the saved one is gone'
status: In Progress
assignee: []
created_date: '2026-12-06T05:26:15Z'
updated_date: '2026-12-06T05:31:14Z'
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
- [ ] #1 Given the saved monitor is gone, when Hushpad opens, then it keeps the saved size and opens on the nearest monitor that still exists, moved and clamped to fit its work area
- [ ] #2 A unit test covers the clamp
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add a pure clamp_into(rect, work) that keeps the saved size, shrinks only if larger than the work area, and shifts it inside.
2. In restore, when the grip is on no monitor, take the nearest monitor to the saved rect, clamp to its work area, and carry on.
3. Unit tests for the clamp. cargo build and cargo test.
<!-- SECTION:PLAN:END -->
