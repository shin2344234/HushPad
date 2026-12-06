---
id: HP-85
title: 'SR-6 (Low): update ctutils past RUSTSEC-2026-0385'
status: To Do
assignee: []
created_date: '2026-12-06T19:29:03Z'
labels:
  - security
  - sr-low
  - deps
milestone: m-0
dependencies: []
documentation:
  - docs/security/2026-12-06-v1.0.0-rc-review.md
priority: low
ordinal: 85000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The review (SR-6) found ctutils 0.4.3 in Cargo.lock, pulled in by universal-hash 0.6.1 and hybrid-array 0.4.15. RUSTSEC-2026-0385 says versions before 0.4.4 build some masks in a way that is not constant time, and universal-hash uses it for the Poly1305 tag comparison. Practical risk is small. cargo audit is not installed on the build machine; installing it is a new tool and needs Seth's OK first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Cargo.lock has ctutils 0.4.4 or later and no other crate version changes beyond what that update needs
- [ ] #2 cargo test passes after the update
- [ ] #3 docs/manual-checks.md or the release steps say how advisories are checked before each release
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
