---
id: HP-48
title: 'F5: offer Move to library in the close confirm'
status: Done
assignee: []
created_date: '2026-12-06T05:26:17Z'
updated_date: '2026-12-06T16:19:24Z'
labels: []
milestone: m-0
dependencies:
  - HP-47
type: feature
ordinal: 48000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F5 (P0.46) and F29 (the x button uses the same path).

Files: src/window.rs (close_tab), src/tabs.rs (close_rect).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 When Ctrl+W is pressed on an empty note, then it closes with no question
- [x] #2 When Ctrl+W is pressed on a note with text, then Hushpad asks first, offering Move to library (the default), Delete and Cancel
- [x] #3 Given a tab, when its x button is clicked, then it goes through the same path as Ctrl+W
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
close_tab asks Move to library (Yes, default), Delete (No), Cancel for a note with text; empty notes close silently; the x button and middle click share the path. Tab menu Delete keeps its own confirm (D-022). Verified by tools/checks.ps1 -Only close, 8 PASS.
<!-- SECTION:NOTES:END -->
