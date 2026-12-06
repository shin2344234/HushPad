---
id: HP-62
title: >-
  [LATER] Clicking a password note's tab from another tab shows no password
  panel
status: To Do
assignee: []
created_date: '2026-12-06T06:20:14Z'
labels:
  - later
dependencies: []
ordinal: 62000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen by tools/checks.ps1 (HP-57) on the debug sample: opening on the password note (NM_SAMPLE_TAB=1) shows the password panel, but clicking its tab from another tab shows an empty editor and no field. Check on a real vault, then fix if it reproduces. Files: src/window.rs (activate), src/window/note_lock.rs.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
