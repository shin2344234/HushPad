---
id: HP-14
title: 'F31: type through WM_CHAR, with the autosave hook'
status: In Progress
assignee: []
created_date: '2026-12-06T05:26:07Z'
updated_date: '2026-12-06T06:02:35Z'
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
- [ ] #1 Given a note is open, when text is typed, then it arrives as finished characters through WM_CHAR, and Backspace, Delete and Enter edit it
- [ ] #2 When the Win+. emoji panel sends characters, then they go into the note
- [ ] #3 The editor shows no IME composition window and registers no TSF text store
- [ ] #4 Given a note is being typed in, when typing stops for 500 ms, then the note saves
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. render.rs: ShapedLine gains starts (byte offset per glyph) and end, so a caret column maps to a buffer offset.
2. doc.rs: Document holds Buffer, shaped rows and CaretState; WM_CHAR decoding (surrogate pairs), Backspace, Delete, Enter, on_change hook.
3. control.rs: window class and proc for WM_CHAR, Delete and caret keys, IME composition window suppressed, no TSF.
4. window.rs: schedule_save becomes pub(crate) as the hook.
5. Tests on a hidden window.
<!-- SECTION:PLAN:END -->
