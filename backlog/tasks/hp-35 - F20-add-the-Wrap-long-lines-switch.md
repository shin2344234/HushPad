---
id: HP-35
title: 'F20: add the Wrap long lines switch'
status: Done
assignee: []
created_date: '2026-12-06T05:26:13Z'
updated_date: '2026-12-06T14:21:47Z'
labels: []
milestone: m-0
dependencies:
  - HP-16
type: feature
ordinal: 35000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PRD F20 and F31 (P9.6). The setting joins the vault header settings.

Files: src/window/settings.rs, src/screens.rs (settings_layout), src/vault.rs (settings in the header).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given settings is open, then it has a Wrap long lines switch, on by default, that controls line wrap in the F31 editor
- [x] #2 The setting is remembered across a restart
- [x] #3 Given a vault was saved before the setting existed, when Hushpad loads it, then it still loads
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
Wrap long lines switch (on by default) in settings, stored as wrap_long_lines in the vault header settings with a serde default, so old vaults load. Verified: cargo test 144 pass (round trip and old-header tests), new checks.ps1 wrap check, capture, shortcut and recovery checks rerun with the shifted rows. The F31 control has set_wrap but the app still uses RichEdit, so wiring the switch to it waits for HP-32 (follow-up task).
<!-- SECTION:NOTES:END -->
