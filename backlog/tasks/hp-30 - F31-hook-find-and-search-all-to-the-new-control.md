---
id: HP-30
title: 'F31: hook find and search-all to the new control'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:12Z'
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
- [ ] #1 Every F9 criterion and edge case passes in the new control
- [ ] #2 Every F10 criterion and edge case passes in the new control
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
