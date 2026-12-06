---
id: HP-43
title: 'F19: remove what a failed export wrote'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-06T05:26:16Z'
updated_date: '2026-12-06T05:30:37Z'
labels: []
milestone: m-0
dependencies: []
type: feature
ordinal: 43000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F19 edge cases (P4.3).

Files: src/window/export.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given any write fails partway, then Hushpad deletes the image files and images folder this export created and shows "The note couldn't be exported: <reason>. Nothing was left behind."
- [x] #2 A test covers a failure partway through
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
1. write() records each image file it creates and whether it made the images folder.
2. On any error, remove the new image files, the folder if this export made it, and a new .md left half-written.
3. export_note shows "The note couldn't be exported: <reason>. Nothing was left behind."
4. Tests: md write fails after images written; image write fails partway into an existing folder.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Files: src/window/export.rs

write() now records the image files and images folder it creates and deletes them if any write fails; the message ends with 'Nothing was left behind.' Two temp-folder tests cover a failure partway. cargo test 75 pass, no warnings.
<!-- SECTION:NOTES:END -->
