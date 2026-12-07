---
id: HP-65
title: '[LATER] F31: keep a glyph to UTF-16 cluster map per ShapedLine row'
status: Done
assignee: []
created_date: '2026-12-06T06:30:59Z'
updated_date: '2026-12-07T00:00:37Z'
labels: []
dependencies: []
ordinal: 65000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the export lane (D-302). HP-14 needs a per-row map from glyph to UTF-16 cluster to turn a caret column into a buffer offset. Files: src/editor module (ShapedLine).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 ShapedLine has a per-glyph field giving the UTF-16 code unit offset in the note where the glyph's text starts, filled by Renderer::shape_run and kept by slice, so wrapped rows keep their own entries
- [x] #2 The offsets count UTF-16 units, so a character outside the BMP advances the map by 2 while the byte map advances by its UTF-8 length
- [x] #3 A unit test shapes a line with multi-byte and astral characters (for example an accented letter and an emoji) over two lines and checks the map against the expected UTF-16 offsets, for both unwrapped and wrapped rows
- [x] #4 cargo build --release and cargo test pass with no new warnings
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
1. Add utf16 Vec<u32> to ShapedLine, same length as starts. 2. shape_styled tracks the UTF-16 base per line, shape_run fills the map from the cluster array. 3. slice copies it. 4. Fix caret.rs test fixture. 5. Unit test with accented and astral characters, wrapped and not.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Files: src/editor/render.rs, src/editor/caret.rs (test fixture only)
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added ShapedLine.units, the UTF-16 offset in the note per glyph, filled in shape_run beside starts and kept by slice. New test units_map_each_glyph_to_its_utf16_offset covers accented and astral text, wrapped and not. caret.rs test fixture got ..Default::default(). cargo test: 241 passed; release build clean.
<!-- SECTION:FINAL_SUMMARY:END -->
