---
id: HP-91
title: 'SR-10 (Low): make the vault.json reads that come before the header check total'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-06T19:49:08Z'
updated_date: '2026-12-06T19:59:55Z'
labels:
  - security
  - sr-low
milestone: m-0
dependencies:
  - HP-80
documentation:
  - docs/security/2026-12-06-v1.0.0-rc-review-addendum.md
priority: medium
ordinal: 91000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The second review pass (SR-10) showed hand-made vault.json values crash Hushpad or block recovery. One non-ASCII character in a hex field panics unhex (src/vault.rs:333), and hello_challenge runs it at startup, so Hushpad crashes at every sign-in. Recovery KDF parameters of zero panic in Params::new, and huge ones make unlock run for days. failures.until set to the largest u64 refuses recovery for good. The HP-80 header MAC catches most edits, but the fields read before the MAC can be checked still need safe reads. A sync conflict that mangles one character causes the startup crash with no attacker.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 unhex rejects any string that is not all ASCII hex digits, and an edited hex field is reported as a damaged vault instead of a panic
- [x] #2 Recovery KDF parameters other than the exact values Hushpad writes, RECOVERY_KDF and the sample vault values, are refused as corrupt before Argon2 runs
- [x] #3 failures.until is capped at now plus 300 seconds when read
- [x] #4 Tests cover each hostile value the review lists: non-ASCII hex, m_kib 0, p 0, t at u32 max, and failures.until at u64 max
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
unhex now accepts only ASCII hex digits. recovery_kdf() refuses any recovery KDF settings except RECOVERY_KDF (and 64/1/1 in debug and test builds) before Argon2 runs, in open_with_recovery and note_key_from_recovery. recover() caps failures.until at now plus 300. Four new tests in src/vault.rs cover non-ASCII hex, m_kib 0, p 0, t u32::MAX and until u64::MAX. cargo test: 225 passed. Release build: no warnings. Files: src/vault.rs
<!-- SECTION:NOTES:END -->
