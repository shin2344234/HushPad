---
id: HP-94
title: '[LATER] Exclude editor buffers from WER dumps'
status: In Progress
assignee: []
created_date: '2026-12-06T20:06:39Z'
updated_date: '2026-12-07T00:33:10Z'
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
- [ ] #1 Each editor Buffer allocation is registered with WerRegisterExcludedMemoryBlock when it is created or reallocated
- [ ] #2 A Buffer allocation is unregistered with WerUnregisterExcludedMemoryBlock before it is wiped and released, on grow, shrink and drop
- [ ] #3 A failed register call is ignored and never blocks editing
- [ ] #4 A test proves the registered block set matches the live allocations, with none left after drop
- [ ] #5 Cargo.toml gains only the Win32_System_ErrorReporting feature, and Seth's OK is in DECISIONS.md
- [ ] #6 cargo build and cargo test pass with no new warnings
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
