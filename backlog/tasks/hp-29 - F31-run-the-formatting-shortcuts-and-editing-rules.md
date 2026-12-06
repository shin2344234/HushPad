---
id: HP-29
title: 'F31: run the formatting shortcuts and editing rules'
status: In Progress
assignee: []
created_date: '2026-12-06T05:26:11Z'
updated_date: '2026-12-06T14:42:09Z'
labels: []
milestone: m-0
dependencies:
  - HP-26
type: feature
ordinal: 29000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F7 and F8 through F31.

Files: src/autoformat.rs, src/window.rs (autoformat_key, on_editor_key, run_autoformat, on_paste), new editor module.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every F7 criterion passes in the new control
- [ ] #2 Every F8 criterion passes in the new control
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
