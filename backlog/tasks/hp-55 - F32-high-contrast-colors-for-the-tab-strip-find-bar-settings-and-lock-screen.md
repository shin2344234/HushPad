---
id: HP-55
title: >-
  F32: high-contrast colors for the tab strip, find bar, settings and lock
  screen
status: To Do
assignee: []
created_date: '2026-12-06T05:26:19Z'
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
- [ ] #1 Given a Windows high-contrast theme is on, when Hushpad draws, then the tab strip, find bar, settings page and lock screen use the theme's system colors
- [ ] #2 Given Hushpad is running, when high contrast is turned on or off, then Hushpad updates right away, without a restart
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
