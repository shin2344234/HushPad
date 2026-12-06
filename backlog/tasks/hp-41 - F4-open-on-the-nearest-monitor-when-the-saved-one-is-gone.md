---
id: HP-41
title: 'F4: open on the nearest monitor when the saved one is gone'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:15Z'
labels: []
milestone: m-0
dependencies: []
type: feature
ordinal: 41000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F4 (P0.9). Today restore drops the saved placement.

Files: src/window/placement.rs (restore), src/window.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Given the saved monitor is gone, when Hushpad opens, then it keeps the saved size and opens on the nearest monitor that still exists, moved and clamped to fit its work area
- [ ] #2 A unit test covers the clamp
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
