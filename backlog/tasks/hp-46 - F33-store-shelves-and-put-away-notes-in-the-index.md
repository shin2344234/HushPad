---
id: HP-46
title: 'F33: store shelves and put-away notes in the index'
status: Done
assignee: []
created_date: '2026-12-06T05:26:17Z'
updated_date: '2026-12-06T15:26:10Z'
labels: []
milestone: m-0
dependencies:
  - HP-32
type: feature
ordinal: 46000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F33, ARCHITECTURE Index > Library (P9.11). Built on the new editor (R-8).

Files: src/vault.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The index holds the shelf tree (id, name, parent), each put-away note's name, shelf and put-away date, and the last-used shelf, encrypted like note text
- [x] #2 A note is in the tab order or the library, never both, and moving it between them is one atomic index write
- [x] #3 Shelves nest to any depth
- [x] #4 Unit tests cover a move in, a move out and a reload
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
1. Add Shelf, LibraryEntry and Placement to the index (shelves, library, last_shelf, was).
2. Vault methods: add_shelf, move_to_library, move_from_library, each one write_index with in-memory rollback on failure.
3. Load library from the index; library notes count for orphan image cleanup and delete_note.
4. Tests: move in, move out, reload, nesting, failed write.

Files: src/vault.rs
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Index now holds shelves, library records and last_shelf; add_shelf, move_to_library and move_from_library each do one index write and restore memory on failure. Tests: nesting, move in/out/reload, locks and images, failed write, no plaintext. cargo test 197 pass, release build no new warnings. See D-200.
<!-- SECTION:FINAL_SUMMARY:END -->
