---
id: HP-67
title: >-
  F20: apply wrap_long_lines to the F31 editor, call control::set_wrap on create
  and on ToggleWrap once HP-32 swaps the control in
status: Done
assignee: []
created_date: '2026-12-06T14:21:51Z'
updated_date: '2026-12-06T15:23:45Z'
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
- [x] #1 Acceptance criteria all verified, not assumed
- [x] #2 Builds and runs without new warnings
- [x] #3 Tests added or updated for changed behavior
- [x] #4 No work outside the task's scope
<!-- DOD:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Editor::new takes the wrap setting and calls control::set_wrap on create (callers: window.rs new_editor, session.rs unlock, note_lock.rs). Action::ToggleWrap in settings.rs sets it on every open tab. Test wrap_setting_decides_the_horizontal_scrollbar; cargo test 194 pass.
<!-- SECTION:FINAL_SUMMARY:END -->
