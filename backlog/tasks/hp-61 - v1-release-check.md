---
id: HP-61
title: v1 release check
status: Done
assignee: []
created_date: '2026-12-06T05:26:21Z'
updated_date: '2026-12-06T23:32:35Z'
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
  - HP-80
  - HP-90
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
- [x] #1 Every check in docs/manual-checks.md has a dated pass in the results file: scripted checks on a debug build of the tagged commit, and the short Hello and sign-in list on the release build
- [x] #2 cargo test passes with a test for the recovery-key backoff and the erase-after-N path
- [x] #3 The README's exe size and tray memory numbers are measured from the v1.0.0 release build
- [x] #4 tools/build-installer.ps1 produces an installer from the tagged commit
- [x] #5 The README and the release page say plainly that Hushpad has had no outside security review, and list the threat model's limits
- [x] #6 hushpad.exe and the installer are signed (D-013), signtool verify /pa passes on both, and they are on a GitHub release for v1.0.0 with private vulnerability reporting turned on
- [x] #7 The cleanup pass is done and docs/size-report.md compares the baseline with the v1.0 candidate
- [x] #8 The CVP-account security review of the release candidate is in docs/security/, and every High or Critical finding is fixed or accepted in docs/DECISIONS.md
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
Done by Claude (2026-12-06): Cargo.toml and Cargo.lock at 1.0.0 (e4148eb); README says plainly that Hushpad has had no outside security review and lists the threat model limits (AC5 README half); cargo test passes, 210 tests, including wrong_recovery_keys_back_off_and_persist and nth_wrong_recovery_key_erases_the_vault (AC2); tools/build-installer.ps1 builds installer/Output/hushpad-setup-1.0.0.exe (AC4, unsigned); size report and cleanup pass were HP-59 and HP-60 (AC7). Scripted checks: last full run has no FAIL except 5 transient tasks.* misses that passed on rerun; fixed three check-script faults (HP-76 note-text read, tab-menu index after Move to library, Alt left down by the shortcut check). Left for Seth: AC1 human Hello and sign-in list (docs/manual-checks.md, release build, by hand section in docs/check-results.md); AC6 az login, signing of exe and installer, signtool verify, GitHub release v1.0.0 with private vulnerability reporting, and a release page with the same no-outside-review text; AC8 CVP security review from the other account into docs/security/; then remeasure exe size and tray memory on the final tagged release build (AC3, now 1,147,904 bytes exe, memory numbers are from HP-60) and tag.

2026-12-06: all 11 by-hand ids (human list 1-6, installer-1 to installer-5) PASS on the release build and installer from 2f2e7b3, recorded in docs/check-results.md in 957f15b. Checklist wording fixed in the same commit. Still open: signing, the GitHub release, remeasuring size and memory on the tagged build, the CVP review, and the tag.

2026-12-06: AC6 done. tools/sign.ps1 signs both files from build-installer.ps1 (32d2ca1). Public repo https://github.com/shin2344234/hushpad, private vulnerability reporting on, tag v1.0.0 on 32d2ca1, release https://github.com/shin2344234/hushpad/releases/tag/v1.0.0 with the signed installer and exe; signtool verify /pa passes on the downloaded assets. Signed exe is 1,192,200 bytes.

2026-12-06: AC8 done. Both CVP-account reviews are in docs/security/ (2e1b256, a002975). The only High is SR-1, fixed by HP-80 (Done). SR-2 to SR-13 have tasks HP-81 to HP-93, all Done except HP-83 (SR-4, Low), which still has AC2 open. SR-14 (Info) has no task.

2026-12-06: AC1, scripted run on 357b988 had no FAIL, and git diff 357b988 v1.0.0 touches only docs, .gitignore, tools/build-installer.ps1 and tools/sign.ps1, with no src or checks.ps1 change; by-hand list passed on the release build. AC2, cargo test at v1.0.0 passes 239 tests. AC4, build-installer.ps1 built the released installer at 32d2ca1. AC5, README line 67 and the release page both state no outside review. AC7, HP-59 and HP-60. Left: AC3, tray memory on the signed build, which needs the installed Hushpad (PID 74544) exited from the tray first because of the single-instance mutex. Signed exe 1,192,200 bytes, README says about 1.1 MB.

2026-12-06: AC3 done. Signed v1.0.0 exe (1,192,200 bytes) measured with the size-report method on a fresh APPDATA: 2,691,072 bytes private visible and in the tray, working set 19,243,008 / 19,283,968. README figures still hold; reading added to docs/size-report.md.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
v1.0.0 released: signed exe and installer on GitHub, by-hand and scripted checks pass, cargo test passes, security review findings have tasks (HP-83 AC2 still waits on the file drop checks), and tray memory on the signed build is 2,691,072 bytes private, matching the README.
<!-- SECTION:FINAL_SUMMARY:END -->
