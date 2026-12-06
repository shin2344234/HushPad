---
id: HP-38
title: 'F30: verify task-box click and Ctrl+click'
status: Done
assignee: []
created_date: '2026-12-06T05:26:14Z'
updated_date: '2026-12-06T16:04:36Z'
labels: []
milestone: m-0
dependencies:
  - HP-32
type: task
ordinal: 38000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F30. Inventory: Built (unverified). A failing check becomes a fix task.

Files: src/window.rs (on_editor_click, open_url), src/editor.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each F30 criterion has a test or a recorded run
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
1. Add a tasks check group to tools/checks.ps1: type a task line and a link to a local TCP listener at the top of the debug sample note.
2. Find the task box and link by the hand cursor (WM_SETCURSOR), plain click the box, read the text back through Ctrl+A Ctrl+C and the notes file time for the autosave.
3. Ctrl+click the link with real input and confirm the listener got the request; plain click it and confirm nothing opened.
4. Run cargo test for the F30 unit tests (other schemes, mailto), record results in docs/check-results.md and docs/f31-rerun.md.
Files: tools/checks.ps1, docs/check-results.md, docs/f31-rerun.md, docs/manual-checks.md
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added a tasks check group to tools/checks.ps1 that runs F30 live on the debug sample: hand cursor over the box and over a link only with Ctrl, a plain click checks and clears the box with the autosave writing the note, a Ctrl+click on an http link reached a local listener through the default browser, and a plain click on the link opened nothing and placed the caret. 7 PASS in docs/check-results.md (2026-12-06 10:03). Other schemes and mailto stay covered by ctrl_click_opens_http_https_and_mailto_links_and_a_plain_click_only_places_the_caret; cargo test 200 passed, no build warnings. Found that Ctrl+Home goes to the line start only, filed as HP-78 [LATER].
<!-- SECTION:FINAL_SUMMARY:END -->
