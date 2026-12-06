---
id: HP-89
title: 'SR-9 (Info): settings wording for erase, undo seal note and dependency refresh'
status: In Progress
assignee: []
created_date: '2026-12-06T19:29:23Z'
updated_date: '2026-12-06T20:07:28Z'
labels:
  - security
  - sr-info
  - docs
milestone: m-0
dependencies: []
documentation:
  - docs/security/2026-12-06-v1.0.0-rc-review.md
priority: low
ordinal: 89000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The review (SR-9 items 1, 4 and 6) found small gaps between code and docs. The erase-after-wrong-keys setting uses remove_dir_all, which deletes rather than erases on an SSD. Undo history of a password note is sealed under the vault key, not the note key, while locked. curve25519-dalek 4.1.3 and pulldown-cmark 0.13.4 carry advisories that do not apply to Hushpad but keep an audit from coming back clean.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The settings text for the wrong-keys option says the vault folder is deleted, not erased
- [ ] #2 ARCHITECTURE.md says locked undo history of a password note is sealed under the vault key and dropped at the next unlock
- [ ] #3 curve25519-dalek and pulldown-cmark are on versions without the listed advisories, or the reason to wait is recorded in DECISIONS.md
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
