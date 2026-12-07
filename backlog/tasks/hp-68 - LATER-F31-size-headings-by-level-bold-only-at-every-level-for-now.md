---
id: HP-68
title: '[LATER] F31: size headings by level, bold only at every level for now'
status: Done
assignee: []
created_date: '2026-12-06T14:28:05Z'
updated_date: '2026-12-07T00:14:32Z'
labels:
  - later
dependencies:
  - HP-98
ordinal: 68000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From HP-26 (D-309). Headings are bold at every level today. Size them by level in the F31 renderer.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Heading text draws larger by level: H1 1.6x, H2 1.4x, H3 1.25x, H4 1.1x, H5 and H6 body size and bold
- [x] #2 A heading's row is taller by the same factor, and the caret, hit test and paint follow the per-row tops
- [x] #3 A heading that wraps keeps its size on every row
- [x] #4 The caret line shows its raw markdown at the same size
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
Carry heading level from Style::Heading through inline::heads (byte ranges), Renderer::shape_headed scales em, ShapedLine.height and scale per line, draw scales font size and baseline.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Files: src/editor/inline.rs, src/editor/render.rs, src/editor/doc.rs
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Headings are sized by level (H1 1.6x to H4 1.1x, H5 and H6 body size, bold). inline::heads carries the level, Renderer::shape_headed scales the font and row height, draw scales size and baseline. D-402. Tests in render.rs, doc.rs, inline.rs.
<!-- SECTION:FINAL_SUMMARY:END -->
