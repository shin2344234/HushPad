---
id: HP-66
title: 'F25: make checks.ps1 survive a stolen focus and a slow exit'
status: Done
assignee: []
created_date: '2026-12-06T13:25:49Z'
updated_date: '2026-12-06T14:04:18Z'
labels: []
milestone: m-0
dependencies: []
type: bug
ordinal: 66000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The 07:21 run at 84927f1 failed 14 checks that passed at 00:19 with the same app and script code. Focus-App calls SetForegroundWindow and never checks it worked, so when another app holds the foreground the keys and clicks go nowhere. Stop-App force-kills Hushpad without waiting, so the next Start-App can find the old process and abort the rest of its group. Files: tools/checks.ps1.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Focus-App confirms Hushpad is the foreground window, retries with an Alt tap when it is not, and fails the check with a clear message if it still is not
- [x] #2 Stop-App waits for the process to exit before returning
- [x] #3 A full checks.ps1 -Long run passes with no script errors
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
The real cause of the 14 failures was click coordinates, not focus. The script assumed a 420-wide client area, the window opened at 744x501, and the settings page centres itself, so clicks landed beside the controls. Start-App now pins the client to 420x380, Open-Settings waits for the page to paint and measures the shift from the lock dropdown's blue edge (scan starts at y=100 to skip the Maximize tooltip), and Row() applies it to every settings click. The measurement is skipped while hiding is on, since a screen grab can't see the window then. Tooltip spots are anchored to the right edge. No Rust code changed, so the build has no new warnings. checks.ps1 is itself the test for this change.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
checks.ps1 now confirms Hushpad has the foreground (Alt-tap retry, clear failure), waits up to 10 s for the process to exit in Stop-App, pins the window size and measures the settings page before clicking. Verified by a full checks.ps1 -Long run at 34b4f64: 43 of 43 passed, results in docs/check-results.md. Commits d8d0169 and 34b4f64.
<!-- SECTION:FINAL_SUMMARY:END -->
