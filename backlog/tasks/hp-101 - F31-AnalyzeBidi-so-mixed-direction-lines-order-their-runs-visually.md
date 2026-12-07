---
id: HP-101
title: 'F31: AnalyzeBidi so mixed-direction lines order their runs visually'
status: In Progress
assignee: []
created_date: '2026-12-07T00:38:17Z'
updated_date: '2026-12-07T00:39:32Z'
labels: []
milestone: m-0
dependencies: []
priority: low
ordinal: 101000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From HP-64 (Seth approved [LATER] work on 6 December 2026). HP-64 shapes each script run with AnalyzeScript, but a line that mixes left-to-right and right-to-left text still draws its runs in typed order. Call IDWriteTextAnalyzer::AnalyzeBidi in src/editor/render.rs alongside AnalyzeScript and reorder runs by bidi level for drawing.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A line with English then Hebrew then English draws the runs in visual order, covered by a unit test on the run order
- [ ] #2 Pure left-to-right lines shape and draw exactly as before
- [ ] #3 No copy of note text stays in the analysis callback after the call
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
Add AnalyzeBidi per line (only when the line holds bidi-relevant units), split script pieces at bidi level changes, shape odd levels right to left, record each piece's glyph range and level, then reorder pieces by UAX 9 rule L2 before the line is returned. Tests: visual_order permutation, Hebrew-number-Hebrew line, LTR line unchanged.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Files: src/editor/render.rs
<!-- SECTION:NOTES:END -->
