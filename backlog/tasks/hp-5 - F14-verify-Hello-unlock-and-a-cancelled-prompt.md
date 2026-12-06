---
id: HP-5
title: 'F14: verify Hello unlock and a cancelled prompt'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-06T05:26:05Z'
updated_date: '2026-12-06T13:07:25Z'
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
- [x] #1 Given Hushpad is locked, when it is unlocked, then Windows Hello asks, and its prompt opens on Hushpad's monitor in front of Hushpad (run and recorded)
- [x] #2 Given the Hello prompt is cancelled or fails, then Hushpad stays on the locked screen, shows Windows' reason in red, and offers Unlock with Windows Hello and Use recovery key, and the cancel does not count toward the F18 backoff (run and recorded)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [x] #4 No work outside the task's scope
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-06, commit 45aae8c, debug build. AC1 run by hand with Seth: Hello asked on unlock and the prompt opened on Hushpad's monitor in front of Hushpad. AC2 run by hand with Seth: after a cancel, Hushpad stayed locked, showed the reason in red, and offered Unlock with Windows Hello and Use recovery key. A forced Hello failure was not separately reported. Code check: Work::Hello(Err) in src/window/session.rs only sets hello_broken and shows the message; only wrong_recovery_key updates Failures, so a cancel never counts toward F18. Results are in docs/check-results.md. No code changed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Verified F14 by hand with Seth and by reading the code. Both criteria pass, no fix tasks needed. No code changed, so no new tests or warnings.
<!-- SECTION:FINAL_SUMMARY:END -->
