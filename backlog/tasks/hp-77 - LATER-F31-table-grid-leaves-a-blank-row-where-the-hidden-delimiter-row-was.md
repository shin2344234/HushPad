---
id: HP-77
title: '[LATER] F31: table grid leaves a blank row where the hidden delimiter row was'
status: To Do
assignee: []
created_date: '2026-12-06T15:35:41Z'
labels: []
dependencies: []
ordinal: 77000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by HP-34 (F6). In the debug sample the grid shows an empty row between the header row and the first body row. The |---| line is hidden but keeps its row height. Check against the old grid, which had no gap.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
