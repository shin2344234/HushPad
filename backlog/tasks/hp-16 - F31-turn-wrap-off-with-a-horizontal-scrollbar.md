---
id: HP-16
title: 'F31: turn wrap off with a horizontal scrollbar'
status: Done
assignee: []
created_date: '2026-12-06T05:26:08Z'
updated_date: '2026-12-06T06:15:41Z'
labels: []
milestone: m-0
dependencies:
  - HP-15
type: feature
ordinal: 16000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F31 (P9.6). The settings switch is task F20.

Files: new editor module.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given wrap is off, then lines do not wrap and the editor shows a horizontal scrollbar
- [x] #2 Given wrap is off, when the user types, then the caret stays in view, and the wheel scrolls the same way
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
Add wrap flag to Document (unwrapped rows, content width), horizontal Scroll offset with caret reveal, WS_HSCROLL bar in control synced via SetScrollInfo, WM_HSCROLL handling. Files: src/editor/scroll.rs, doc.rs, control.rs, render.rs
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Document::set_wrap reshapes without wrapping, Scroll gains a sideways offset with caret reveal, and the control shows a horizontal scrollbar (ShowScrollBar, SetScrollInfo, WM_HSCROLL) while wrap is off. Tests in doc.rs, scroll.rs, control.rs; cargo test 122 pass, release build has no warnings. Entry point control::set_wrap for HP-35. D-304.
<!-- SECTION:FINAL_SUMMARY:END -->
