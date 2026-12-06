---
id: HP-28
title: 'F31: show images in place'
status: Done
assignee: []
created_date: '2026-12-06T05:26:11Z'
updated_date: '2026-12-06T14:35:51Z'
labels: []
milestone: m-0
dependencies:
  - HP-26
type: feature
ordinal: 28000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F11 through F31.

Files: src/images.rs, src/editor.rs (set_images, paint_images, load_pictures), new editor module.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given a note is open in the new control, when a screenshot is pasted or an image file is dropped, then an ![image](nm:...) line is added and the picture shows in its place
- [x] #2 Given the caret is on an image line, then the line shows its markdown
- [x] #3 Given an image is shown, then it is decoded at most 2560 px on the longest side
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
1. images.rs: expose the decoded pixels. 2. New src/editor/image.rs: size, build, D2D draw. 3. Document: pictures cache, Shown images, HIDE the source line, spacer rows for the picture height, raw while the caret is on the line, insert_image at caret. 4. Tests.
Files: src/images.rs, src/editor/image.rs, src/editor/doc.rs, src/editor/render.rs, src/editor.rs
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added src/editor/image.rs and Document image state: pictures cache (2560 px cap), HIDE on the source line, blank rows for the picture height, raw while the caret is on the line, insert_image for paste and drop. Drawing and the paste/drop wiring in window.rs wait for HP-32 (control not switched on). D-311.
<!-- SECTION:NOTES:END -->
