---
id: HP-96
title: Main window shows a white caption bar when it opens at the default size
status: Done
assignee:
  - '@claude'
created_date: '2026-12-06T23:40:34Z'
updated_date: '2026-12-06T23:46:14Z'
labels:
  - bug
dependencies: []
priority: high
ordinal: 96000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A window placed at exactly its creation size (760x540 at 96 DPI, the default on a fresh install) never gets a WM_NCCALCSIZE with wParam TRUE, so the creation-time frame stays and Windows draws a 31 px caption strip above the tab strip. Seen on the installed v1.0.0 started from the Start menu. Reproduced on the debug build by saving a 760x540 placement under HKCU\Software\Hushpad.Debug.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 At the default size the client area starts at the window's top edge (caption 0 px), on the debug build with a 760x540 saved placement
- [x] #2 Other sizes and maximized still have no caption and keep the DWM shadow and edge resizing
- [x] #3 cargo build --release and cargo test pass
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
Cause: CreateWindowExW sizes the frame with WM_NCCALCSIZE wParam FALSE, which wndproc passes to DefWindowProc, so the caption stays. place() and placement::restore() only send a TRUE one when the size changes, and a fresh install places the window at its creation size. Fix: SetWindowPos with SWP_FRAMECHANGED right after creation (src/window.rs). Measured on the debug sample with saved placements: 760x540 caption 31 px before, 0 after; 800x540 0; no placement 0; maximized client at the monitor top. Screenshot at 760x540 shows no strip. cargo test 239 passed, cargo build --release clean.

2026-12-06: Seth still saw the bar from the Start menu shortcut, because the installed exe was still v1.0.0. Copied the fixed release build (hash 2de9eb32) over %LOCALAPPDATA%\Programs\Hushpad\hushpad.exe after Seth exited Hushpad. The old exe is in C:\working\_archive\note master\HP-96\hushpad-v1.0.0-installed.exe. Opened from the Start menu Hushpad.lnk with the saved placement at 760x540 (1439,594): caption 0 px, against 31 px before. The installed exe is unsigned until a signed 1.0.1 installer is built. The installer needed no change: the Start menu shortcut and the Run entry both point at the one exe, which [Files] overwrites with ignoreversion.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The main window recomputes its frame right after creation, so it opens borderless at the default size too.
<!-- SECTION:FINAL_SUMMARY:END -->
