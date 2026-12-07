---
id: HP-100
title: Backspace and Delete remove the whole selection, not one character
status: Done
assignee: []
created_date: '2026-12-07T00:25:32Z'
updated_date: '2026-12-07T00:29:38Z'
labels: []
milestone: m-0
dependencies: []
priority: high
ordinal: 100000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seth found on 7 December 2026: Ctrl+A then Backspace or Delete removes one character instead of the selected text. Document::backspace and Document::delete in src/editor/doc.rs ignore the anchor and always remove one character next to the caret; the WM_KEYDOWN handler in src/editor/control.rs calls them directly. cut_selection already removes a selection as one undo step. The bug is in v1.0.0 too. Check typing a character over a selection (WM_CHAR, Document::insert) and Ctrl+Backspace/Ctrl+Delete the same way.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 With text selected (Ctrl+A, Shift+arrows, mouse drag or an Alt+drag rectangle), Backspace and Delete remove exactly the selection and leave the caret at its start
- [x] #2 Typing a character with text selected replaces the selection
- [x] #3 One Ctrl+Z brings the removed selection back, and Backspace/Delete with no selection still remove one character
- [x] #4 Unit tests in src/editor/doc.rs (and the control tests that send WM_KEYDOWN) cover each case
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
1. Document::insert, backspace and delete call cut_selection first (shared removal, one undo step). insert replaces a selection as one step with the typed text. 2. Ctrl+Backspace/Ctrl+Delete do not exist (WM_CHAR 0x7F is ignored, Ctrl+Delete is not handled), so nothing to change there. 3. Unit tests in doc.rs and control.rs.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Document::backspace and delete call cut_selection first; insert removes the selection and types in one undo step (shared remove_selection). Covers Ctrl+A, Shift selection, drag and Alt+drag rectangles. Ctrl+Backspace and Ctrl+Delete do not exist (WM_CHAR 0x7F is ignored), so nothing changed there. Tests in doc.rs and control.rs. cargo test 264 pass, release build has no warnings.
<!-- SECTION:NOTES:END -->
