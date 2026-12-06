---
id: HP-90
title: >-
  SR-11 (Low): Tab in a table cell holding only a non-breaking space crashes the
  app
status: Done
assignee: []
created_date: '2026-12-06T19:49:06Z'
updated_date: '2026-12-06T19:59:26Z'
labels:
  - security
  - sr-low
  - bug
milestone: m-0
dependencies: []
documentation:
  - docs/security/2026-12-06-v1.0.0-rc-review-addendum.md
priority: medium
ordinal: 90000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The second review pass (SR-11) found that cell_target in src/autoformat.rs:169 puts the caret at the cell start plus one byte when the cell is all whitespace. A non-breaking space, U+3000 or U+2028 takes two or three bytes in UTF-8, so the caret lands inside the character and the slice panics. The panic happens in the window procedure, which cannot unwind, so Hushpad aborts and loses unsaved typing. No attacker is needed: the line "|a| |" with U+00A0 in the second cell and Tab pressed after the first pipe is enough, and text pasted from web pages often carries non-breaking spaces. The reviewer recommends fixing this before 1.0.0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Tab in a table cell holding only U+00A0, U+3000 or U+2028 moves to the next cell without a panic
- [x] #2 A unit test covers each of those three characters in an otherwise empty cell
- [x] #3 A unit test runs random UTF-16 text with random selections through autoformat on_enter, on_tab and paste_link and finds no panic
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance criteria all verified, not assumed
- [x] #2 Builds and runs without new warnings
- [x] #3 Tests added or updated for changed behavior
- [x] #4 No work outside the task's scope
<!-- DOD:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
cell_target now steps one whole character into an all-blank cell, so a multi-byte blank no longer splits a char boundary. Added a test for U+00A0, U+3000 and U+2028, and a 20,000-case random UTF-16 test over on_enter, on_tab and paste_link. cargo test passes (223), release build has no warnings.
<!-- SECTION:FINAL_SUMMARY:END -->
