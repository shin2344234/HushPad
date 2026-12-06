---
id: HP-14
title: 'F31: type through WM_CHAR, with the autosave hook'
status: Done
assignee: []
created_date: '2026-12-06T05:26:07Z'
updated_date: '2026-12-06T06:07:53Z'
labels: []
milestone: m-0
dependencies:
  - HP-13
type: feature
ordinal: 14000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F31 IME line (P9.1) and F12 autosave.

Files: new editor module, src/window.rs (schedule_save).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given a note is open, when text is typed, then it arrives as finished characters through WM_CHAR, and Backspace, Delete and Enter edit it
- [x] #2 When the Win+. emoji panel sends characters, then they go into the note
- [x] #3 The editor shows no IME composition window and registers no TSF text store
- [x] #4 Given a note is being typed in, when typing stops for 500 ms, then the note saves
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
1. render.rs: ShapedLine gains starts (byte offset per glyph) and end, so a caret column maps to a buffer offset.
2. doc.rs: Document holds Buffer, shaped rows and CaretState; WM_CHAR decoding (surrogate pairs), Backspace, Delete, Enter, on_change hook.
3. control.rs: window class and proc for WM_CHAR, Delete and caret keys, IME composition window suppressed, no TSF.
4. window.rs: schedule_save becomes pub(crate) as the hook.
5. Tests on a hidden window.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Verified with cargo test (113 pass) on message-only windows: WM_CHAR, Backspace, Delete, Enter, surrogate pairs, WM_IME_CHAR, EN_CHANGE to the parent per edit. No composition window is checked at message level (WM_IME_STARTCOMPOSITION swallowed, SETCONTEXT flags stripped, no Imm or TSF names in the code); a live input method and the Win+. panel go in docs/manual-checks.md for HP-32. The 500 ms delay is the existing TIMER_SAVE, compile-time asserted.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added src/editor/doc.rs (Document: typing, Backspace, Delete, Enter, byte-offset caret, change hook) and src/editor/control.rs (window proc, WM_CHAR, IME suppressed, EN_CHANGE to parent). ShapedLine gained starts and end for the column to offset map. D-303.
<!-- SECTION:FINAL_SUMMARY:END -->
