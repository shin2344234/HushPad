---
id: HP-47
title: 'F33: add the Move to library dialog'
status: Done
assignee: []
created_date: '2026-12-06T05:26:17Z'
updated_date: '2026-12-06T16:17:12Z'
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
- [x] #1 Given a tab, when it is right-clicked, then the menu offers Move to library..., which asks for a name and a shelf, then closes the tab without deleting the note
- [x] #2 When the dialog opens, then the name is empty and must be filled in, and the shelf used last is selected, or the top of the library when none has been used
- [x] #3 The dialog shows the shelf tree with a New shelf button that adds a shelf inside the selected one, ready to name
- [x] #4 When OK is pressed with a name already used on the chosen shelf, compared without regard to case, then the dialog stays open with a message that the name is taken, and nothing is overwritten
- [x] #5 Given one tab is open, when it is moved to the library, then one new empty note is left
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
Files: src/window.rs, src/window/library_dialog.rs, src/vault.rs, tools/checks.ps1. Added the Move to library dialog (a modal window with name field, shelf tree, New shelf, message line) and the tab menu entry. Shelves made in the dialog are written only at OK, on the chosen path. window.rs move_to_library moves the tab with one Vault::move_to_library call; take_tab is shared with Delete. Verified live by tools/checks.ps1 -Only library, 14 PASS (AC1 to AC5). A bug found on the way: the tree label editor has control id 1, so its EN_CHANGE looked like OK; fixed by ignoring commands with a notification code. 4 unit tests cover name_taken and tree_order. See D-021.
<!-- SECTION:NOTES:END -->
