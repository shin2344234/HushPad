---
id: HP-101
title: 'F31: AnalyzeBidi so mixed-direction lines order their runs visually'
status: To Do
assignee: []
created_date: '2026-12-07T00:38:17Z'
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
