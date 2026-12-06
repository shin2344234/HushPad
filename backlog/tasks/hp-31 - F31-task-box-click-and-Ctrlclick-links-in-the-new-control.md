---
id: HP-31
title: 'F31: task-box click and Ctrl+click links in the new control'
status: Done
assignee: []
created_date: '2026-12-06T05:26:12Z'
updated_date: '2026-12-06T14:40:50Z'
labels: []
milestone: m-0
dependencies:
  - HP-26
type: feature
ordinal: 31000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F30 through F31.

Files: src/window.rs (on_editor_click, open_url), src/editor.rs (toggle_task_at, link_at), new editor module.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every F30 criterion passes in the new control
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
1. Document keeps the last parse's tasks and links (links zeroized on replace and wipe).
2. Document::glyph_at(x,y) finds the char under the pointer; toggle_task_at(x,y) flips [ ]/[x] as one undoable edit; link_at(x,y) returns the url.
3. control.rs WM_LBUTTONDOWN: plain click on a task toggles it and consumes the press; Ctrl+click on a link opens it (http, https, mailto only); other clicks place the caret as before. WM_SETCURSOR shows the hand over a task, or over a link with Ctrl held.
4. Tests in doc.rs and control.rs.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Files: src/editor/doc.rs, src/editor/control.rs, src/editor/caret.rs
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The new control now flips a task box on a plain click (one undoable edit, caret unchanged) and opens http, https and mailto links on Ctrl+click, with the hand cursor over each. Verified by three control tests and a full cargo test (165 pass); release build has no warnings. Control is not switched on until HP-32, so no live run. D-312 records the duplicated open_url.
<!-- SECTION:FINAL_SUMMARY:END -->
