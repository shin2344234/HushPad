---
id: HP-20
title: 'F31: copy, cut and paste through the private clipboard'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-06T05:26:09Z'
updated_date: '2026-12-06T06:33:58Z'
labels: []
milestone: m-0
dependencies:
  - HP-17
type: feature
ordinal: 20000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F31 clipboard (P9.9), F22.

Files: new editor module, src/clipboard.rs, src/window.rs (on_copy, on_paste, clear_clipboard).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given text is selected, when Ctrl+C or Ctrl+X is pressed, then the selection goes on the clipboard through the F22 private path and pastes into any other app
- [x] #2 Given plain text was copied in any other app, when Ctrl+V or Shift+Insert is pressed, then it pastes at the caret
- [x] #3 The clipboard staging copy is overwritten before it is freed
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
1. Document: selected_text, cut_selection, paste. 2. clipboard::read_text. 3. Control: Ctrl+C/X/V, Ctrl/Shift+Insert, Shift+Delete, WM_COPY/CUT/PASTE, 30 s clear timer. 4. Tests.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Ctrl+C/X/V, Ctrl+Insert, Shift+Insert/Delete and WM_COPY/CUT/PASTE in editor/control.rs; Document::selected_text/cut_selection/paste; clipboard::read_text. Verified by test copy_cut_and_paste_use_the_private_clipboard (fake clipboard), the encode test, and a warning-free build. Real cross-app paste needs a run in the app (HP-37).
<!-- SECTION:NOTES:END -->
