---
id: HP-19
title: 'F31: select a rectangle with Alt+drag'
status: Done
assignee: []
created_date: '2026-12-06T05:26:09Z'
updated_date: '2026-12-06T06:29:20Z'
labels: []
milestone: m-0
dependencies:
  - HP-18
type: feature
ordinal: 19000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F31 (P9.4).

Files: new editor module.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given a note is open, when the mouse drags with Alt held, then a rectangle of text across lines is selected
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
Alt held at WM_LBUTTONDOWN starts a rectangle (Document::rect_down). Dragging updates it, and Document::rect_selection lists one byte range per row between the two corner x values. A plain press, a key or a reshape drops it. Verified by tests in doc.rs and control.rs (alt_drag_selects_a_rectangle*); no warnings on cargo build.
<!-- SECTION:NOTES:END -->
