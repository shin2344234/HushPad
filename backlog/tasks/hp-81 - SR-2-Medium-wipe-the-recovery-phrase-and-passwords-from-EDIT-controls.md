---
id: HP-81
title: 'SR-2 (Medium): wipe the recovery phrase and passwords from EDIT controls'
status: In Progress
assignee: []
created_date: '2026-12-06T19:28:53Z'
updated_date: '2026-12-06T20:12:39Z'
labels:
  - security
  - sr-medium
milestone: m-0
dependencies: []
documentation:
  - docs/security/2026-12-06-v1.0.0-rc-review.md
priority: medium
ordinal: 81000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The review (SR-2) scanned the debug build after typing the sample recovery phrase. 57 UTF-16 copies stayed in private memory after unlock and after locking again, all in the EDIT control and the user32 heap. SetWindowTextW("") frees those buffers without overwriting them. The recovery phrase is the permanent master key, and the README tells users that locking protects them from a memory reader. The note password fields, find box, library search and Move to library dialog use the same kind of control and were not measured.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After unlock and after locking again, memscan finds no UTF-16 or UTF-8 copy of the typed recovery phrase
- [ ] #2 After a note password is entered and the note is locked, memscan finds no copy of that password
- [ ] #3 tools\memscan.ps1 checks the recovery phrase and a note password as well as note text
- [ ] #4 The README memory section says what the scan covers and what it does not
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
