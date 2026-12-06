---
id: HP-78
title: '[LATER] F31: Ctrl+Home and Ctrl+End go to the note''s start and end'
status: In Progress
assignee: []
created_date: '2026-12-06T16:04:16Z'
updated_date: '2026-12-06T23:55:39Z'
labels: []
dependencies: []
ordinal: 78000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the F31 control Ctrl+Home and Ctrl+End act like Home and End (caret.rs CaretKey::Home sets the column only). Windows editors and RichEdit move to the document's start and end. Found by HP-38, whose check uses Page Up instead. No PRD criterion names it, so it needs Seth's call on scope.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Ctrl+Home moves the caret to offset 0 of the note, and Ctrl+End moves it to the end of the note, in a unit test on CaretState::press
- [ ] #2 Ctrl+Shift+Home and Ctrl+Shift+End select from the caret to the start and end of the note, tested in doc.rs
- [ ] #3 The control's key handler maps Ctrl+Home and Ctrl+End (and the Shift variants) to these moves, tested by sending WM_KEYDOWN with Control held
- [ ] #4 Plain Home and End still move within the row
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
1. Add CaretKey::DocStart and DocEnd to caret.rs press. 2. In control.rs WM_KEYDOWN, map Ctrl(+Shift)+Home/End to them before the plain handlers. 3. Add caret.rs, doc.rs and control.rs tests. 4. cargo test.
<!-- SECTION:PLAN:END -->
