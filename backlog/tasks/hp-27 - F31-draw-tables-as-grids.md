---
id: HP-27
title: 'F31: draw tables as grids'
status: In Progress
assignee: []
created_date: '2026-12-06T05:26:11Z'
updated_date: '2026-12-06T14:24:16Z'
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
- [ ] #1 Given a note holds a table, then the table draws as a grid over its source text in the new control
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
Files: src/editor/render.rs, src/editor/inline.rs, src/editor/doc.rs, src/editor/table.rs (new), src/editor.rs
1. HIDE look flag: the renderer keeps a hidden glyph run in place but skips drawing it.
2. table.rs builds each table from the parse as cell ShapedLines (glyph data only) with column widths and byte ranges, and draws the grid with Direct2D.
3. Document marks table bytes HIDE unless the caret is in the table (then raw source shows), and exposes grid layout in text pixels.
4. Tests: WIC ink test of grid vs raw, layout and caret toggle.
<!-- SECTION:PLAN:END -->
