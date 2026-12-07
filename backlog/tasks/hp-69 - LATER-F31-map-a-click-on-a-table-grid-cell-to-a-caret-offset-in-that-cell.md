---
id: HP-69
title: '[LATER] F31: map a click on a table grid cell to a caret offset in that cell'
status: Done
assignee: []
created_date: '2026-12-06T14:29:56Z'
updated_date: '2026-12-07T00:04:35Z'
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
- [x] #1 A click on a drawn table cell puts the caret in that cell's source text, at the character nearest the click.
- [x] #2 A click right of a cell's text, or in its padding or empty space, puts the caret at the end of that cell's text.
- [x] #3 Cell alignment (left, center, right) is honored, and escaped pipes and hidden emphasis marks map to the right source offset.
- [x] #4 A click in the delimiter seam goes to a neighbouring row, never outside the table.
- [x] #5 Unit tests cover the map; cargo test passes with no new warnings.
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
1. Row keeps each cell's source range. 2. table::hit maps a point to a source offset using the cell's shaped glyphs and alignment. 3. Doc::hit uses it when the point is over a drawn grid. 4. Tests.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Files: src/editor/table.rs, src/editor/doc.rs. Checked by unit tests in table.rs (cell source ranges, click in cell, padding and past-text, right alignment, hidden marks and escaped pipe, short row, seam and outside) and doc.rs (mouse_down on a drawn cell). cargo test: 251 pass; release build has no warnings. Not run in the live app (lane rule).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Row now keeps each cell's source range. table::hit maps a point on a drawn grid to a byte offset in that cell's source: nearest glyph edge, honoring alignment, hidden emphasis marks and escaped pipes; padding and past-text go to the cell end. Document::hit uses it over a drawn grid, so mouse_down puts the caret in the cell.
<!-- SECTION:FINAL_SUMMARY:END -->
