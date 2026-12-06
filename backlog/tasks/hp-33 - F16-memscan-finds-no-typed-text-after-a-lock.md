---
id: HP-33
title: 'F16: memscan finds no typed text after a lock'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:13Z'
labels: []
milestone: m-0
dependencies:
  - HP-32
type: task
ordinal: 33000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F16 (P0.10) and the same F31 criterion. Risk R-3.

Files: tools/memscan.ps1, src/window/session.rs (lock), src/editor.rs (wipe).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Given text was typed in a note, when Hushpad locks, then tools/memscan.ps1 finds no copy of the typed text anywhere in the process
- [ ] #2 Given notes are open, when Hushpad locks, then it drops every key, overwrites editor text and destroys the editors, keeping undo history as ciphertext only
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
