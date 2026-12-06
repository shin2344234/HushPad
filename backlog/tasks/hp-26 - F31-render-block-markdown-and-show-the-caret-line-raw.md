---
id: HP-26
title: 'F31: render block markdown, and show the caret line raw'
status: In Progress
assignee: []
created_date: '2026-12-06T05:26:11Z'
updated_date: '2026-12-06T14:22:27Z'
labels: []
milestone: m-0
dependencies:
  - HP-25
type: feature
ordinal: 26000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F6 through F31 (P0.12).

Files: src/markdown.rs, new editor module.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Given a note is open in the new control, when headings, lists, tasks, quotes or fenced code are typed, then they render while typing, with their markers hidden or dimmed
- [ ] #2 Given the caret is on a line, then that line shows its raw markdown
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
