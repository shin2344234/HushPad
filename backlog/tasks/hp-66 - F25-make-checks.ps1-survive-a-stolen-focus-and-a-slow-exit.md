---
id: HP-66
title: 'F25: make checks.ps1 survive a stolen focus and a slow exit'
status: In Progress
assignee: []
created_date: '2026-12-06T13:25:49Z'
updated_date: '2026-12-06T13:25:53Z'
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
- [ ] #1 Focus-App confirms Hushpad is the foreground window, retries with an Alt tap when it is not, and fails the check with a clear message if it still is not
- [ ] #2 Stop-App waits for the process to exit before returning
- [ ] #3 A full checks.ps1 -Long run passes with no script errors
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
