---
id: HP-81
title: 'SR-2 (Medium): wipe the recovery phrase and passwords from EDIT controls'
status: Done
assignee: []
created_date: '2026-12-06T19:28:53Z'
updated_date: '2026-12-06T20:51:38Z'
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
- [x] #1 After unlock and after locking again, memscan finds no UTF-16 or UTF-8 copy of the typed recovery phrase
- [x] #2 After a note password is entered and the note is locked, memscan finds no copy of that password
- [x] #3 tools\memscan.ps1 checks the recovery phrase and a note password as well as note text
- [x] #4 The README memory section says what the scan covers and what it does not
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
Before: memscan -Recovery found the whole phrase once after unlock and, after the next lock, a 20-word prefix, two 12-word prefixes and about 20 four-word prefixes (utf16, private). Zeroing the EDIT buffer, presizing it and emptying undo each character reduced but did not remove them, and results varied per run. Fix (D-032): the recovery field is now a single-line ES_PASSWORD field, like the note password fields. After: 3 runs of memscan -Recovery -Type found no copy of the phrase or any prefix typed, after unlock, or after lock. Note passwords: memscan -Password <text> counts stay flat (2 utf8 copies, both in the launch environment of the test run, the same before typing, after unlock and after lock). checks.ps1 passwords all PASS. checks.ps1 recovery fails (vault.json missing in the copied sample vault) on the unchanged start commit too, so it is not from this task. cargo test 235 pass, debug and release builds have no warnings.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The recovery key field is now a single-line password-style field (D-032), which removed every typed-phrase copy memscan found; the 24 words show as dots. memscan.ps1 gained -Recovery and -Password <text> and the README memory section says what the scan covers and skips. The debug sample reads NM_SAMPLE_PW for the sample note password. Risk: hidden words are harder to check while typing; the unknown-word error still names the word by number.
<!-- SECTION:FINAL_SUMMARY:END -->
