---
id: HP-9
title: 'F18: test recovery-key backoff and erase after N'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-06T05:26:06Z'
updated_date: '2026-12-06T05:31:13Z'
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
- [x] #1 A unit test shows wrong recovery keys wait 1 s, then 2, 4 and so on up to 5 minutes, and the count survives a reload of the header
- [x] #2 A unit test shows the right key resets the count
- [x] #3 A unit test shows that with erase after N set, the Nth wrong recovery key in a row erases the vault
- [x] #4 cargo test passes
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
Moved the recovery-key failure logic into vault::recovery_failed and Vault::reset_recovery_failures so tests reach it; session.rs calls them. Added three tests. cargo test: 76 passed, no warnings.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
F18 recovery-key backoff, reset and erase-after-N are now covered by unit tests in src/vault.rs. cargo test passes with no warnings.
<!-- SECTION:FINAL_SUMMARY:END -->
