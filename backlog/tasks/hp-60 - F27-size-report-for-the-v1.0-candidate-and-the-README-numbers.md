---
id: HP-60
title: 'F27: size report for the v1.0 candidate, and the README numbers'
status: Done
assignee: []
created_date: '2026-12-06T05:26:21Z'
updated_date: '2026-12-06T17:49:08Z'
labels: []
milestone: m-0
dependencies:
  - HP-1
  - HP-59
type: task
ordinal: 60000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F27 (P0.1, P0.29, drift D1), SCOPE "v1 is done when" (P9.14).

Files: docs/size-report.md, README.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 docs/size-report.md puts the baseline beside the candidate's release exe size and private memory in the tray and visible, and states the difference
- [x] #2 The README states the measured exe size and tray memory, with no budget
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
docs/size-report.md now sets the HP-1 baseline beside the 62f08a9 candidate: exe 964,096 to 1,147,904 bytes (+183,808), private memory 2,625,536 to 2,682,880 bytes visible and in the tray (+57,344), same method. README states about 1.1 MB and about 2.6 MB with no budget, and its RichEdit security paragraph now describes the own control. Unlocked-vault memory not measured (needs Hello on a real vault).
<!-- SECTION:FINAL_SUMMARY:END -->
