---
id: HP-67
title: >-
  F20: apply wrap_long_lines to the F31 editor, call control::set_wrap on create
  and on ToggleWrap once HP-32 swaps the control in
status: In Progress
assignee: []
created_date: '2026-12-06T14:21:51Z'
updated_date: '2026-12-06T15:23:37Z'
labels:
  - later
dependencies:
  - HP-32
ordinal: 67000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
HP-35 added the setting. Once HP-32 puts the F31 control in the app, call control::set_wrap with settings.wrap_long_lines when the control is created and when Action::ToggleWrap runs.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
