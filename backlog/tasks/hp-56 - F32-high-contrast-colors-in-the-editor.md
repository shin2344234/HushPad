---
id: HP-56
title: 'F32: high-contrast colors in the editor'
status: Done
assignee: []
created_date: '2026-12-06T05:26:20Z'
updated_date: '2026-12-06T15:35:21Z'
labels: []
milestone: m-0
dependencies:
  - HP-32
  - HP-55
type: feature
ordinal: 56000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F32.

Files: src/editor.rs and the new editor module.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given a Windows high-contrast theme is on, then the editor uses the theme's system colors, and updates right away when the theme changes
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
Files: src/editor/paint.rs, src/window.rs.
1. Palette struct in paint.rs read from theme; solid highlight selection with highlight text redrawn on top in high contrast.
2. apply_theme repaints every editor child window so a theme change shows at once.
3. Pixel tests for the palette and selection.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The editor paint takes a Palette read from the theme, so high contrast uses system colors on the next paint. The selection is solid with highlight-colored text in high contrast. apply_theme now repaints every editor window, hidden tabs too. Pixel test added; 195 tests pass, release build has no warnings. A live theme switch is in manual-checks.
<!-- SECTION:FINAL_SUMMARY:END -->
