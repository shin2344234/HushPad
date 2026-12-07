---
id: HP-94
title: '[LATER] Exclude editor buffers from WER dumps'
status: Done
assignee: []
created_date: '2026-12-06T20:06:39Z'
updated_date: '2026-12-07T00:35:46Z'
labels: []
dependencies: []
ordinal: 94000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From HP-88: call WerRegisterExcludedMemoryBlock for the editor text in src/editor/control.rs once HP-83 has merged. HP-88 met its criterion by the README route.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each editor Buffer allocation is registered with WerRegisterExcludedMemoryBlock when it is created or reallocated
- [x] #2 A Buffer allocation is unregistered with WerUnregisterExcludedMemoryBlock before it is wiped and released, on grow, shrink and drop
- [x] #3 A failed register call is ignored and never blocks editing
- [x] #4 A test proves the registered block set matches the live allocations, with none left after drop
- [x] #5 Cargo.toml gains only the Win32_System_ErrorReporting feature, and Seth's OK is in DECISIONS.md
- [x] #6 cargo build and cargo test pass with no new warnings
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
Buffer registers each allocation with WerRegisterExcludedMemoryBlock and unregisters it before wiping and freeing. Feature Win32_System_ErrorReporting added, D-403, README line 104 updated. 265 tests pass, builds clean.
<!-- SECTION:NOTES:END -->
