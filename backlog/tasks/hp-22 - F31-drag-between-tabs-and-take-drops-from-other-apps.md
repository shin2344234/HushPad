---
id: HP-22
title: 'F31: drag between tabs and take drops from other apps'
status: Done
assignee: []
created_date: '2026-12-06T05:26:09Z'
updated_date: '2026-12-06T15:05:50Z'
labels: []
milestone: m-0
dependencies:
  - HP-21
type: feature
ordinal: 22000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F31 drag scope (P9.5).

Files: new editor module, src/window.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given Hushpad text is dragged, when it is dropped on another Hushpad tab, then it lands there
- [x] #2 When Hushpad text is dropped on another app, then nothing happens
- [x] #3 Given text is dragged in from another app, when it is dropped, then it is inserted at the drop point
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
1. Document: drag_take (ends a drag, hands out the text, removes it unless copying), drag_cancel, drop_text (insert at a point or the caret as one undo step, placed text selected).
2. control.rs: on release, find the spot under the pointer (this text area, another editor window, the tab strip through the parent, or nowhere); a release anywhere else changes nothing.
3. control.rs: hand-built OLE IDropTarget registered on each control that takes CF_UNICODETEXT from other apps and inserts it at the drop point.
4. window.rs: answer the drop message with the tab under the point, activated.
5. Tests for the three criteria.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Files: src/editor/doc.rs, src/editor/control.rs, src/window.rs

Verified with cargo test (187 pass): text_dragged_onto_another_tab_lands_there (move to a point and Ctrl+copy to a tab's caret, each note undoes its half), text_dropped_outside_hushpad_changes_nothing, text_dragged_in_from_another_app_lands_at_the_drop_point (drag_enter, drag_over and drop through the target's vtable with a fake IDataObject, CRLF to LF, non-text refused), a_real_editor_registers_for_drops_and_revokes_on_destroy (real RegisterDragDrop on a child window). Release and debug builds have no warnings. The WindowFromPoint and WM_EDITOR_DROP path runs live only after HP-32; HP-34 carries that check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Drag between notes and drops from other programs (D-018). A drag ends where the pointer is: its own text, another editor at the drop point, a tab (the parent's drop_tab makes it current and it takes the text at its caret), or nowhere, which changes nothing. Plain drag moves, Ctrl copies, the source deletes only after the target took the text. Each editor registers a hand-built OLE IDropTarget for CF_UNICODETEXT from other programs, so no crate feature was added. Follow-ups noted on HP-70 (file drops into this target) and HP-34 (live check after HP-32).
<!-- SECTION:FINAL_SUMMARY:END -->
