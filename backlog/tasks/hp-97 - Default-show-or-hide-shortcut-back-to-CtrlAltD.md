---
id: HP-97
title: Default show-or-hide shortcut back to Ctrl+Alt+D
status: Done
assignee: []
created_date: '2026-12-06T23:52:52Z'
updated_date: '2026-12-06T23:56:22Z'
labels: []
milestone: m-0
dependencies: []
priority: medium
ordinal: 97000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seth asked on 6 December 2026 for the default show-or-hide shortcut to be Ctrl+Alt+D, the shortcut he picked when he first made the app. The code default is Ctrl+Alt+N in src/vault.rs (Hotkey::default) and it appears in the taken-shortcut message in src/window.rs, comments in src/tray.rs and src/window/settings.rs, README.md, docs/PRD.md and SCOPE.md. A vault that already saved a shortcut keeps it; only the default changes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A new vault (debug build, fresh Hushpad.Debug folder) registers Ctrl+Alt+D and pressing it shows and hides Hushpad
- [x] #2 The taken-shortcut warning, comments, README.md, docs/PRD.md and SCOPE.md say Ctrl+Alt+D, and no Ctrl+Alt+N is left in src or docs except history
- [x] #3 A vault that saved Ctrl+Alt+N still registers Ctrl+Alt+N, covered by a unit test
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance criteria all verified, not assumed
- [x] #2 Builds and runs without new warnings
- [x] #3 Tests added or updated for changed behavior
- [x] #4 No work outside the task's scope
<!-- DOD:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Default show-or-hide shortcut is Ctrl+Alt+D (vault.rs, window.rs warning, comments, README, PRD, SCOPE, inventory). Two unit tests: default is Ctrl+Alt+D, and a saved Ctrl+Alt+N still wins. Debug build toggled by real Ctrl+Alt+D presses.
<!-- SECTION:FINAL_SUMMARY:END -->
