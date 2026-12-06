---
id: HP-92
title: >-
  SR-12 (Info): treat a vault folder without vault.json as damaged, not as a
  first run
status: In Progress
assignee: []
created_date: '2026-12-06T19:49:11Z'
updated_date: '2026-12-06T20:04:51Z'
labels:
  - security
  - sr-info
milestone: m-0
dependencies:
  - HP-80
documentation:
  - docs/security/2026-12-06-v1.0.0-rc-review-addendum.md
priority: medium
ordinal: 92000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The second review pass (SR-12) found that Hushpad decides it is a first run when vault.json is missing (src/window/session.rs:222), even when index.nm and the notes folder are there. Setup then runs Vault::create in the same folder and writes a new index.nm over the old one. The old notes stay on disk with no key that opens them, since the only copies of the old vault key were sealed in the missing vault.json, so the recovery key cannot help. A sync client that renames the file to "vault (1).json", an antivirus quarantine or a stray delete leaves the folder this way.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With index.nm or a non-empty notes folder and no vault.json, Hushpad says the vault is damaged and does not offer setup in that folder
- [ ] #2 Setup never writes over an existing index.nm
- [ ] #3 Hushpad keeps a second copy of vault.json, written after every successful unlock, and a test shows a vault opens from it when vault.json is gone
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
