---
id: HP-29
title: 'F31: run the formatting shortcuts and editing rules'
status: Done
assignee: []
created_date: '2026-12-06T05:26:11Z'
updated_date: '2026-12-06T14:46:39Z'
labels: []
milestone: m-0
dependencies:
  - HP-26
type: feature
ordinal: 29000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F7 and F8 through F31.

Files: src/autoformat.rs, src/window.rs (autoformat_key, on_editor_key, run_autoformat, on_paste), new editor module.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every F7 criterion passes in the new control
- [x] #2 Every F8 criterion passes in the new control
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
Verified with 6 new control tests (formatting_shortcuts_*, enter_and_tab_*, tab_moves_between_table_cells_*, ctrl_enter_*, pasting_a_url_*, autoformat_maps_utf16_and_crlf_to_bytes) plus the existing autoformat tests; cargo test 171 pass, release build no warnings. D-313.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The new editor control now runs the F7 shortcuts (Ctrl+B, I, E, Shift+X, K, 0 to 6, Ctrl+Enter) and the F8 rules (Enter, Tab, Shift+Enter, URL paste over a selection) through Document::format, one undo step each. window.rs untouched, HP-32 deletes its old path.
<!-- SECTION:FINAL_SUMMARY:END -->
