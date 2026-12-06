---
id: HP-55
title: >-
  F32: high-contrast colors for the tab strip, find bar, settings and lock
  screen
status: Done
assignee:
  - '@claude'
created_date: '2026-12-06T05:26:19Z'
updated_date: '2026-12-06T14:27:36Z'
labels: []
milestone: m-0
dependencies: []
type: feature
ordinal: 55000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F32 (P0.20, P0.50).

Files: src/tabs.rs, src/screens.rs, src/window/settings.rs, src/window.rs (paint, WM_SETTINGCHANGE).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given a Windows high-contrast theme is on, when Hushpad draws, then the tab strip, find bar, settings page and lock screen use the theme's system colors
- [x] #2 Given Hushpad is running, when high contrast is turned on or off, then Hushpad updates right away, without a restart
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
1. New src/theme.rs: reads SPI_GETHIGHCONTRAST, returns palette colors (system colors when on, current colors when off).
2. Route tabs.rs, screens.rs (settings, lock screen), find bar and find-all in window.rs, session.rs save bar through it. Editor and grid stay for HP-56.
3. Handle WM_SETTINGCHANGE, WM_SYSCOLORCHANGE, WM_THEMECHANGED in window.rs: re-read, rebuild brushes, DWM border, repaint.
4. Unit test the palette, build, run the debug app.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Files: src/theme.rs, src/main.rs, src/tabs.rs, src/screens.rs, src/window.rs, src/window/find_all.rs, src/window/session.rs
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added src/theme.rs, which reads SPI_GETHIGHCONTRAST and returns system colors when high contrast is on. Tab strip, settings page, lock screen, find bar, find-all and the save bar use it. window.rs rebuilds brushes and the DWM border on WM_SETTINGCHANGE, WM_SYSCOLORCHANGE and WM_THEMECHANGED, so it updates live. Verified on the debug app by switching High Contrast Black on and off. The editor area stays dark until HP-56.
<!-- SECTION:FINAL_SUMMARY:END -->
