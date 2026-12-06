---
id: HP-32
title: 'F31: replace RichEdit and stop loading Msftedit.dll'
status: Done
assignee: []
created_date: '2026-12-06T05:26:12Z'
updated_date: '2026-12-06T15:20:05Z'
labels: []
milestone: m-0
dependencies:
  - HP-15
  - HP-16
  - HP-17
  - HP-18
  - HP-19
  - HP-20
  - HP-21
  - HP-22
  - HP-23
  - HP-24
  - HP-25
  - HP-26
  - HP-27
  - HP-28
  - HP-29
  - HP-30
  - HP-31
  - HP-74
type: feature
ordinal: 32000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F31 (P0.11, D-012). The switch-over. Remove the RichEdit code it replaces.

Files: src/editor.rs, src/window.rs, src/main.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given a note is open, then it is edited in a control Hushpad owns, and Msftedit.dll is not loaded in the process
- [x] #2 cargo build --release and cargo test pass with no new warnings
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
Split (step 3): the new control has no WM_PAINT, so painting is HP-74 and goes first. After HP-74 this task swaps Editor over to the control and wires HP-67, HP-70, HP-72 and HP-73 leftovers as far as needed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Editor now wraps the F31 control (control::create, Document), RichEdit and Msftedit.dll are gone (checked: a debug run loads no msftedit or riched module, and the window paints headings, bold, a table grid, a picture and the caret). window.rs: find, image paste, shortcuts through WM_EDITOR_KEY and WM_EDITOR_PASTE_IMAGE (D-020). Removed grid.rs, the GDI overlays, click and cursor hooks. cargo build --release and cargo test pass with no warnings (193 tests). Open: HP-67 wrap setting, HP-70 file drops, HP-73 sealed history; HP-72 is done here.
<!-- SECTION:FINAL_SUMMARY:END -->
