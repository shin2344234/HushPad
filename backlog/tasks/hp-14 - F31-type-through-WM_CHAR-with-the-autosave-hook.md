---
id: HP-14
title: 'F31: type through WM_CHAR, with the autosave hook'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:07Z'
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
