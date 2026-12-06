---
id: HP-82
title: >-
  SR-3 (Low): say in the README that any program running as the user can ask
  Hello for the vault key
status: Done
assignee: []
created_date: '2026-12-06T19:28:56Z'
updated_date: '2026-12-06T19:59:13Z'
labels:
  - security
  - sr-low
  - docs
milestone: m-0
dependencies: []
documentation:
  - docs/security/2026-12-06-v1.0.0-rc-review.md
priority: low
ordinal: 82000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The review (SR-3) opened the "Hushpad.Debug.Vault" key from a separate process with no prompt. KeyCredentialManager keys of an unpackaged app belong to the Windows user, so one approved Hello prompt gives any same-user program the vault key, even while Hushpad is locked or closed. README lines 73 and 78 do not cover this. The API cannot restrict the key to one unpackaged app, so the fix is documentation.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The README limits section says a program running as the user can request the vault key through a Hello prompt at any time
- [x] #2 The README tells users to decline a Hello prompt they did not expect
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
README threat model gains a limit: same-user programs can request the Hello vault key; decline unexpected prompts.
<!-- SECTION:NOTES:END -->
