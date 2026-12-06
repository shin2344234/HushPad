---
id: HP-24
title: 'F31: keep undo history encrypted across a lock'
status: In Progress
assignee: []
created_date: '2026-12-06T05:26:10Z'
updated_date: '2026-12-06T14:48:09Z'
labels: []
milestone: m-0
dependencies:
  - HP-23
type: feature
ordinal: 24000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F31 (P9.2, P9.3), F16. The vault file format does not change.

Files: new editor module, src/window/session.rs (lock, unlock), src/vault.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Given tabs have undo history, when Hushpad locks, then it encrypts each tab's history under the vault key, keeps the ciphertext in memory and wipes the plaintext
- [ ] #2 Given edits were made before a lock, when Hushpad unlocks and Ctrl+Z is pressed in that tab, then those edits undo
- [ ] #3 When Hushpad quits, then the history is dropped, and the vault file format does not change
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Vault gets seal_blob/open_blob so the vault key stays private.
2. History serializes to bytes, seals to a Sealed value, and opens back; Document wraps both.
3. Tests: round trip, wrong key, plaintext gone, no file written. Wiring into lock/unlock waits for HP-32 (D-312).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Files: src/editor/undo.rs, src/editor/doc.rs, src/vault.rs
<!-- SECTION:NOTES:END -->
