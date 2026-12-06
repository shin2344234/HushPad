---
id: HP-75
title: 'F31: repaint the editor after find and search-all select a match'
status: To Do
assignee: []
created_date: '2026-12-06T15:35:37Z'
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
- [ ] #1 After F3, Shift+F3 and opening a Search all hit, the match shows highlighted in the editor with no further input
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
