---
id: HP-42
title: 'F11: give files over 200 MB their own message'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-06T05:26:15Z'
updated_date: '2026-12-06T05:30:26Z'
labels: []
milestone: m-0
dependencies: []
type: feature
ordinal: 42000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F11 edge cases (P4.4).

Files: src/window.rs (on_drop_files), src/images.rs (DROP_MAX).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given a dropped file is over 200 MB, then it is skipped with "That file is over 200 MB, so it was skipped."
- [x] #2 Given a dropped or pasted file is not an image WIC can read, then it is skipped with "That file isn't an image Hushpad can show, so it was skipped."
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
1. Add images::DropSkip (TooBig/NotImage) and images::classify_drop(len, read) in images.rs. 2. on_drop_files counts each kind and shows the matching PRD message (singular or plural). 3. Unit tests for classify_drop and the message text. Paste of non-image files is not handled by on_paste today (only CF_DIB images), so nothing to change there.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Files: src/window.rs, src/images.rs

Added images::load_drop, Skip and skip_message; on_drop_files counts too-big and not-image files apart and shows each message. Tests: load_drop_classifies_files, skip_messages. cargo build has no warnings, cargo test passes (75). Pasting a copied file is not handled by on_paste (bitmaps only), so the paste half of AC 2 has no path to change.
<!-- SECTION:NOTES:END -->
