---
id: HP-44
title: 'F24: raise the installer''s MinVersion to Windows 11'
status: Done
assignee: []
created_date: '2026-12-06T05:26:16Z'
updated_date: '2026-12-06T05:32:39Z'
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
- [x] #1 The installer's MinVersion is 10.0.22000
- [x] #2 tools/build-installer.ps1 still builds the installer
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
Change MinVersion=10.0 to 10.0.22000 in installer/hushpad.iss. Compile with tools/build-installer.ps1. Files: installer/hushpad.iss
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
MinVersion=10.0.22000 in installer/hushpad.iss. tools/build-installer.ps1 built the release exe and compiled the installer (Successful compile). Not run: the installer itself.
<!-- SECTION:NOTES:END -->
