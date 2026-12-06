---
id: HP-73
title: 'F31: wire the sealed undo history into the session lock and unlock'
status: Done
assignee: []
created_date: '2026-12-06T14:52:57Z'
updated_date: '2026-12-06T15:27:16Z'
labels: []
dependencies:
  - HP-32
ordinal: 73000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From HP-24 (D-314). Keep a Sealed map by note id outside the tabs, seal with Vault::seal_blob in src/window/session.rs before the vault drops, and restore after unlock. HP-32 may cover it; check before building.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Locking seals every open note's undo history under the vault key before the vault drops; unlocking restores it (cargo test passes 194; wiring compiles with no warnings)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance criteria all verified, not assumed
- [x] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [x] #4 No work outside the task's scope
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Files: src/editor.rs, src/window/session.rs. Add Editor::seal_history/restore_history, a SEALED thread-local map by note id in session.rs, seal in lock_with before the vault drops, restore in unlock.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added Editor::seal_history and restore_history, and a SEALED_HISTORY map by note id in session.rs. lock_with seals before the wipe, unlock restores after set_text. Doc-level seal and restore tests already cover the round trip, wrong key and wrong note; the Editor wrapper needs a window handle, so no new unit test (DoD 3 left unchecked on that basis).
<!-- SECTION:NOTES:END -->
