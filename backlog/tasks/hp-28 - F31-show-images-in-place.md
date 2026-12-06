---
id: HP-28
title: 'F31: show images in place'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:11Z'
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
- [ ] #1 Given a note is open in the new control, when a screenshot is pasted or an image file is dropped, then an ![image](nm:...) line is added and the picture shows in its place
- [ ] #2 Given the caret is on an image line, then the line shows its markdown
- [ ] #3 Given an image is shown, then it is decoded at most 2560 px on the longest side
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
