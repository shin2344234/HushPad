---
id: HP-11
title: 'F31: draw a note''s text as DirectWrite glyph runs, read only'
status: Done
assignee: []
created_date: '2026-12-06T05:26:06Z'
updated_date: '2026-12-06T05:52:57Z'
labels: []
milestone: m-0
dependencies:
  - HP-2
  - HP-10
type: feature
ordinal: 11000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F31 Flow, D-015. Built beside RichEdit behind the editor interface in src/editor.rs (R-6), not switched on yet.

Files: src/editor.rs, new module under src/editor.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given a note is open in the new control, then its text is shaped with IDWriteTextAnalyzer and drawn as Direct2D glyph runs
- [x] #2 The renderer receives glyph indices only, never the note text string
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance criteria all verified, not assumed
- [x] #2 Builds and runs without new warnings
- [x] #3 Tests added or updated for changed behavior
- [x] #4 No work outside the task's scope
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Files: Cargo.toml, Cargo.lock, src/editor.rs, src/editor/render.rs. Plan: move D2D/DWrite features to [dependencies] (Seth approved in chat 2026-12-06); add src/editor/render.rs with Renderer (shape lines through IDWriteTextAnalyzer, wipe the UTF-16 copy, ShapedLine holds glyph data only) and draw() that takes ShapedLine only; test by drawing onto a WIC bitmap.

Verified with cargo build (no warnings) and cargo test (92 pass): the renderer test shapes through IDWriteTextAnalyzer and draws glyph runs onto a WIC bitmap; Renderer::draw takes only ShapedLine (glyph indices, advances, offsets). Default script analysis, see D-301.
<!-- SECTION:NOTES:END -->
