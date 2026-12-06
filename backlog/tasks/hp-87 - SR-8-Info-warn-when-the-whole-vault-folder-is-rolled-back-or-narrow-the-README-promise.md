---
id: HP-87
title: >-
  SR-8 (Info): warn when the whole vault folder is rolled back, or narrow the
  README promise
status: Done
assignee: []
created_date: '2026-12-06T19:29:18Z'
updated_date: '2026-12-06T21:57:55Z'
labels:
  - security
  - sr-info
milestone: m-0
dependencies:
  - HP-80
documentation:
  - docs/security/2026-12-06-v1.0.0-rc-review.md
priority: low
ordinal: 87000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The review (SR-8) found the rollback check compares index.nm with index_version in vault.json, both from the same folder, so restoring the whole folder from an older backup brings no warning. README line 55 promises a warning when an older copy of a file is restored, which holds per note file only. The review suggests keeping the highest index_version outside the vault folder, for example in HKCU, once SR-1 authenticates the header. Which way to go is Seth's call.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Either restoring an older copy of the whole vault folder shows a warning, or README line 55 says the warning covers single files only
- [x] #2 The choice is recorded in DECISIONS.md
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance criteria all verified, not assumed
- [x] #2 Builds and runs without new warnings
- [x] #3 Tests added or updated for changed behavior
- [x] #4 No work outside the task's scope
<!-- DOD:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added a registry high-water mark (HKCU Software\Hushpad, debug uses Hushpad.Debug) per vault; whole-folder restore now warns once, missing value warns nothing, never blocks. D-033, README line 55 and manual checks updated. 239 tests pass.
<!-- SECTION:FINAL_SUMMARY:END -->
