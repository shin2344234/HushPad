---
id: HP-99
title: 'F31: scroll steps follow row heights'
status: To Do
assignee: []
created_date: '2026-12-07T00:10:40Z'
labels: []
milestone: m-0
dependencies: []
priority: low
ordinal: 99000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From HP-98 (Seth approved [LATER] work on 6 December 2026). HP-98 gave rows their own heights, but the wheel and scroll bar page units in src/editor/control.rs still assume the body line height, so taller heading rows (HP-68) scroll by the wrong amount.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A wheel notch and a scroll bar line step move by one row's real height, taller rows included
- [ ] #2 Page Up and Page Down and the scroll bar page step move by the visible height and land on a row top
- [ ] #3 Unit tests with one taller row cover the line and page steps
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
