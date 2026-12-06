---
id: HP-78
title: '[LATER] F31: Ctrl+Home and Ctrl+End go to the note''s start and end'
status: To Do
assignee: []
created_date: '2026-12-06T16:04:16Z'
labels: []
dependencies: []
ordinal: 78000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the F31 control Ctrl+Home and Ctrl+End act like Home and End (caret.rs CaretKey::Home sets the column only). Windows editors and RichEdit move to the document's start and end. Found by HP-38, whose check uses Page Up instead. No PRD criterion names it, so it needs Seth's call on scope.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
