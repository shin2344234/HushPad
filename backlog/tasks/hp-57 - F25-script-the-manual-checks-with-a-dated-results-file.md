---
id: HP-57
title: 'F25: script the manual checks with a dated results file'
status: Done
assignee: []
created_date: '2026-12-06T05:26:20Z'
updated_date: '2026-12-06T06:20:20Z'
labels: []
milestone: m-0
dependencies: []
type: task
ordinal: 57000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
SCOPE "v1 is done when" line 1, D-011, risk R-2. Scripted checks run on a debug build.

Files: docs/manual-checks.md, tools/ (new script), a results file.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each check in docs/manual-checks.md that does not need real Hello or a sign-in has a script
- [x] #2 Every run writes dated pass or fail lines to a results file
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
tools/checks.ps1 scripts capture, winlock, clipboard, locktimer, passwords, recovery, shortcut, tooltips, export on the debug sample. Full run 2026-12-06: 42 PASS, 1 SKIP (5 min spot check, -Long), 0 FAIL, written to docs/check-results.md. Human-only steps listed per section in docs/manual-checks.md. D-017.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added tools/checks.ps1 and docs/check-results.md. Every run appends dated PASS, FAIL and SKIP lines. Covers every manual check that needs neither real Hello nor a sign-in; Teams, Discord, snipping tool, real Win+L and sleep, Hello prompt placement, sign-out, the old shortcut, the sign-in entry and the installer stay human (HP-58). Found HP-62 (locked tab click shows no panel on the sample).
<!-- SECTION:FINAL_SUMMARY:END -->
