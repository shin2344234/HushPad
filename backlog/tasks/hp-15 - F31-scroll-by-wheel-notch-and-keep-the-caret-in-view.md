---
id: HP-15
title: 'F31: scroll by wheel notch and keep the caret in view'
status: Done
assignee: []
created_date: '2026-12-06T05:26:07Z'
updated_date: '2026-12-06T06:12:08Z'
labels: []
milestone: m-0
dependencies:
  - HP-14
type: feature
ordinal: 15000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F31 (P9.6).

Files: new editor module.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given a note is open, when the mouse wheel turns, then the editor scrolls by the Windows lines-per-notch setting
- [x] #2 When the user types, then the caret stays in view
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
Added src/editor/scroll.rs (offset, wheel by SPI_GETWHEELSCROLLLINES lines per notch or a page, reveal caret). Document keeps the offset and reveals the caret after every edit, caret key and resize. control.rs handles WM_MOUSEWHEEL and the view height. Checked by unit tests in scroll.rs, doc.rs and control.rs (wheel through SendMessage, typing past the bottom); full cargo test 119 pass and release build has no warnings. Not seen in the running app, since the editor is not switched on until HP-32.
<!-- SECTION:NOTES:END -->
