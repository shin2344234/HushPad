---
id: HP-45
title: 'F28: move the current tab with Ctrl+Shift+PgUp and PgDn'
status: In Progress
assignee: []
created_date: '2026-12-06T05:26:16Z'
updated_date: '2026-12-06T05:33:13Z'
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
- [ ] #1 Given several tabs are open, when Ctrl+Shift+PgUp or Ctrl+Shift+PgDn is pressed, then the current tab moves one slot left or right
- [ ] #2 The new order saves to the vault and comes back after a lock or restart
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Add tabs::moved_slot(active,len,delta) pure fn with tests; in on_editor_key, Ctrl+Shift+PgUp/PgDn swap the active tab one slot (no wrap), set order_dirty, schedule_save, invalidate. Order already saves via save_index.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Files: src/window.rs, src/tabs.rs.
<!-- SECTION:NOTES:END -->
