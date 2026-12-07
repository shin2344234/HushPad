---
id: HP-69
title: '[LATER] F31: map a click on a table grid cell to a caret offset in that cell'
status: In Progress
assignee: []
created_date: '2026-12-06T14:29:56Z'
updated_date: '2026-12-07T00:01:01Z'
labels: []
dependencies: []
ordinal: 69000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From HP-27. Hidden table source text does not sit under the grid columns, so a click on a drawn cell needs its own map to a caret offset in that cell.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A click on a drawn table cell puts the caret in that cell's source text, at the character nearest the click.
- [ ] #2 A click right of a cell's text, or in its padding or empty space, puts the caret at the end of that cell's text.
- [ ] #3 Cell alignment (left, center, right) is honored, and escaped pipes and hidden emphasis marks map to the right source offset.
- [ ] #4 A click in the delimiter seam goes to a neighbouring row, never outside the table.
- [ ] #5 Unit tests cover the map; cargo test passes with no new warnings.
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
1. Row keeps each cell's source range. 2. table::hit maps a point to a source offset using the cell's shaped glyphs and alignment. 3. Doc::hit uses it when the point is over a drawn grid. 4. Tests.
<!-- SECTION:PLAN:END -->
