---
id: HP-57
title: 'F25: script the manual checks with a dated results file'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:20Z'
labels: []
milestone: m-0
dependencies: []
type: task
ordinal: 57000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
SCOPE "v1 is done when" line 1, D-011, risk R-2. Scripted checks run on a debug build.

Files: docs/manual-checks.md, tools/ (new script), a results file.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each check in docs/manual-checks.md that does not need real Hello or a sign-in has a script
- [ ] #2 Every run writes dated pass or fail lines to a results file
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
