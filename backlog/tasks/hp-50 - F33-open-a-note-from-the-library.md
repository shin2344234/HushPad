---
id: HP-50
title: 'F33: open a note from the library'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:18Z'
labels: []
milestone: m-0
dependencies:
  - HP-49
type: feature
ordinal: 50000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F33.

Files: new library panel module, src/window.rs, src/window/note_lock.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Given the panel is open, when a note is double-clicked or Enter is pressed on the selected one, then the note moves out into a tab, so only one copy exists
- [ ] #2 When the arrow keys are pressed, then the selection moves through the tree
- [ ] #3 When an opened note is moved back, then its old shelf and name are offered
- [ ] #4 Given a note has its own password, when it is opened from the library, then it asks for that password
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
