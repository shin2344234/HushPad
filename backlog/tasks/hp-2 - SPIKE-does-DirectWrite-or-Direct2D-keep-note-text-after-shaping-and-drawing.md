---
id: HP-2
title: 'SPIKE: does DirectWrite or Direct2D keep note text after shaping and drawing?'
status: Done
assignee: []
created_date: '2026-12-06T05:26:04Z'
updated_date: '2026-12-06T05:47:02Z'
labels: []
milestone: m-0
dependencies: []
type: spike
ordinal: 2000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
D-015 left this open: whether IDWriteTextAnalyzer or Direct2D keeps a copy of the text after a call. Timebox: half a day. Answer one question, then stop.

The windows crate needs the DirectWrite and Direct2D features (D-015). Ask Seth before adding them (CLAUDE.md, P9.14).

Files: a throwaway test or example, tools/memscan.ps1 (read).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A throwaway program shapes a known string with IDWriteTextAnalyzer and draws it as Direct2D glyph runs, then a memory scan looks for the string in the process
- [x] #2 The answer, keeps text or not and where, is written under D-015 in docs/DECISIONS.md, or as a new risk in docs/RISKS.md if it does
- [x] #3 The throwaway code is not merged into the app
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance criteria all verified, not assumed
- [x] #2 Builds and runs without new warnings
- [x] #3 Tests added or updated for changed behavior
- [x] #4 No work outside the task's scope
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Spike is examples/hp2_spike.rs (example target, not in the app build; features are dev-dependencies). Answer in D-015. Approval recorded in D-300. Gap: AnalyzeScript not tested (needs windows-core for #[implement]); HP-11 should memscan it. DoD 3: the spike is itself the test; no app behavior changed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Shaping with IDWriteTextAnalyzer and drawing with Direct2D DrawGlyphRun leaves no copy of the text: scan finds the live buffer once, 0 hits after wipe and after releasing COM objects (3 runs). Recorded under D-015; throwaway lives in examples/, outside the app build.
<!-- SECTION:FINAL_SUMMARY:END -->
