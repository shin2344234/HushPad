---
id: HP-80
title: >-
  SR-1 (High): authenticate vault.json so a write to it cannot capture note
  passwords
status: To Do
assignee: []
created_date: '2026-12-06T19:28:51Z'
updated_date: '2026-12-06T19:38:18Z'
labels:
  - security
  - sr-high
milestone: m-0
dependencies: []
documentation:
  - docs/security/2026-12-06-v1.0.0-rc-review.md
priority: high
ordinal: 80000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The v1.0.0 security review (SR-1) showed vault.json is plain JSON that Hushpad trusts as read. One edit swaps the escrow public key, so every note password set afterwards escrows its key to the attacker, and the owner's recovery key stops opening those notes. The same edit turns off hide_from_capture, sets lock_after to Never and zeroes the recovery failure counter. The review's example run read a protected note with the attacker's key. D-014 says v1.0.0 is not tagged until this is fixed or accepted in DECISIONS.md. Where to keep the failure counter (accept the reset and change README line 61, or seal it with a key from the Hello copy) is a design choice to ask Seth about and record in DECISIONS.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Unlock refuses a vault whose escrow public key, settings or index_version were changed outside Hushpad, and tells the owner the vault was written to
- [ ] #2 new_note_lock takes the escrow public key only from data authenticated under the vault key
- [ ] #3 note_key_from_recovery derives the public key from the opened escrow secret and fails when it differs from the stored one
- [ ] #4 The recovery failure counter is either sealed against edits or README line 61 no longer says restarting cannot reset it, with the choice recorded in DECISIONS.md
- [ ] #5 Existing vaults from 1.0.0 candidates open and get the new header on first save, covered by a test
- [ ] #6 A test edits each vault.json field the review names and shows the edit is caught
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Seth chose to seal the recovery failure counter with a key from the Hello copy (D-030), so README line 61 stays. Ask Seth how the recovery screen should behave when Hello is unavailable and the counter cannot be checked.
<!-- SECTION:NOTES:END -->
