---
id: HP-1
title: 'F27: measure the release baseline before F31'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:04Z'
labels: []
milestone: m-0
dependencies: []
type: task
ordinal: 1000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F27, SCOPE "v1 is done when" (P9.14). Measure before any F31 code lands, so the cleanup pass can compare.

Files: Cargo.toml (read only), docs/size-report.md (new).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 docs/size-report.md records the size in bytes of target/release/hushpad.exe from cargo build --release, with the date and commit
- [ ] #2 It records the release build's private memory with Hushpad in the tray and with it visible, with the date, commit and how it was measured
- [ ] #3 No application code changes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
