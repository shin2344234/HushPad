---
id: HP-25
title: 'F31: render inline markdown with hidden or dimmed markers'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-06T05:26:10Z'
updated_date: '2026-12-06T14:19:00Z'
labels: []
milestone: m-0
dependencies:
  - HP-14
type: feature
ordinal: 25000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F6 through F31 (P0.12).

Files: src/markdown.rs, new editor module.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given a note is open in the new control, when bold, italic, strikethrough, inline code or links are typed, then they render while typing, with their markers hidden or dimmed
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
1. New src/editor/inline.rs: turn markdown::parse spans into one flag byte per source byte (bold, italic, strike, code, link, hidden marker).
2. render.rs: load bold, italic, bold italic and Consolas faces; shape_styled splits each line into runs by flags, skips hidden marker chars (keeping byte offsets), tags each glyph; draw groups runs by flags and picks face, brush, strike and underline.
3. doc.rs: reparse on each reshape; markers show dimmed on the caret's line and hide elsewhere; reshape when the caret changes line.
4. Tests for flags, shaping, drawing and typing; cargo build and test.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Inline bold, italic, strike, code and links render in the new editor's shaper and drawer. Marks hide off the caret line and show dimmed on it. See D-308. Not yet wired to a window (HP-32).
<!-- SECTION:NOTES:END -->
