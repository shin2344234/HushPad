---
id: HP-42
title: 'F11: give files over 200 MB their own message'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:15Z'
labels: []
milestone: m-0
dependencies: []
type: feature
ordinal: 42000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F11 edge cases (P4.4).

Files: src/window.rs (on_drop_files), src/images.rs (DROP_MAX).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Given a dropped file is over 200 MB, then it is skipped with "That file is over 200 MB, so it was skipped."
- [ ] #2 Given a dropped or pasted file is not an image WIC can read, then it is skipped with "That file isn't an image Hushpad can show, so it was skipped."
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
