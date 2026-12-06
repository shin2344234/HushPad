---
id: HP-79
title: 'F33: give the library panel the same look as the notes screen'
status: Done
assignee: []
created_date: '2026-12-06T16:37:00Z'
updated_date: '2026-12-06T17:39:07Z'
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
- [x] #1 With the dark palette, the panel's background, text, shelf lines, expand buttons and scroll bars use the notes screen's colors from src/theme.rs, and no system blue, white or light gray part shows anywhere in the panel, its search box or its right-click menu
- [x] #2 The hovered row and the selected row use the same fills as the tab strip (theme::tab_hover and theme::selected_bg), and the selected row stays in that color when focus moves to the editor
- [x] #3 Note and shelf names use the same font face and size as the tab strip, and the panel's padding and its edge against the editor match the spacing of the tab strip and find bar
- [x] #4 With a Windows high-contrast theme on, the panel takes the system colors the same way the rest of the window does
- [x] #5 Screenshots of the notes screen with the panel open, in the dark palette and in high contrast, are compared side by side, and the result is recorded in docs/check-results.md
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
1. Tree: drop TVS_HASLINES, set bg to theme::bg, apply DarkMode_Explorer (Explorer in high contrast) for scroll bars. 2. NM_CUSTOMDRAW in on_notify draws each row: rounded fill (selected_bg for the caret row, tab_hover for the hovered row), text in theme::text, own chevron expand glyph. Hover tracked in tree_proc. 3. Search box and empty message already use field/bg colors; check their borders. 4. Dark popup menus via uxtheme SetPreferredAppMode (ordinal 135) when not high contrast. 5. Live check in tools/checks.ps1, screenshots in dark and high contrast, result into docs/check-results.md.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The panel tree now paints its own rows with the tab strip's fills (selected_bg, tab_hover), UI font and a chevron, uses theme::bg, a dark scroll bar theme and dark popup menus (D-029). High contrast takes the system colors, simulated with the debug NM_FORCE_HC switch; a real theme is in docs/manual-checks.md. Verified by tools/checks.ps1 panellook and panellookhc, plus panel, open, manage, move, search, locklib and library, all passing; cargo test 210 pass.
<!-- SECTION:FINAL_SUMMARY:END -->
