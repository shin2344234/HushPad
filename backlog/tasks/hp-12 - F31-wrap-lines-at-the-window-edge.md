---
id: HP-12
title: 'F31: wrap lines at the window edge'
status: In Progress
assignee: []
created_date: '2026-12-06T05:26:07Z'
updated_date: '2026-12-06T05:53:51Z'
labels: []
milestone: m-0
dependencies:
  - HP-11
type: feature
ordinal: 12000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F31 wrap (P9.6).

Files: new editor module.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Given wrap is on, which is the default, then lines wrap at the window edge, and rewrap when the window resizes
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
Add per-glyph blank flags to ShapedLine, a wrap function that splits a shaped line at blanks (or mid-word when one word is wider than the width), and shape_wrapped(text, width). Tests: wrapping at width, rewrap when width changes.
<!-- SECTION:PLAN:END -->
