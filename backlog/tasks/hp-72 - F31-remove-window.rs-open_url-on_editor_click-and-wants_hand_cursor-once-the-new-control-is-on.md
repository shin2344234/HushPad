---
id: HP-72
title: >-
  F31: remove window.rs open_url, on_editor_click and wants_hand_cursor once the
  new control is on
status: Done
assignee: []
created_date: '2026-12-06T14:42:22Z'
updated_date: '2026-12-06T15:32:30Z'
labels: []
dependencies:
  - HP-32
ordinal: 72000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From HP-31 (D-312). src/editor/control.rs has its own open_url and task-box click, so the RichEdit-side handlers in src/window.rs go when HP-32 switches the new control on. The lane log labelled this F32; it belongs to F31.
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
HP-32 already removed window.rs open_url, on_editor_click, wants_hand_cursor, paint_overlays and grid.rs. Check what is left, then close.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Nothing left to remove: HP-32 already deleted the window.rs handlers and grid.rs. Grep of src/ confirms; no code changed.
<!-- SECTION:FINAL_SUMMARY:END -->
