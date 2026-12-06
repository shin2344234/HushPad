---
id: HP-77
title: '[LATER] F31: table grid leaves a blank row where the hidden delimiter row was'
status: In Progress
assignee: []
created_date: '2026-12-06T15:35:41Z'
updated_date: '2026-12-06T23:55:50Z'
labels: []
dependencies: []
ordinal: 77000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by HP-34 (F6). In the debug sample the grid shows an empty row between the header row and the first body row. The |---| line is hidden but keeps its row height. Check against the old grid, which had no gap.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Layout gives the hidden delimiter row zero height: its top equals its bottom
- [ ] #2 The header row and the first body row touch, with no gap between them
- [ ] #3 The delimiter rule is still drawn on the seam between the header and the first body row
- [ ] #4 Source rows of the table below the grid keep their positions, so caret movement through the hidden line is unchanged
- [ ] #5 A unit test covers the layout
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
Add table::layout, which splits the delimiter row's height between its neighbours at its midpoint, and use it in table::draw. Document row geometry stays uniform, so the caret and scrolling are untouched.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Files: src/editor/table.rs
<!-- SECTION:NOTES:END -->
