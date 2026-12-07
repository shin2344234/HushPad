---
id: HP-62
title: >-
  [LATER] Clicking a password note's tab from another tab shows no password
  panel
status: Done
assignee: []
created_date: '2026-12-06T06:20:14Z'
updated_date: '2026-12-07T00:29:59Z'
labels:
  - later
dependencies: []
ordinal: 62000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen by tools/checks.ps1 (HP-57) on the debug sample: opening on the password note (NM_SAMPLE_TAB=1) shows the password panel, but clicking its tab from another tab shows an empty editor and no field. Check on a real vault, then fix if it reproduces. Files: src/window.rs (activate), src/window/note_lock.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 On the debug sample opened on the plain note, clicking the password note's tab shows its password field and no editor (checks.ps1 tabpanel.panel-on-click)
- [x] #2 Clicking back to the plain note shows its editor and hides the password field (tabpanel.editor-back)
- [x] #3 Switching between locked notes clears the typed password text from the fields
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
1. Reproduced with new check tabpanel (fails on panel-on-click). 2. activate() shows the editor unconditionally and never places the fields; hide the editor and place the fields from the panel state it already holds (with_app is not reentrant, so pass the panel). 3. Clear the fields when the tab changes. 4. Run tabpanel and passwords checks, cargo test.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
activate() showed the editor and never placed the password fields. It now hides the editor and places the fields from the active note's panel, clears typed text on a tab change, and focuses the first field. New check tabpanel in tools/checks.ps1 failed before the fix and passes after; passwords checks and cargo test pass.
<!-- SECTION:FINAL_SUMMARY:END -->
