---
id: HP-44
title: 'F24: raise the installer''s MinVersion to Windows 11'
status: In Progress
assignee: []
created_date: '2026-12-06T05:26:16Z'
updated_date: '2026-12-06T05:31:18Z'
labels: []
milestone: m-0
dependencies: []
type: task
ordinal: 44000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD section 5 platforms (P0.13), conflict C1.

Files: installer/hushpad.iss.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The installer's MinVersion is 10.0.22000
- [ ] #2 tools/build-installer.ps1 still builds the installer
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
Change MinVersion=10.0 to 10.0.22000 in installer/hushpad.iss. Compile with tools/build-installer.ps1. Files: installer/hushpad.iss
<!-- SECTION:PLAN:END -->
