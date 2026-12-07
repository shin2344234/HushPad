---
id: HP-98
title: 'F31: variable row heights in the editor'
status: In Progress
assignee: []
created_date: '2026-12-07T00:05:19Z'
updated_date: '2026-12-07T00:05:57Z'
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
- [ ] #1 Each shaped row has its own height and top, and hit testing, caret placement, scrolling, images and table grids use the per-row tops
- [ ] #2 With every row the same height, layout and caret positions match today's, covered by unit tests
- [ ] #3 A unit test with one taller row checks that a click below it lands on the right row and the caret draws at that row's top
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
