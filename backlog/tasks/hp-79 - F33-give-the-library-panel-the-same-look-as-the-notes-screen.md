---
id: HP-79
title: 'F33: give the library panel the same look as the notes screen'
status: To Do
assignee: []
created_date: '2026-12-06T16:37:00Z'
labels: []
milestone: m-0
dependencies:
  - HP-52
  - HP-53
  - HP-54
type: feature
ordinal: 79000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seth asked on 6 December 2026 for the library panel to look like the main notes screen. HP-49 built the panel as a stock Win32 tree view (src/window/library_panel.rs, WC_TREEVIEW with TVS_HASLINES and TVS_HASBUTTONS). It sets only the tree's fill (theme::field_bg) and text color, so the selection highlight, scroll bars, expand buttons and lines still come from Windows. The notes screen paints with theme::bg and the tab strip draws its own rounded hover and selected fills (src/tabs.rs). Use the colors in src/theme.rs and add no new crate or crate feature (P9.14).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With the dark palette, the panel's background, text, shelf lines, expand buttons and scroll bars use the notes screen's colors from src/theme.rs, and no system blue, white or light gray part shows anywhere in the panel, its search box or its right-click menu
- [ ] #2 The hovered row and the selected row use the same fills as the tab strip (theme::tab_hover and theme::selected_bg), and the selected row stays in that color when focus moves to the editor
- [ ] #3 Note and shelf names use the same font face and size as the tab strip, and the panel's padding and its edge against the editor match the spacing of the tab strip and find bar
- [ ] #4 With a Windows high-contrast theme on, the panel takes the system colors the same way the rest of the window does
- [ ] #5 Screenshots of the notes screen with the panel open, in the dark palette and in high contrast, are compared side by side, and the result is recorded in docs/check-results.md
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
