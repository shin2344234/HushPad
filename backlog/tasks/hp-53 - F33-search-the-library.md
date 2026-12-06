---
id: HP-53
title: 'F33: search the library'
status: Done
assignee: []
created_date: '2026-12-06T05:26:19Z'
updated_date: '2026-12-06T17:07:56Z'
labels: []
milestone: m-0
dependencies:
  - HP-49
type: feature
ordinal: 53000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F33.

Files: new library panel module, src/search.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given the panel is open, when text is typed in the search box at its top, then it matches note names, shelf names and note text
- [x] #2 A note with its own password matches by name only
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
1. Search edit above the tree. 2. search::library_filter on names, shelf names, note text; passworded notes by name. 3. Live check -Only search.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Files: src/search.rs, src/window/library_panel.rs, src/window.rs, tools/checks.ps1. Search -Only search 7 PASS; library, panel, open, manage, move, close 61 PASS total, cargo test 208 pass.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A search box above the library tree filters rows as you type on note names, shelf names and note text. A note with its own password matches by name only. D-027 records the design.
<!-- SECTION:FINAL_SUMMARY:END -->
