---
id: HP-63
title: >-
  [LATER] F31: check AnalyzeScript keeps no text copy with memscan on the real
  build
status: To Do
assignee: []
created_date: '2026-12-06T06:27:53Z'
labels: []
dependencies: []
ordinal: 63000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From HP-2. The spike did not cover IDWriteTextAnalyzer::AnalyzeScript, which needs a COM callback object. Run memscan on the real F31 build to confirm no copy of note text stays after script analysis.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
