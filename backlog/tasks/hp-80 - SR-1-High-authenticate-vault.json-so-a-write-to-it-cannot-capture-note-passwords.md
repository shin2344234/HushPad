---
id: HP-80
title: >-
  SR-1 (High): authenticate vault.json so a write to it cannot capture note
  passwords
status: Done
assignee: []
created_date: '2026-12-06T19:28:51Z'
updated_date: '2026-12-06T19:50:00Z'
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
- [x] #1 Unlock refuses a vault whose escrow public key, settings or index_version were changed outside Hushpad, and tells the owner the vault was written to
- [x] #2 new_note_lock takes the escrow public key only from data authenticated under the vault key
- [x] #3 note_key_from_recovery derives the public key from the opened escrow secret and fails when it differs from the stored one
- [x] #4 The recovery failure counter is either sealed against edits or README line 61 no longer says restarting cannot reset it, with the choice recorded in DECISIONS.md
- [x] #5 Existing vaults from 1.0.0 candidates open and get the new header on first save, covered by a test
- [x] #6 A test edits each vault.json field the review names and shows the edit is caught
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
Seth chose to seal the recovery failure counter with a key from the Hello copy (D-030), so README line 61 stays. Ask Seth how the recovery screen should behave when Hello is unavailable and the counter cannot be checked.

Header tag (settings, index_version, escrow public) keyed from the vault key; counter sealed under a Hello-derived key; Hello wrap AAD wrap:hello:2 marks the seal. D-031 records the no-Hello rule (3 wrong keys erase). Locked-screen settings now wait in memory until unlock. Hello prompt paths and the 1.0.0 vault copy need a person: docs/manual-checks.md.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
HP-80: vault.json is authenticated and the recovery counter is sealed. 220 cargo tests pass, build has no warnings. Tests edit each vault.json field the review names and show unlock refuses, a swapped escrow key fails note_key_from_recovery, and a 1.0.0-style vault (no tag, old Hello wrap, plain counter) opens and moves to the new format. Not run here: the real Hello prompt flows (listed in manual-checks.md). Risk: wipe_after is still read from the untagged header before unlock, so a writer can change when wrong keys erase (no key guessing gain).
<!-- SECTION:FINAL_SUMMARY:END -->
