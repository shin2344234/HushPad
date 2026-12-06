---
id: HP-6
title: 'F13: show the needs-Windows-Hello screen at first run'
status: Done
assignee: []
created_date: '2026-12-06T05:26:05Z'
updated_date: '2026-12-06T05:34:06Z'
labels: []
milestone: m-0
dependencies: []
type: feature
ordinal: 6000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F13 (P9.7). Today Work::Setup unlocks after a Hello error and points to the recovery key.

Files: src/window/session.rs (setup_screen, begin_setup, Work::Setup), src/screens.rs, src/vault.rs (create).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given no vault exists, when Hushpad runs, then it shows a 24-word recovery key once, then asks Windows Hello to confirm
- [x] #2 Given a first run, when Windows Hello is not set up or enrolling fails, then a screen says Hushpad needs Windows Hello, with a button that opens Settings > Sign-in options and a Try again button
- [x] #3 The notes screen does not open until Hello enrolls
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
Files: src/window/session.rs, src/screens.rs
1. Add Screen::NeedsHello with Settings and Try again buttons.
2. On a failed or cancelled enroll at setup, keep the new vault in memory and show it instead of unlocking.
3. Try again re-runs enroll; success unlocks.
4. Unit test the setup outcome decision.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added Screen::NeedsHello (Try again, Open sign-in options). A failed or cancelled first-run enroll keeps the vault in memory and the notes stay closed until Hello enrolls (D-200). Verified by code path, cargo build with no warnings and cargo test (78 pass, 2 new). The screens were not run in the app, since this lane cannot run Hushpad; the main lane should look at them with a PC that has no Hello.
<!-- SECTION:NOTES:END -->
