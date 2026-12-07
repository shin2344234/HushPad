---
id: HP-64
title: >-
  [LATER] F31: add AnalyzeScript to the renderer for mixed and right-to-left
  scripts
status: Done
assignee: []
created_date: '2026-12-06T06:27:55Z'
updated_date: '2026-12-07T00:32:07Z'
labels: []
dependencies: []
ordinal: 64000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From HP-11, D-301. Needs Seth's OK to add the windows-core crate (CLAUDE.md, P9.14).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Shaping calls IDWriteTextAnalyzer::AnalyzeScript through an IDWriteTextAnalysisSource and Sink implemented with windows-core, and each script run goes to GetGlyphs and GetGlyphPlacements with its own DWRITE_SCRIPT_ANALYSIS
- [x] #2 A line that mixes Latin and Hebrew or Arabic shapes into one glyph row per script run, with right-to-left runs shaped as right-to-left, and a unit test shows it
- [x] #3 Latin-only lines shape exactly as before (existing render tests pass unchanged)
- [x] #4 The callback objects hold no copy of the note text: the source borrows the UTF-16 buffer that is zeroed after the call, and the sink stores only script ids and positions
- [x] #5 Cargo.toml gains only windows-core 0.62 (already in Cargo.lock), the OK is recorded in DECISIONS.md, cargo test and cargo build --release pass without new warnings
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
1. Add windows-core to Cargo.toml. 2. Add a Source and Sink with #[implement] in render.rs. 3. In shape_run, call AnalyzeScript on the UTF-16 buffer, then shape each script run with its own analysis and direction. 4. Test Latin plus Hebrew plus Arabic. 5. Record decision and cleanup.
<!-- SECTION:PLAN:END -->

## Comments

<!-- COMMENTS:BEGIN -->
created: 2026-12-06T13:12:50Z

---

Seth approved windows-core on 2026-12-06 (D-305). The task is unblocked.

---
<!-- COMMENTS:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
AnalyzeScript now runs in the F31 renderer through windows-core callback objects. Each script run shapes with its own analysis, right-to-left runs come out in visual order. New test covers Hebrew, Arabic and mixed lines. D-405 records the limits.
<!-- SECTION:FINAL_SUMMARY:END -->
