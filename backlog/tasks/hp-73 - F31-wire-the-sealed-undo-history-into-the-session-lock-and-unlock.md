---
id: HP-73
title: 'F31: wire the sealed undo history into the session lock and unlock'
status: In Progress
assignee: []
created_date: '2026-12-06T14:52:57Z'
updated_date: '2026-12-06T15:24:40Z'
labels: []
dependencies:
  - HP-32
ordinal: 73000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From HP-24 (D-314). Keep a Sealed map by note id outside the tabs, seal with Vault::seal_blob in src/window/session.rs before the vault drops, and restore after unlock. HP-32 may cover it; check before building.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Files: src/editor.rs, src/window/session.rs. Add Editor::seal_history/restore_history, a SEALED thread-local map by note id in session.rs, seal in lock_with before the vault drops, restore in unlock.
<!-- SECTION:PLAN:END -->
