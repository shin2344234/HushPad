---
id: HP-32
title: 'F31: replace RichEdit and stop loading Msftedit.dll'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:12Z'
updated_date: '2026-12-06T15:14:14Z'
labels: []
milestone: m-0
dependencies:
  - HP-15
  - HP-16
  - HP-17
  - HP-18
  - HP-19
  - HP-20
  - HP-21
  - HP-22
  - HP-23
  - HP-24
  - HP-25
  - HP-26
  - HP-27
  - HP-28
  - HP-29
  - HP-30
  - HP-31
  - HP-74
type: feature
ordinal: 32000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F31 (P0.11, D-012). The switch-over. Remove the RichEdit code it replaces.

Files: src/editor.rs, src/window.rs, src/main.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Given a note is open, then it is edited in a control Hushpad owns, and Msftedit.dll is not loaded in the process
- [ ] #2 cargo build --release and cargo test pass with no new warnings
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
Split (step 3): the new control has no WM_PAINT, so painting is HP-74 and goes first. After HP-74 this task swaps Editor over to the control and wires HP-67, HP-70, HP-72 and HP-73 leftovers as far as needed.
<!-- SECTION:NOTES:END -->
