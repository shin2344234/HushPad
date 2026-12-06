---
id: HP-5
title: 'F14: verify Hello unlock and a cancelled prompt'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-06T05:26:05Z'
updated_date: '2026-12-06T13:03:49Z'
labels: []
milestone: m-0
dependencies: []
type: task
ordinal: 5000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F14 and its edge case (P4.2). Needs a person at the keyboard for Hello (docs/manual-checks.md).

Files: src/hello.rs, src/window/session.rs (begin_hello, hello_unlock, prompt_owner), src/screens.rs. A failing check becomes a new fix task.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Given Hushpad is locked, when it is unlocked, then Windows Hello asks, and its prompt opens on Hushpad's monitor in front of Hushpad (run and recorded)
- [ ] #2 Given the Hello prompt is cancelled or fails, then Hushpad stays on the locked screen, shows Windows' reason in red, and offers Unlock with Windows Hello and Use recovery key, and the cancel does not count toward the F18 backoff (run and recorded)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
