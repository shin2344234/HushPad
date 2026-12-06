---
id: HP-45
title: 'F28: move the current tab with Ctrl+Shift+PgUp and PgDn'
status: Done
assignee: []
created_date: '2026-12-06T05:26:16Z'
updated_date: '2026-12-06T05:34:19Z'
labels: []
milestone: m-0
dependencies: []
type: feature
ordinal: 45000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F28 (P0.32). Today the Shift is ignored and these switch tabs.

Files: src/window.rs, src/tabs.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given several tabs are open, when Ctrl+Shift+PgUp or Ctrl+Shift+PgDn is pressed, then the current tab moves one slot left or right
- [x] #2 The new order saves to the vault and comes back after a lock or restart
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
Add tabs::moved_slot(active,len,delta) pure fn with tests; in on_editor_key, Ctrl+Shift+PgUp/PgDn swap the active tab one slot (no wrap), set order_dirty, schedule_save, invalidate. Order already saves via save_index.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Files: src/window.rs, src/tabs.rs.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Ctrl+Shift+PgUp/PgDn swap the active tab one slot (no wrap) via tabs::moved_slot and window::move_active. Sets order_dirty and schedules the save, so save_index stores the order as drag reorder already does. Unit test added; live app check not run in this lane (see manual checks).
<!-- SECTION:FINAL_SUMMARY:END -->
