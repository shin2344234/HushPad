---
id: HP-7
title: 'F12: show the not-saved bar and retry saves every 5 s'
status: To Do
assignee: []
created_date: '2026-12-06T05:26:05Z'
labels: []
milestone: m-0
dependencies: []
type: feature
ordinal: 7000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F12 edge cases (P4.1).

Files: src/window/session.rs (save_all, report_save_error), src/window.rs (schedule_save), src/vault.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Given a save fails, then a red bar in the window says the notes aren't saved yet
- [ ] #2 Given a save is failing, then Hushpad retries every 5 s, and a save that succeeds removes the bar
- [ ] #3 A test covers the retry and the bar clearing
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
