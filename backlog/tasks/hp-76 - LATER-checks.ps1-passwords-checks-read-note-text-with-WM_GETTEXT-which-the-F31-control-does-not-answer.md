---
id: HP-76
title: >-
  [LATER] checks.ps1: passwords checks read note text with WM_GETTEXT, which the
  F31 control does not answer
status: To Do
assignee: []
created_date: '2026-12-06T15:35:39Z'
labels: []
dependencies: []
ordinal: 76000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by HP-34. tools/checks.ps1 Note-Text (used by passwords.opens, passwords.recovery-key, passwords.set-opens) sends WM_GETTEXT to the editor. The F31 control has no WM_GETTEXT, so those checks cannot read the note. Give the control a WM_GETTEXT answer for the debug build, or read the text another way.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance criteria all verified, not assumed
- [ ] #2 Builds and runs without new warnings
- [ ] #3 Tests added or updated for changed behavior
- [ ] #4 No work outside the task's scope
<!-- DOD:END -->
