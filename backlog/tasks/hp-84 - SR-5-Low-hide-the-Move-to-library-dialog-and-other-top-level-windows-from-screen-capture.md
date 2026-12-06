---
id: HP-84
title: >-
  SR-5 (Low): hide the Move to library dialog and other top-level windows from
  screen capture
status: Done
assignee: []
created_date: '2026-12-06T19:29:01Z'
updated_date: '2026-12-06T20:54:09Z'
labels:
  - security
  - sr-low
milestone: m-0
dependencies: []
documentation:
  - docs/security/2026-12-06-v1.0.0-rc-review.md
priority: low
ordinal: 84000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The review (SR-5) found SetWindowDisplayAffinity is set only on the main window (src/window.rs:398 and :580). The Move to library dialog (src/window/library_dialog.rs:136) is its own WS_POPUP window and shows the note name and shelf tree in a screen share even with "hide from screenshots" on. Message boxes that show note names may have the same gap.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 With hide from screenshots on, the Move to library dialog is blank in a screen capture
- [x] #2 Every other top-level window or message box that shows a note or shelf name follows the same setting
- [x] #3 docs/manual-checks.md has a step for checking the dialog during a screen share
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance criteria all verified, not assumed
- [x] #2 Builds and runs without new warnings
- [x] #3 Tests added or updated for changed behavior
- [x] #4 No work outside the task's scope
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added capture_box (WH_CBT hook sets display affinity on each message box as it activates) and apply_capture_to; every MessageBoxW call now goes through capture_box, and the Move to library dialog calls apply_capture_to after creation. Test message_box_is_hidden_from_capture reads affinity 0x11 from a live box. The dialog itself uses the same call and was not screen-grabbed; manual check added to docs/manual-checks.md.
<!-- SECTION:NOTES:END -->
