---
id: HP-18
title: 'F31: select with the mouse'
status: Done
assignee: []
created_date: '2026-12-06T05:26:08Z'
updated_date: '2026-12-06T06:26:46Z'
labels: []
milestone: m-0
dependencies:
  - HP-17
type: feature
ordinal: 18000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F31 selection (P9.4).

Files: new editor module.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given a note is open, when the mouse drags, Shift+clicks, double-clicks or triple-clicks, then text is selected by drag, extended to the click, a word, or a paragraph
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance criteria all verified, not assumed
- [x] #2 Builds and runs without new warnings
- [x] #3 Tests added or updated for changed behavior
- [x] #4 No work outside the task's scope
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Test key-state fix: the editor control tests no longer read GetKeyState. In test builds control.rs down() reads a per-thread HELD table, so the stuck Ctrl and Alt on this machine and keys held by other test threads cannot change them. The shift test sets keys in that table. cargo test passed 128 with the stuck state present.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Mouse selection added to the new editor. Document::mouse_down and mouse_drag handle a click, Shift+click, double-click (word) and triple-click (line with its break); a drag grows by characters, words or lines. control.rs handles WM_LBUTTONDOWN (focus and capture, click counting from the system double-click time and size), WM_MOUSEMOVE and WM_LBUTTONUP. Verified with new doc and control tests; cargo test 128 pass, release build has no warnings. Tests now read held keys from a per-thread table, so a key held elsewhere cannot fail them.
<!-- SECTION:FINAL_SUMMARY:END -->
