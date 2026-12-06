---
id: HP-74
title: 'F31: paint the new control (text, selection, caret, tables, images)'
status: Done
assignee: []
created_date: '2026-12-06T15:11:31Z'
updated_date: '2026-12-06T15:14:01Z'
labels: []
milestone: m-0
dependencies: []
ordinal: 74000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The new editor window (src/editor/control.rs) has no WM_PAINT. Add it: a Direct2D HwndRenderTarget on the window, the background from theme, the shaped rows via Renderer::draw at the scroll offset (top and left), the selection and Alt+drag rectangle, a blinking caret while focused, table grids via table::draw, pictures via image::draw, and a resize of the target on WM_SIZE. Files: src/editor/control.rs, src/editor/doc.rs. HP-32 swaps the control in once this draws.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given text, a selection and the caret, when the window paints, then the rows, the selection, the caret, table grids and pictures draw at the scroll offset
- [x] #2 cargo build --release and cargo test pass with no new warnings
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
1. Add Direct2D HwndRenderTarget per window, created lazily, resized on WM_SIZE. 2. WM_PAINT: clear to theme bg, draw rows at (PAD-left, -top), selection rects, tables, images, caret. 3. Caret blink timer while focused. 4. Test that a paint call runs without error.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added src/editor/paint.rs: a per-window Direct2D target, draw() into any render target, WM_PAINT, WM_ERASEBKGND, focus and caret blink in control.rs, Document::selection_rects and caret_point. Verified by bitmap pixel tests, a real child-window paint test, cargo build --release and cargo test (192 pass, no warnings).
<!-- SECTION:FINAL_SUMMARY:END -->
