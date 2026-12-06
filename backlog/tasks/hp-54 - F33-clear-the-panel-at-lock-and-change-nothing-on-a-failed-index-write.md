---
id: HP-54
title: 'F33: clear the panel at lock, and change nothing on a failed index write'
status: Done
assignee: []
created_date: '2026-12-06T05:26:19Z'
updated_date: '2026-12-06T17:23:55Z'
labels: []
milestone: m-0
dependencies:
  - HP-49
type: feature
ordinal: 54000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F33 and its edge case (P4.6).

Files: new library panel module, src/window/session.rs (lock), src/vault.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given the panel is open, when Hushpad locks, then the panel closes and its names and search text are cleared from memory
- [x] #2 Given a library action whose index write fails, then nothing changes on screen and a message says "The library couldn't be saved: <reason>. Nothing was moved."
- [x] #3 Nothing about the library is readable on disk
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
Lock now closes the panel and wipes rows, search text, cut row and pending rename (State::wipe_names, called through library_panel::close from lock_with). Ctrl shortcuts now pass through the search box (D-028). locklib check 7 PASS covers a failed index write by holding index.nm, no names on disk, and the lock with a search typed.
<!-- SECTION:NOTES:END -->
