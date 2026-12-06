---
id: HP-10
title: 'F31: add a text buffer that wipes on free and resize'
status: In Progress
assignee: []
created_date: '2026-12-06T05:26:06Z'
updated_date: '2026-12-06T05:36:52Z'
labels: []
milestone: m-0
dependencies:
  - HP-1
type: feature
ordinal: 10000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F31 (P0.10, D-012). The base the new editor keeps note text in.

Files: src/secret.rs, new module under src/editor.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Given a buffer holds note text, when it is freed or resized, then it is overwritten first
- [ ] #2 Unit tests cover free, grow and shrink
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add src/editor/buffer.rs: Buffer, a UTF-8 text buffer over a zero-filled Vec<u8> plus a length.
2. Grow and shrink allocate a new vec, copy, then zeroize the old one before it drops. Deletes zero the vacated tail. Drop zeroizes.
3. Tests record every retired allocation and check it was all zero, for free, grow and shrink.
4. Register the module from src/editor.rs.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Files: src/editor/buffer.rs, src/editor.rs
<!-- SECTION:NOTES:END -->
