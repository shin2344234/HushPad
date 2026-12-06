---
id: HP-48
title: 'F5: offer Move to library in the close confirm'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:17Z'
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
- [ ] #1 When Ctrl+W is pressed on an empty note, then it closes with no question
- [ ] #2 When Ctrl+W is pressed on a note with text, then Hushpad asks first, offering Move to library (the default), Delete and Cancel
- [ ] #3 Given a tab, when its x button is clicked, then it goes through the same path as Ctrl+W
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
