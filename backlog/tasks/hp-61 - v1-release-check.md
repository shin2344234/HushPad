---
id: HP-61
title: v1 release check
status: In Progress
assignee: []
created_date: '2026-12-06T05:26:21Z'
updated_date: '2026-12-06T17:49:53Z'
labels: []
milestone: m-0
dependencies:
  - HP-1
  - HP-2
  - HP-3
  - HP-4
  - HP-5
  - HP-6
  - HP-7
  - HP-8
  - HP-9
  - HP-10
  - HP-11
  - HP-12
  - HP-13
  - HP-14
  - HP-15
  - HP-16
  - HP-17
  - HP-18
  - HP-19
  - HP-20
  - HP-21
  - HP-22
  - HP-23
  - HP-24
  - HP-25
  - HP-26
  - HP-27
  - HP-28
  - HP-29
  - HP-30
  - HP-31
  - HP-32
  - HP-33
  - HP-34
  - HP-35
  - HP-36
  - HP-37
  - HP-38
  - HP-39
  - HP-40
  - HP-41
  - HP-42
  - HP-43
  - HP-44
  - HP-45
  - HP-46
  - HP-47
  - HP-48
  - HP-49
  - HP-50
  - HP-51
  - HP-52
  - HP-53
  - HP-54
  - HP-55
  - HP-56
  - HP-57
  - HP-58
  - HP-59
  - HP-60
type: task
ordinal: 61000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
SCOPE "v1 is done when". The CVP review runs only on Seth's other account (D-014): stop and ask him to run it.

Files: Cargo.toml (version 1.0.0), installer, README.md, docs/security/ (written by the CVP account only).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every check in docs/manual-checks.md has a dated pass in the results file: scripted checks on a debug build of the tagged commit, and the short Hello and sign-in list on the release build
- [ ] #2 cargo test passes with a test for the recovery-key backoff and the erase-after-N path
- [ ] #3 The README's exe size and tray memory numbers are measured from the v1.0.0 release build
- [ ] #4 tools/build-installer.ps1 produces an installer from the tagged commit
- [ ] #5 The README and the release page say plainly that Hushpad has had no outside security review, and list the threat model's limits
- [ ] #6 hushpad.exe and the installer are signed (D-013), signtool verify /pa passes on both, and they are on a GitHub release for v1.0.0 with private vulnerability reporting turned on
- [ ] #7 The cleanup pass is done and docs/size-report.md compares the baseline with the v1.0 candidate
- [ ] #8 The CVP-account security review of the release candidate is in docs/security/, and every High or Critical finding is fixed or accepted in docs/DECISIONS.md
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
