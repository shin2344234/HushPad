---
id: HP-23
title: 'F31: per-tab undo and redo, grouped by word'
status: In Progress
assignee: []
created_date: '2026-12-06T05:26:10Z'
updated_date: '2026-12-06T14:12:54Z'
labels: []
milestone: m-0
dependencies:
  - HP-14
type: feature
ordinal: 23000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F31 undo (P9.2).

Files: new editor module.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Given edits were made in a tab, then that tab has its own undo history of about 100 steps, with typing grouped by word
- [ ] #2 When Ctrl+Z is pressed, then the last step undoes, and when Ctrl+Y is pressed, then it redoes
- [ ] #3 Undo history buffers are overwritten before they are freed
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
