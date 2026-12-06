---
id: HP-16
title: 'F31: turn wrap off with a horizontal scrollbar'
status: In Progress
assignee: []
created_date: '2026-12-06T05:26:08Z'
updated_date: '2026-12-06T06:13:02Z'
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
- [ ] #1 Given wrap is off, then lines do not wrap and the editor shows a horizontal scrollbar
- [ ] #2 Given wrap is off, when the user types, then the caret stays in view, and the wheel scrolls the same way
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
Add wrap flag to Document (unwrapped rows, content width), horizontal Scroll offset with caret reveal, WS_HSCROLL bar in control synced via SetScrollInfo, WM_HSCROLL handling. Files: src/editor/scroll.rs, doc.rs, control.rs, render.rs
<!-- SECTION:PLAN:END -->
