---
id: HP-23
title: 'F31: per-tab undo and redo, grouped by word'
status: Done
assignee: []
created_date: '2026-12-06T05:26:10Z'
updated_date: '2026-12-06T14:12:54Z'
labels: []
milestone: m-0
dependencies:
  - HP-14
type: feature
ordinal: 23000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F31 undo (P9.2).

Files: new editor module.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given edits were made in a tab, then that tab has its own undo history of about 100 steps, with typing grouped by word
- [x] #2 When Ctrl+Z is pressed, then the last step undoes, and when Ctrl+Y is pressed, then it redoes
- [x] #3 Undo history buffers are overwritten before they are freed
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance criteria all verified, not assumed
- [x] #2 Builds and runs without new warnings
- [x] #3 Tests added or updated for changed behavior
- [x] #4 No work outside the task's scope
<!-- DOD:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added src/editor/undo.rs: a 100-step history per note, typing grouped by word, Ctrl+Z, Ctrl+Y and Ctrl+Shift+Z in the control. Step text lives in wiping Buffers. Tests cover grouping, the cap, per-note history, wipe and the keys. D-307.
<!-- SECTION:FINAL_SUMMARY:END -->
