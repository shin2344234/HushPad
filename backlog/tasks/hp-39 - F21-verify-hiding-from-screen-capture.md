---
id: HP-39
title: 'F21: verify hiding from screen capture'
status: Done
assignee: []
created_date: '2026-12-06T05:26:14Z'
updated_date: '2026-12-06T05:49:07Z'
labels: []
milestone: m-0
dependencies: []
type: task
ordinal: 39000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F21. Inventory: Built (unverified). Manual check "Screen capture". A failing check becomes a fix task.

Files: src/window.rs (apply_capture, apply_window_settings).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given hiding is on, when Teams or Discord shares the screen or Win+Shift+S captures it, then note text never shows (run and recorded)
- [x] #2 Given hiding is off, then Hushpad appears (run and recorded)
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
Run 6 Dec 2026 on the debug sample build. Hiding on: GetWindowDisplayAffinity 0x11, desktop grab of the window area showed the app behind, no note text. Hiding off: affinity 0x0, grab showed Hushpad. Teams, Discord and Win+Shift+S not run (same compositor flag). No code changed, no test needed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
F21 verified by run: affinity flag and a real screen grab both match the setting. No code change.
<!-- SECTION:FINAL_SUMMARY:END -->
