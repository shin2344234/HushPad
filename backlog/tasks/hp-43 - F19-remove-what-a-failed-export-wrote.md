---
id: HP-43
title: 'F19: remove what a failed export wrote'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:16Z'
labels: []
milestone: m-0
dependencies: []
type: feature
ordinal: 43000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F19 edge cases (P4.3).

Files: src/window/export.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Given any write fails partway, then Hushpad deletes the image files and images folder this export created and shows "The note couldn't be exported: <reason>. Nothing was left behind."
- [ ] #2 A test covers a failure partway through
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
