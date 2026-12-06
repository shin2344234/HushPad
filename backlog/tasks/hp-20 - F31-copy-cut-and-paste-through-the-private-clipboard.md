---
id: HP-20
title: 'F31: copy, cut and paste through the private clipboard'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-06T05:26:09Z'
updated_date: '2026-12-06T06:33:52Z'
labels: []
milestone: m-0
dependencies:
  - HP-17
type: feature
ordinal: 20000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F31 clipboard (P9.9), F22.

Files: new editor module, src/clipboard.rs, src/window.rs (on_copy, on_paste, clear_clipboard).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Given text is selected, when Ctrl+C or Ctrl+X is pressed, then the selection goes on the clipboard through the F22 private path and pastes into any other app
- [ ] #2 Given plain text was copied in any other app, when Ctrl+V or Shift+Insert is pressed, then it pastes at the caret
- [ ] #3 The clipboard staging copy is overwritten before it is freed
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
1. Document: selected_text, cut_selection, paste. 2. clipboard::read_text. 3. Control: Ctrl+C/X/V, Ctrl/Shift+Insert, Shift+Delete, WM_COPY/CUT/PASTE, 30 s clear timer. 4. Tests.
<!-- SECTION:PLAN:END -->
