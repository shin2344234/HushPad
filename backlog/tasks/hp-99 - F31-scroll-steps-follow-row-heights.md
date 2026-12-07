---
id: HP-99
title: 'F31: scroll steps follow row heights'
status: Done
assignee: []
created_date: '2026-12-07T00:10:40Z'
updated_date: '2026-12-07T00:18:49Z'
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
- [x] #1 A wheel notch and a scroll bar line step move by one row's real height, taller rows included
- [x] #2 Page Up and Page Down and the scroll bar page step move by the visible height and land on a row top
- [x] #3 Unit tests with one taller row cover the line and page steps
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance criteria all verified, not assumed
- [x] #2 Builds and runs without new warnings
- [x] #3 Tests added or updated for changed behavior
- [x] #4 No work outside the task's scope
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Add Document::step_down/up (row-aligned wheel/line steps) and page_rows via tops; Scroll::wheel takes a row step fn; control.rs Page keys use visible rows from tops.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Scroll::wheel now takes the row tops table: a notch moves whole rows from the top row, and a cut off top row counts as the first step up. Scroll::page lands on a row top within the view height. Document::page_rows counts rows that fit from the caret row, used by PageUp/PageDown and Shift+Page keys. The editor has no vertical scroll bar (only the horizontal one, in pixels), so no bar step changed. Tests in scroll.rs and doc.rs; 261 pass, release build has no warnings.
<!-- SECTION:NOTES:END -->
