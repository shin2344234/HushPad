---
id: HP-58
title: 'F25: write the short human list for Hello and sign-in'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-06T05:26:20Z'
updated_date: '2026-12-06T14:10:07Z'
labels: []
milestone: m-0
dependencies:
  - HP-57
type: task
ordinal: 58000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
SCOPE "v1 is done when" line 1, D-011. These run on the release build.

Files: docs/manual-checks.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 docs/manual-checks.md has a short list of the checks that need real Windows Hello or a sign-in, run on the release build
- [ ] #2 Its results go to the same dated results file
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
1. Pick the checks that need real Hello or a sign-in from docs/manual-checks.md (about six steps, D-011).
2. Add a 'Human list' section there: run on the release build, one numbered step per check, each with its check id and what to see.
3. Say how to record results: append a dated by-hand section to docs/check-results.md in the same line format.
4. Point the existing sections' leftover Hello steps at the list.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Files: docs/manual-checks.md, docs/check-results.md
<!-- SECTION:NOTES:END -->
