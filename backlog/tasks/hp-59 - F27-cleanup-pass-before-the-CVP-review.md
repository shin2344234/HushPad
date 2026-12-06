---
id: HP-59
title: 'F27: cleanup pass before the CVP review'
status: Done
assignee: []
created_date: '2026-12-06T05:26:21Z'
updated_date: '2026-12-06T17:47:35Z'
labels: []
milestone: m-0
dependencies:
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
  - HP-75
  - HP-79
type: chore
ordinal: 59000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
SCOPE "v1 is done when" (P9.14). No behavior changes.

Files: whole crate, Cargo.toml.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Dead code, RichEdit leftovers and unused crate features are removed
- [x] #2 What can be simplified without changing behavior is simplified
- [x] #3 cargo build --release and cargo test pass with no new warnings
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
Removed blanket allow(dead_code) and the RichEdit crate feature, deleted three unused items, test-gated five, reworded stale comments. release build 0 warnings, cargo test 210 pass, live checks clipboard wrap tasks findpaint panel open pass. README RichEdit line left for HP-60.
<!-- SECTION:NOTES:END -->
