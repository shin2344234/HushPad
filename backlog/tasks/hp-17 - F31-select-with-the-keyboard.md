---
id: HP-17
title: 'F31: select with the keyboard'
status: Done
assignee: []
created_date: '2026-12-06T05:26:08Z'
updated_date: '2026-12-06T06:18:48Z'
labels: []
milestone: m-0
dependencies:
  - HP-14
type: feature
ordinal: 17000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F31 selection (P9.4).

Files: new editor module.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given a note is open, when Shift+arrows, Ctrl+Shift+arrows, Shift+Home, Shift+End or Ctrl+A is pressed, then the selection extends by character, by word, to the line start or end, or covers the whole note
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
Document keeps an anchor byte offset. Shift+caret keys move the caret and keep the anchor; Ctrl+Left/Right jump by word; Ctrl+A selects all. Files: src/editor/doc.rs, src/editor/control.rs, src/editor/caret.rs
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Document keeps an anchor byte offset. Shift+caret keys, Ctrl+Shift+Left/Right (word), Shift+Home/End and Ctrl+A extend the selection; tests in doc.rs and control.rs. Selection is not drawn yet. cargo test 125 pass, release build has no warnings.
<!-- SECTION:NOTES:END -->
