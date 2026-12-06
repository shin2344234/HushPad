# Sources: Hushpad

Written by /adopt on 2026-12-05. Every document read to work out what Hushpad is meant to be.

The repo has no separate design doc, PRD or roadmap. The commit history names four build phases
(8135fba "phase 1 window shell", 5ba0acb "phase 2 markdown editor", 00cad1f "phase 3 encrypted
vault and Windows Hello unlock", 0ec1a36 "phase 4 images, note passwords, search and export"), but
the plan those phases came from is not in the repo or in claude-mem. The README is a user manual
written after the build, so it describes what the code does more than what it should do.

| Path | Date | Summary | Authority on |
|---|---|---|---|
| `README.md` | 2026-10-16 (commit 7360044, last touched 0749f6c) | User manual: install, shortcuts, unlock flow, storage format, crypto, threat model, build steps | Features, keyboard shortcuts, data layout on disk, crypto parameters, threat model, build and test commands, installer behavior |
| `docs/manual-checks.md` | 2026-10-16 (commit 7360044) | Step-by-step checks that need a person: screen capture, lock timer, Windows lock and sleep, clipboard, note passwords, export, recovery key delay and erase, sign-in start, shortcut, installer | Expected behavior for the parts unit tests can't reach, written as pass conditions |
| `tools/memscan.ps1`, `tools/hotkey-timing.ps1` | 2026-10-16 | Scripts that drive a debug build: search memory for note text after locking, time show and hide | Memory wipe and hotkey latency expectations |
| Code comments (`grep TODO\|FIXME\|XXX\|HACK`) | 2026-12-05 | No matches | Nothing |

## Conflicts
| # | Doc A says | Doc B says | Resolved as |
|---|---|---|---|
| C1 | `README.md`: the app runs on Windows 11 | `installer/hushpad.iss` (code, not a doc): `MinVersion=10.0` allows Windows 10 | README wins (P0.13). v1 supports Windows 11 only, and the installer's MinVersion rises to 10.0.22000 |

No conflicts between the two documents. They agree on every behavior both describe.
