---
id: HP-13
title: 'F31: add caret, hit testing and caret keys'
status: Done
assignee: []
created_date: '2026-12-06T05:26:07Z'
updated_date: '2026-12-06T05:59:26Z'
labels: []
milestone: m-0
dependencies:
  - HP-12
type: feature
ordinal: 13000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F31 (P0.12: every F6 to F11 criterion must pass again, which needs a working caret).

Files: new editor module.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given a note is open, when the text is clicked, then the caret goes to the clicked spot
- [x] #2 Given a note is open, when an arrow key, Home, End, PgUp or PgDn is pressed, then the caret moves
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
Added src/editor/caret.rs: Caret, hit_test, CaretState with Left/Right/Up/Down/Home/End/PageUp/PageDown and a goal x. ShapedLine gained a wrapped flag. Six tests, 99 pass, build has no warnings.
<!-- SECTION:NOTES:END -->
