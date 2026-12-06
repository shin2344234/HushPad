---
id: HP-27
title: 'F31: draw tables as grids'
status: Done
assignee: []
created_date: '2026-12-06T05:26:11Z'
updated_date: '2026-12-06T14:28:31Z'
labels: []
milestone: m-0
dependencies:
  - HP-26
type: feature
ordinal: 27000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F6 through F31.

Files: src/grid.rs, new editor module.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given a note holds a table, then the table draws as a grid over its source text in the new control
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
Files: src/editor/render.rs, src/editor/inline.rs, src/editor/doc.rs, src/editor/table.rs (new), src/editor.rs
1. HIDE look flag: the renderer keeps a hidden glyph run in place but skips drawing it.
2. table.rs builds each table from the parse as cell ShapedLines (glyph data only) with column widths and byte ranges, and draws the grid with Direct2D.
3. Document marks table bytes HIDE unless the caret is in the table (then raw source shows), and exposes grid layout in text pixels.
4. Tests: WIC ink test of grid vs raw, layout and caret toggle.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Tables draw as a grid over their hidden source in the new control. Verified by cargo test: Document test a_table_draws_as_a_grid_until_the_caret_enters_it (hidden source, row bounds, raw while the caret is inside, grid again after), table tests (cells, widths, byte ranges, WIC ink of borders, rules and text) and render test hidden_text_keeps_its_glyphs_but_draws_nothing. 156 tests pass, no build warnings in debug or release.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added src/editor/table.rs (cell shaping, grid layout and Direct2D drawing), a HIDE look flag in render.rs, byte_map in inline.rs, and table state in Document (tables, table_rows, caret toggle). D-310. Not switched on until HP-32. Click on a grid cell is not mapped yet.
<!-- SECTION:FINAL_SUMMARY:END -->
