---
id: HP-7
title: 'F12: show the not-saved bar and retry saves every 5 s'
status: Done
assignee: []
created_date: '2026-12-06T05:26:05Z'
updated_date: '2026-12-06T05:46:50Z'
labels: []
milestone: m-0
dependencies: []
type: feature
ordinal: 7000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F12 edge cases (P4.1).

Files: src/window/session.rs (save_all, report_save_error), src/window.rs (schedule_save), src/vault.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given a save fails, then a red bar in the window says the notes aren't saved yet
- [x] #2 Given a save is failing, then Hushpad retries every 5 s, and a save that succeeds removes the bar
- [x] #3 A test covers the retry and the bar clearing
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
Code brought from worktree vault-a7fdf1 into main. Ran the debug sample build with writes denied on the vault folder: the red bar (pixel 180,50,50 at the bottom edge) showed within 2 s, stayed, and cleared by itself within 6 s of restoring access. Unit test and 91 tests pass, no warnings.
<!-- SECTION:NOTES:END -->
