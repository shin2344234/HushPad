---
id: HP-98
title: 'F31: variable row heights in the editor'
status: Done
assignee: []
created_date: '2026-12-07T00:05:19Z'
updated_date: '2026-12-07T00:09:57Z'
labels: []
milestone: m-0
dependencies: []
priority: low
ordinal: 98000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From HP-68 (Seth approved [LATER] work on 6 December 2026). Row tops are rows*Renderer::line_height() today, so a heading row cannot be taller than a body row. Replace that with a per-row top table and use it everywhere a row index turns into a y position or back: src/editor/doc.rs, caret.rs, paint.rs, image.rs, scroll.rs, table.rs. HP-68 (size headings by level) builds on it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each shaped row has its own height and top, and hit testing, caret placement, scrolling, images and table grids use the per-row tops
- [x] #2 With every row the same height, layout and caret positions match today's, covered by unit tests
- [x] #3 A unit test with one taller row checks that a click below it lands on the right row and the caret draws at that row's top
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
1. ShapedLine.height (0 = body line height) and Renderer::row_tops. 2. Document keeps a tops table, rebuilt by set_rows. 3. caret_pos, hit_test, row_at, selection, reveal, glyph_at, rect selection, table_rows, image_top, paint use it. 4. Tests.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Nothing sets a row height yet, so every row is still the body line height. HP-68 sets ShapedLine.height. Scroll wheel and bar steps in control.rs still use the body line height as a uniform unit, on purpose.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Rows have an optional height; Document.tops holds every row's top plus the bottom, and hit testing, caret, selection, scroll reveal, table rows, image tops and paint read it. 254 tests pass, including a taller-row click and caret test; builds clean in debug and release.
<!-- SECTION:FINAL_SUMMARY:END -->
