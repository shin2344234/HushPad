---
id: HP-35
title: 'F20: add the Wrap long lines switch'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:13Z'
labels: []
milestone: m-0
dependencies:
  - HP-16
type: feature
ordinal: 35000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F20 and F31 (P9.6). The setting joins the vault header settings.

Files: src/window/settings.rs, src/screens.rs (settings_layout), src/vault.rs (settings in the header).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Given settings is open, then it has a Wrap long lines switch, on by default, that controls line wrap in the F31 editor
- [ ] #2 The setting is remembered across a restart
- [ ] #3 Given a vault was saved before the setting existed, when Hushpad loads it, then it still loads
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
