---
id: HP-102
title: 'F31: caret, selection and clicks inside right-to-left runs'
status: In Progress
assignee: []
created_date: '2026-12-07T00:38:20Z'
updated_date: '2026-12-07T00:47:04Z'
labels: []
milestone: m-0
dependencies:
  - HP-101
priority: low
ordinal: 102000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From HP-64. Once runs are reordered visually (HP-101), caret x positions, selection rectangles and click hit testing in src/editor/render.rs and src/editor/caret.rs must map through reversed runs, and wrapping can split a right-to-left run.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Arrow keys move the caret one character in logical order and it draws at the right x inside a right-to-left run
- [ ] #2 A click inside a right-to-left run puts the caret at the nearest character boundary
- [ ] #3 Selection across a direction change highlights the right glyphs, covered by unit tests
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
