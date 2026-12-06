---
id: HP-9
title: 'F18: test recovery-key backoff and erase after N'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-06T05:26:06Z'
updated_date: '2026-12-06T05:28:38Z'
labels: []
milestone: m-0
dependencies: []
type: task
ordinal: 9000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F18, risk R-1, SCOPE "v1 is done when" (cargo test must cover both). Model on wrong_note_passwords_back_off_and_persist.

Files: src/vault.rs (note_failure, header counters, wipe), src/window/session.rs (wrong_recovery_key).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A unit test shows wrong recovery keys wait 1 s, then 2, 4 and so on up to 5 minutes, and the count survives a reload of the header
- [ ] #2 A unit test shows the right key resets the count
- [ ] #3 A unit test shows that with erase after N set, the Nth wrong recovery key in a row erases the vault
- [ ] #4 cargo test passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
