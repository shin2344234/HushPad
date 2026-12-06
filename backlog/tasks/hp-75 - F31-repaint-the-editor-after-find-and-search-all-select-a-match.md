---
id: HP-75
title: 'F31: repaint the editor after find and search-all select a match'
status: Done
assignee: []
created_date: '2026-12-06T15:35:37Z'
updated_date: '2026-12-06T17:27:13Z'
labels: []
milestone: m-0
dependencies: []
type: bug
ordinal: 75000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by HP-34 (F9, F10). Ctrl+F then F3, and a Search all hit, select the match with Editor::select_and_reveal (src/editor.rs), which never asks the control to repaint. The match is selected and the find bar counts it, but the highlight shows only after the next repaint (a click or a key). RichEdit used ES_NOHIDESEL and showed it at once. Fix: repaint (and sync the scroll bar) after select_and_reveal, and add a test that the window is invalidated.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After F3, Shift+F3 and opening a Search all hit, the match shows highlighted in the editor with no further input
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
1. Add control::select_and_reveal that selects then sync_bar (repaint + scroll bar). 2. Editor::select_and_reveal calls it. 3. Unit test: window is invalidated. 4. Live check F3, Shift+F3, Search all.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Files: src/editor.rs, src/editor/control.rs

Editor::select_and_reveal now goes through control::select_and_reveal, which runs sync_bar (repaint and scroll bar). Unit test selecting_a_match_invalidates_the_window. Live check findpaint: F3, F3, Shift+F3 and a Search all hit each change the editor with no input; with the fix reverted the three F3 steps fail at 0.00%.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
F3 and Shift+F3 now repaint the editor right after selecting a match. Verified by cargo test (210 pass) and tools/checks.ps1 -Only findpaint (4 pass; the F3 steps fail without the fix).
<!-- SECTION:FINAL_SUMMARY:END -->
