---
id: HP-47
title: 'F33: add the Move to library dialog'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:17Z'
labels: []
milestone: m-0
dependencies:
  - HP-46
type: feature
ordinal: 47000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F33.

Files: src/window.rs (tab_menu, close_tab), new library dialog module.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Given a tab, when it is right-clicked, then the menu offers Move to library..., which asks for a name and a shelf, then closes the tab without deleting the note
- [ ] #2 When the dialog opens, then the name is empty and must be filled in, and the shelf used last is selected, or the top of the library when none has been used
- [ ] #3 The dialog shows the shelf tree with a New shelf button that adds a shelf inside the selected one, ready to name
- [ ] #4 When OK is pressed with a name already used on the chosen shelf, compared without regard to case, then the dialog stays open with a message that the name is taken, and nothing is overwritten
- [ ] #5 Given one tab is open, when it is moved to the library, then one new empty note is left
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
