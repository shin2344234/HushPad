---
id: HP-26
title: 'F31: render block markdown, and show the caret line raw'
status: Done
assignee: []
created_date: '2026-12-06T05:26:11Z'
updated_date: '2026-12-06T14:22:38Z'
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
- [x] #1 Given a note is open in the new control, when headings, lists, tasks, quotes or fenced code are typed, then they render while typing, with their markers hidden or dimmed
- [x] #2 Given the caret is on a line, then that line shows its raw markdown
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
Block syntax flags in src/editor/inline.rs: bold headings, italic quotes, dim bullets, rules and fences, code face for fenced blocks, struck done tasks. Tests in inline.rs and doc.rs. D-309.
<!-- SECTION:NOTES:END -->
