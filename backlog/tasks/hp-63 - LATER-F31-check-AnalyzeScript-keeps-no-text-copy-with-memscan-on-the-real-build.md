---
id: HP-63
title: >-
  [LATER] F31: check AnalyzeScript keeps no text copy with memscan on the real
  build
status: Done
assignee: []
created_date: '2026-12-06T06:27:53Z'
updated_date: '2026-12-07T00:41:28Z'
labels: []
dependencies: []
ordinal: 63000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From HP-2. The spike did not cover IDWriteTextAnalyzer::AnalyzeScript, which needs a COM callback object. Run memscan on the real F31 build to confirm no copy of note text stays after script analysis.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 memscan on the debug sample vault, with a typed note mixing Latin, Hebrew and Arabic, reports no private-region copy of that text 1.5 s and 11.5 s after lock
- [x] #2 The mixed-script text count while unlocked is no higher than the existing baseline for a Latin-only -Type run (editor buffer only)
- [x] #3 If a leak is found, it is fixed in src/editor/render.rs or recorded in the task with the scan output
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance criteria all verified, not assumed
- [x] #2 Builds and runs without new warnings
- [x] #3 Tests added or updated for changed behavior
- [x] #4 No work outside the task's scope
<!-- DOD:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
memscan on the debug sample vault with a typed Latin, Hebrew and Arabic note: one utf8 private copy (the editor buffer) while unlocked, no utf16 copy, none 1.5 s or 11.5 s after lock. AnalyzeScript keeps no text copy. No code changed.
<!-- SECTION:FINAL_SUMMARY:END -->
