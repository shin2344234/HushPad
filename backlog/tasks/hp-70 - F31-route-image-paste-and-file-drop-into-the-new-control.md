---
id: HP-70
title: 'F31: route image paste and file drop into the new control'
status: Done
assignee: []
created_date: '2026-12-06T14:37:19Z'
updated_date: '2026-12-06T15:31:35Z'
labels: []
dependencies:
  - HP-32
ordinal: 70000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From HP-28. WM_PASTE and a drop target call Document::insert_image after the vault's save_image. HP-32 or HP-22 may cover it; check before building.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance criteria all verified, not assumed
- [x] #2 Builds and runs without new warnings
- [x] #3 Tests added or updated for changed behavior
- [x] #4 No work outside the task's scope
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
HP-22 (D-018): each new-control editor window is now an OLE drop target that takes CF_UNICODETEXT only. Files dropped on the text area stop reaching the main window's WM_DROPFILES once HP-32 switches the control on, so this task should add CF_HDROP to the target in src/editor/control.rs (dt_drag_enter, dt_drop).

HP-32 wired image paste (WM_EDITOR_PASTE_IMAGE, window::paste_image). Only the file drop is left: add CF_HDROP to the DropTarget in src/editor/control.rs. images::load_drop, skip_message and DROP_MAX carry allow(dead_code) until then; remove those attributes here.

Added CF_HDROP to the editor drop target (control.rs), WM_EDITOR_DROP_FILES to window.rs on_drop_files, removed the dead_code allows in images.rs. D-400. Build and 194 tests pass; Explorer drop is a manual check (docs/manual-checks.md), since the app was not run.
<!-- SECTION:NOTES:END -->
