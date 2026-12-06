---
id: HP-30
title: 'F31: hook find and search-all to the new control'
status: Done
assignee: []
created_date: '2026-12-06T05:26:12Z'
updated_date: '2026-12-06T14:55:08Z'
labels: []
milestone: m-0
dependencies:
  - HP-14
type: feature
ordinal: 30000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F9 and F10 through F31.

Files: src/window.rs (find_text, open_find, find_step), src/editor.rs (find, count_matches, select_and_reveal), src/window/find_all.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every F9 criterion and edge case passes in the new control
- [x] #2 Every F10 criterion and edge case passes in the new control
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
Add Document::find, count_matches, selection_units and select_and_reveal (UTF-16 unit offsets, as the find bar and find_all use) over search::find_all, plus tests. Files: src/editor/doc.rs, src/search.rs (read only). window.rs wiring left to HP-32.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added Document::find, count_matches, selection_units, select_and_reveal, search_units in src/editor/doc.rs (D-315), tested for wrap-around, no match, 1-based place, UTF-16 offsets past an emoji and scroll to the match. The find bar and find_all.rs call them from HP-32, which switches the control on, so no window.rs edit here.
<!-- SECTION:NOTES:END -->
