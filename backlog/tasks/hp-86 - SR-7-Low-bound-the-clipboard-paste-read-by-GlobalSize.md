---
id: HP-86
title: 'SR-7 (Low): bound the clipboard paste read by GlobalSize'
status: In Progress
assignee: []
created_date: '2026-12-06T19:29:06Z'
updated_date: '2026-12-06T20:02:13Z'
labels:
  - security
  - sr-low
milestone: m-0
dependencies: []
documentation:
  - docs/security/2026-12-06-v1.0.0-rc-review.md
priority: low
ordinal: 86000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The review (SR-7) found read_text in src/clipboard.rs:66 scans CF_UNICODETEXT for a terminating zero without checking GlobalSize. Windows does not require another program's clipboard data to end in a zero, so an unterminated block makes Hushpad read past it, crashing or pasting neighbouring heap bytes into a note. The drop path already bounds reads by GlobalSize.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Paste reads no more than GlobalSize / 2 UTF-16 units from the clipboard block
- [ ] #2 A test pastes an unterminated CF_UNICODETEXT block and gets only its contents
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
Files: src/clipboard.rs. Pull the unit count into a pure fn bounded by GlobalSize/2 and the first zero; read_text uses it. Unit test on an unterminated slice plus a terminated one.
<!-- SECTION:PLAN:END -->
