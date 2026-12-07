## HP-1 (2026-12-05)
- Scratch vault folder and window-placement backup in the session scratchpad (`C:\Users\seth\AppData\Local\Temp\claude\s\960562030405\scratchpad`): used only to measure the release build against an empty vault. Left in the scratchpad, which the harness clears. The `HKCU\Software\Hushpad` Window value was exported before the run, still reads `4400 204 5160 744 1`, and was re-imported from `hushpad-reg-backup.reg` there.
- The release copy started for the measure was stopped by its PID (65208). The installed Hushpad was closed by Seth and was not restarted.
## HP-43 (2026-12-05)

Nothing needed cleaning. Tests used temp folders that they delete themselves, and no process was started.

## HP-44 (2026-12-05)

Installer build output went to installer/Output and target/release, both gitignored. Left in place, since the next build overwrites them. No process was started that is still running.

## HP-9 (2026-12-05)

Nothing needed cleaning. Tests used temp folders that the TempDir helper removes. No processes were started and no files were moved.

## HP-42 (2026-12-05)
Nothing needed cleaning. The test makes a temp folder with a sparse 200 MB file and removes it itself.

## HP-41 (2026-12-05)
Nothing needed cleaning. Only `cargo build` and `cargo test` ran, no app, vault or processes.

## HP-45 (2026-12-05)
Nothing needed cleaning. Only `cargo build` and `cargo test` ran, no app, vault or processes.

## HP-3 (2026-12-05)
Started two debug processes (PIDs 37236 and 44692). The second exited on its own. Stopped 37236 by PID and confirmed no hushpad process was left. The debug sample vault was used and the installed Hushpad was not running or touched. Nothing else to clean.

## HP-4 (2026-12-05)
Started one debug sample process (PID 68352) and stopped it by PID; no hushpad process was left. The scripts used for the run are in the session scratchpad. The installed Hushpad was not running or touched. Nothing else to clean.

## HP-10 (2026-12-05)
Nothing needed cleaning. Only `cargo build` and `cargo test` ran, no app, vault or processes.
## HP-6 (2026-12-06)

Nothing needed cleaning. Only `cargo build` and `cargo test` ran, in this worktree. No processes were started and no files were moved.

## HP-40 (2026-12-06)
Built a copy of the source with a temporary panic trigger in the session scratchpad (`hp40` and `hp40-target`), ran its debug exe once on the sample vault (PID stopped by itself, it panicked) and left the repo source untouched. The scratch copy stays in the scratchpad. No hushpad process was left and the installed Hushpad was not touched. The test crash file in %TEMP% was left in place.

## HP-7 (2026-12-06)
Started one debug sample process (PID 9028) and stopped it by PID, no hushpad process left. To fail saves I added a deny-write ACE for my user on the sample vault folder in %TEMP%\Hushpad-sample, then removed it with `icacls <dir> /remove:d <user>` and confirmed no deny entry remains. The installed Hushpad and the real vault were not touched. The check script is in the session scratchpad.

## HP-39 (2026-12-06)
Started two debug sample processes (PIDs 22832 and 68260), stopped each by PID, no hushpad process left. The first never got past a script compile error. I toggled Hide from screenshots in the sample vault under %TEMP%\Hushpad-sample, which start-up recreates. The installed Hushpad and the real vault were not touched. Scripts and screenshots stay in the session scratchpad.
## HP-2 (2026-12-06)

The spike is `examples/hp2_spike.rs`, kept in the repo as an example target. The app build (`cargo build --release`, checked) does not compile it, and its extra `windows` features are dev-dependencies only. It starts no window and no app, only its own short-lived process, which exits on its own. Nothing was moved or removed. To archive it later, move the file to `C:\working\_archive
ote master\HP-2\examples\` and delete the `[dev-dependencies.windows]` block from `Cargo.toml`.

## HP-57 (2026-12-06)
The script started one debug Hushpad at a time (sample vault, or a copy of it with `--vault`) and stopped each by PID; no hushpad process was left. The installed Hushpad and `%APPDATA%\Hushpad` were not touched (the recovery check compares the folder before and after). The script left these in `%TEMP%`, all disposable: `hushpad-checks-recovery-<time>` (the sample copy that the erase step emptied) and `hushpad-checks-export-<time>` (the exported markdown and its images). The run put test text on the clipboard. Nothing was deleted or moved. To clear the folders later, move them to `C:\working\_archive\note master\HP-57\`.

## HP-11 (2026-12-06)

Nothing needed cleaning. Only `cargo build` and `cargo test` ran, in this worktree. No processes were started and no files were moved.

## HP-12 (2026-12-06)

Nothing needed cleaning. Only `cargo build` and `cargo test` ran, in this worktree. No processes were started and no files were moved.

## HP-13 (2026-12-06)

Nothing needed cleaning. Only `cargo build` and `cargo test` ran, in this worktree. No processes were started and no files were moved.

## HP-14 (2026-12-06)

Nothing needed cleaning. Only `cargo build`, `cargo build --release` and `cargo test` ran, in this worktree. The tests create message-only windows that they destroy before they end. No processes were started and no files were moved.

## HP-15 (2026-12-06)

Nothing needed cleaning. Only `cargo build --release` and `cargo test` ran, in this worktree. The tests create message-only windows that they destroy before they end. No processes were started and no files were moved.

## HP-16 (2026-12-06)

Nothing needed cleaning. Only `cargo build --release` and `cargo test` ran, in this worktree. The tests create message-only windows that they destroy before they end. No processes were started and no files were moved.

## HP-17 (2026-12-06)

Nothing needed cleaning. Only `cargo build --release` and `cargo test` ran, in this worktree. The tests create message-only windows that they destroy before they end, and set Shift and Ctrl in their own thread key table, which they clear. No processes were started and no files were moved.

## HP-18 (2026-12-06)

Nothing needed cleaning. Only `cargo build --release` and `cargo test` ran, in this worktree. The tests create message-only windows that they destroy before they end, and a press in the mouse test takes mouse capture that the following release gives back. No processes were started and no files were moved.

## HP-19 (2026-12-06)

Nothing needed cleaning. Only `cargo build` and `cargo test` ran, in this worktree. The tests create message-only windows that they destroy before they end, and hold Alt in their own thread key table, which they clear. No processes were started and no files were moved.

## HP-20 (2026-12-06)

Nothing needed cleaning. Only `cargo build` and `cargo test` ran, in this worktree. The new clipboard test uses a per-thread fake clipboard, so the real one was never touched. No processes were started and no files were moved.

## HP-8 (2026-12-06)

Nothing needed cleaning. Only cargo build and cargo test ran.

## HP-21 (2026-12-06)

Nothing needed cleaning. Only `cargo build` and `cargo test` ran, in this worktree. The new drag test uses a message-only window that it destroys, and releases the Ctrl key it holds in its own thread key table. No processes were started and no files were moved.

## HP-23 (2026-12-06)

Nothing needed cleaning. Only `cargo build --release` and `cargo test` ran, in this worktree. The new key test uses a message-only window that it destroys, and releases the Ctrl and Shift keys it holds in its own thread key table. No processes were started and no files were moved.

## HP-58 (2026-12-06)

Nothing needed cleaning. Only docs/manual-checks.md changed, and no build, app or process ran.

## HP-35 (2026-12-06)

Nothing needed cleaning. The debug app and checks.ps1 ran. Each run stopped its own PID. One debug instance I opened by hand (PID 72684) was stopped. The sample vault in %TEMP%\Hushpad-sample is recreated by every run and was left alone.

## HP-55 (2026-12-06)

Nothing needed cleaning. The debug app ran from scripts in the session scratchpad that switched Windows high contrast on for a few seconds and back off; high contrast was read back as off. Each debug instance was stopped by its PID. Screenshots stay in the scratchpad.

## HP-25 (2026-12-06)

Nothing needed cleaning. Only `cargo build`, `cargo build --release` and `cargo test` ran, in this worktree. The tests create message-only windows that they destroy, and draw into in-memory WIC bitmaps. No processes were started and no files were moved.

## HP-26 (2026-12-06)

Nothing needed cleaning. Only `cargo build`, `cargo build --release` and `cargo test` ran, in this worktree. No processes were started and no files were moved.

## HP-27 (2026-12-06)

Nothing needed cleaning. Only `cargo build`, `cargo build --release` and `cargo test` ran, in this worktree. The tests draw into in-memory WIC bitmaps. No processes were started and no files were moved.

## HP-28 (2026-12-06)

Nothing needed cleaning. Only `cargo build`, `cargo build --release` and `cargo test` ran, in this worktree. The tests make a vault in a folder under the temp directory named `hp28-<pid>-<size>` and delete it at the end of each test, and draw into in-memory WIC bitmaps. No processes were started and no files were moved.

## HP-31 (2026-12-06)

Nothing needed cleaning. Only `cargo build`, `cargo build --release` and `cargo test` ran, in this worktree. The new tests send mouse messages to a message-only window and record the links that would open, so no browser started. No processes were started and no files were moved.

## HP-29 (2026-12-06)

Nothing needed cleaning. Only `cargo build`, `cargo build --release` and `cargo test` ran, in this worktree. The new tests send key messages to a message-only window and use the fake clipboard, so no real clipboard was touched. No processes were started and no files were moved.

## HP-24 (2026-12-06)

Nothing needed cleaning. Only `cargo build`, `cargo build --release` and `cargo test` ran, in this worktree. The new tests touch no file outside a temp vault folder that the test helper removes. No processes were started and no files were moved.

## HP-30 (2026-12-06)

Nothing needed cleaning. Only `cargo build --release` and `cargo test` ran, in this worktree. No processes were started and no files were moved.

## HP-22 (2026-12-06)
Nothing needed cleaning. The task added code and tests only, started no process and left no files outside the repo.

## HP-74 (2026-12-06)

Nothing needed cleaning. Only `cargo build`, `cargo build --release` and `cargo test` ran. The paint tests draw into bitmaps and a hidden popup window, which the test destroys. No processes were started and no files were moved.

## HP-32 (2026-12-06)

- `src/grid.rs`, the GDI table overlay of the RichEdit editor. Dead after the switch. Moved to `C:\working\_archive\note master\HP-32\grid.rs`. Bring it back with `Move-Item 'C:\working\_archive\note master\HP-32\grid.rs' 'C:\working\note master\src\grid.rs'` and `mod grid;` in `src/main.rs`.
- A debug run of `hushpad.exe --sample` was started to check that `Msftedit.dll` is not loaded and that the window paints. It was stopped by its PID. No other process started.

## HP-33 (2026-12-06)

Nothing needed cleaning. `tools\memscan.ps1` started a debug `hushpad.exe --sample` and stopped it by its PID at the end of its own run. No files were moved.

## HP-34 (2026-12-06)

Nothing needed cleaning. Each live run started a debug `hushpad.exe --sample` and stopped it by its PID. Screenshots and the driver scripts sat in the session scratchpad, outside the repo, so nothing moved. No emulator was running.

## HP-36 (2026-12-06)

Nothing needed cleaning. No process was started and no file was moved.

## HP-67 (2026-12-06)

Nothing needed cleaning. Only `cargo test` ran. No process started and no file moved.

## HP-73 (2026-12-06)

Nothing needed cleaning. Only `cargo build`, `cargo build --release` and `cargo test` ran. No process started and no file moved. `Vault::open_blob` still carries `#[allow(dead_code)]` in `src/vault.rs`; it is used now, and the attribute can go when HP-46 releases that file.

## HP-70 (2026-12-06)

Nothing needed cleaning. Only `cargo build` and `cargo test` ran. No process started and no file moved. The app was not run, so dropping files from Explorer onto the editor is untested by hand; `docs/manual-checks.md` should list it.

## HP-72 (2026-12-06)

Nothing needed cleaning. No code changed and no process started. A search of src/ found no open_url, on_editor_click, wants_hand_cursor, paint_overlays or grid.rs left in window.rs; HP-32 removed them. The remaining open_url is in src/editor/control.rs, which HP-31 put there. The EM_SETSEL and EN_CHANGE constants in window.rs serve the plain edit boxes (find, note lock), not the editor.

## HP-56 (2026-12-06)

Nothing needed cleaning. Only `cargo test` and `cargo build --release` ran. No process started and no file moved. The app was not run, so a live theme switch is untested by hand; it is listed in `docs/manual-checks.md`.

## HP-46 (2026-12-06)

Nothing needed cleaning. Only `cargo test` and `cargo build --release` ran. The tests use temp folders that each test removes. No processes were started and no files were moved.

## HP-37 (2026-12-06)

- Debug Hushpad PID 79428, started by the HP-37 run script for the Win+V check, was stopped by the script's Stop-App. No hushpad process is left.
- The two scratch scripts (hist.ps1 reads Win+V history through WinRT, hp37.ps1 runs the copy, history read and Notepad paste) were moved from the session scratchpad to C:\working\_archive\note master\HP-37\. Bring back with: powershell -ExecutionPolicy Bypass -File "C:\working\_archive\note master\HP-37\hp37.ps1" after cargo build.
- Notepad PID 46960, started by hp37.ps1, is left running on purpose. It restored a saved .env tab and the test paste went into that tab, unsaved. Nothing was written to disk. Notepad refuses automated input on that tab, so Seth undoes it by hand: Ctrl+Z in that tab, or close it and choose Don't save. The archived hp37.ps1 now presses Ctrl+N in Notepad before it pastes.

## HP-38 (2026-12-06)

- Debug Hushpad, started three times by `tools/checks.ps1 -Only tasks` and once by the probe script, was stopped each time by the script's Stop-App, by PID. No hushpad process is left.
- The check's TCP listener on 127.0.0.1 (a free port the OS picked, 52301 on the passing run) is stopped in the check's finally block.
- The Ctrl+click left one tab open in the default browser on a plain text page from that listener. It is not closed by the script, since the tab belongs to Seth's browser. Close it by hand; it holds nothing.
- The sample vault in %TEMP%\Hushpad-sample now has the typed link and task lines in its first note. Every run of `checks.ps1` recreates the sample, so it stays.
- Moved to C:\working\_archive\note master\HP-38\: hp38-trial.md (the trial runs' results file from %TEMP%, the passing section is copied into `docs/check-results.md`), hp38-probe.png (a screenshot from the probe) and hp38-probe.ps1 (the scratch probe that found Ctrl+Home goes to the line start). Bring the probe back with: powershell -ExecutionPolicy Bypass -File "C:\working\_archive\note master\HP-38\hp38-probe.ps1" -Repo "C:\working\note master" after cargo build.

## HP-47 (2026-12-06)

- Debug Hushpad, started by `tools/checks.ps1 -Only library` and by four probe scripts (UI Automation dump, three label-edit probes), was stopped each time by the script's Stop-App, by PID. No hushpad process is left.
- The sample vault in %TEMP%\Hushpad-sample now holds the moved notes in its library. Every run of `checks.ps1` recreates the sample, so it stays.
- Probe scripts uia.ps1, dbg2.ps1, dbg3.ps1, d4.ps1, and the temporary trace file %TEMP%\lib-trace.txt were moved to C:\working\_archive\note master\HP-47\. The probes found the tree label editor's control id 1 clash fixed in the dialog. Bring one back with: powershell -ExecutionPolicy Bypass -File "C:\working\_archive\note master\HP-47\dbg3.ps1" after cargo build.

## HP-48 (2026-12-06)

- Debug Hushpad, started by `tools/checks.ps1 -Only close`, was stopped by the script's Stop-App, by PID. No hushpad process is left.
- The sample vault in %TEMP%\Hushpad-sample lost one note to the No case. Every run of `checks.ps1` recreates the sample, so it stays.
- No other files, emulators or ports were used.

## HP-49 (2026-12-06)

- Debug Hushpad, started by `tools/checks.ps1 -Only panel` and by the probe script, was stopped each time by the script's Stop-App, by PID. No hushpad process is left.
- The sample vault in %TEMP%\Hushpad-sample now holds two put-away notes on a shelf. Every run of `checks.ps1` recreates the sample, so it stays.
- The probe script and a temporary trace file in %TEMP% (notify49.txt) were scratch work; the trace code was removed from the source and the file is in the temp folder only.
- No other files, emulators or ports were used.

## HP-50 (2026-12-06)

- Debug Hushpad, started by `tools/checks.ps1 -Only open` and by a probe script, was stopped each time by Stop-App, by PID. No hushpad process is left.
- The probe script is in the session scratchpad only. The sample vault in %TEMP%\Hushpad-sample is recreated on every run.
- No other files, emulators or ports were used.

## HP-51 (2026-12-06)

- Debug Hushpad, started by `tools/checks.ps1 -Only manage` and the regression runs of `library`, `close`, `panel` and `open`, was stopped each time by Stop-App, by PID. No hushpad process is left.
- The sample vault in %TEMP%\Hushpad-sample is recreated on every run, so it stays.
- No other files, emulators or ports were used.

## HP-52 (2026-12-06)

- Debug Hushpad, started by `tools/checks.ps1 -Only move` and the regression runs of `manage`, `library`, `panel` and `open`, was stopped each time by Stop-App, by PID. No hushpad process is left.
- A temporary debug log at C:\working\dbg.log was written while finding why the first drag did nothing. The code that wrote it is removed, and the log was deleted in the same session (a file this task made, not a project file).
- The sample vault in %TEMP%\Hushpad-sample is recreated on every run, so it stays.
- No other files, emulators or ports were used.

## HP-53 (2026-12-06)

- Debug Hushpad, started by `tools/checks.ps1 -Only search` and the regression runs of `library`, `panel`, `open`, `manage`, `move` and `close`, was stopped each time by Stop-App, by PID. No hushpad process is left.
- The sample vault in %TEMP%\Hushpad-sample is recreated on every run, so it stays.
- No other files, emulators or ports were used.

## HP-54 (2026-12-06)

- Debug Hushpad, started by `tools/checks.ps1 -Only locklib` and the regression runs of `panel`, `search`, `move`, `manage`, `open` and `library`, was stopped each time by Stop-App, by PID. No hushpad process is left.
- A temporary trace file, hp54.log in %TEMP%, and probe scripts in %TEMP% were scratch work. The trace code is removed from the source.
- The check holds the sample vault's index.nm open for a moment and releases it in a finally block.
- The sample vault in %TEMP%\Hushpad-sample is recreated on every run, so it stays.
- No other files, emulators or ports were used.

## HP-75 (2026-12-06)

- Debug Hushpad, started by `tools/checks.ps1 -Only findpaint` (three runs, one with the fix temporarily reverted as a negative control), was stopped each time by Stop-App, by PID. No hushpad process is left.
- The reverted line in `src/editor.rs` was restored from a copy in %TEMP% (editor.rs.bak) before the commit.
- The sample vault in %TEMP%\Hushpad-sample is recreated on every run, so it stays.
- No other files, emulators or ports were used.

## HP-79 (2026-12-06)

- Debug Hushpad, started by `tools/checks.ps1 -Only panellook,panellookhc` and the regression runs of `panel`, `open`, `manage`, `move`, `search`, `locklib` and `library`, was stopped each time by Stop-App, by PID. No hushpad process is left.
- Screenshots hp79-*.png in %TEMP% were scratch output of the checks and stay there.
- The NM_FORCE_HC variable is set only inside the `panellookhc` check and removed in a finally block.
- The sample vault in %TEMP%\Hushpad-sample is recreated on every run, so it stays.
- No other files, emulators or ports were used.

## HP-59 (2026-12-06)

- Removed the blanket `#![allow(dead_code)]` from nine src/editor files and the three `#[allow(dead_code)]` items in src/vault.rs and src/clipboard.rs, then removed or test-gated what the compiler flagged: `CaretState::click`, `Row::end` and `Sealed::len` were deleted; `Buffer::capacity`, `Document::picture_count`, `History::can_undo`, `can_redo` and `len` are now `#[cfg(test)]`. These are source edits, kept in git, so nothing went to the archive.
- Removed the unused `Win32_UI_Controls_RichEdit` feature from Cargo.toml. To bring it back, add the line to the windows features list.
- Reworded six comments that still named RichEdit and deleted the "nothing calls this until HP-32" notes.
- Kept on purpose: the debug-only NM_FORCE_HC switch and the uxtheme ordinal 135/136 menu call (D-029), and examples/hp2_spike.rs with its dev-dependency (HP-2 evidence).
- Debug Hushpad, started by `tools/checks.ps1 -Only clipboard,wrap,tasks,findpaint,panel,open`, was stopped each time by Stop-App, by PID. No hushpad process is left. The sample vault in %TEMP%\Hushpad-sample is recreated on every run, so it stays.
- README line 72 still describes RichEdit; HP-60 owns the README numbers and text.
- No other files, emulators or ports were used.

## HP-60 (2026-12-06)
- Nothing needed cleaning. The release exe was started from `target/release` against a scratch `APPDATA` folder (`%TEMP%\hp60-appdata`, left in place, holds an empty first-run vault) and stopped by its PID. No hushpad process is left. No emulator, port or archive was used.

## HP-61 (2026-12-06)
- Built `installer\Output\hushpad-setup-1.0.0.exe` (unsigned, git-ignored) with `tools\build-installer.ps1`. It is a build output the signing and release steps will replace, so it stays. The older `hushpad-setup-0.1.0.exe` in the same folder was already there and is untouched.
- Debug Hushpad windows started by `tools\checks.ps1` were stopped by the script, by PID. No hushpad process is left. The sample vault in %TEMP%\Hushpad-sample is recreated on every run, so it stays.
- Alt was found held down after the `shortcut` check, which broke every later keyboard check. The script now releases it, and I released it by hand once with a key-up event. Nothing was moved or deleted.
- No emulator, port or archive was used.

## HP-93 (2026-12-06)
- Nothing needed cleaning. The debug exe was started three times (one against a test mutex held by a PowerShell process, two as a normal pair) and each was stopped by its PID. The test mutex was released. No hushpad process is left. No emulator, port or archive was used.

## HP-82 (2026-12-06)
Nothing set up for testing; docs-only change. No processes started, nothing moved.

## HP-85 (2026-12-06)
Nothing set up for testing. Only Cargo.lock and docs changed; no processes started, nothing moved.

## HP-90 (2026-12-06)
- Nothing needed cleaning. The task added unit tests only. No process, port, emulator or archive was used.
## HP-91 (2026-12-06)
- Nothing needed cleaning. Only unit tests and a release build ran, with temp vaults the tests remove. No app was started, and no port, emulator or archive was used.

## HP-92 (2026-12-06)
- Nothing needed cleaning. Only unit tests and a release build ran, with temp vaults the tests remove. No app was started, and no port, emulator or archive was used.

## HP-86 (2026-12-06)
- Nothing needed cleaning. The task added a unit test only. No process, port, emulator or archive was used.
## HP-88 (2026-12-06)
- Started one debug `hushpad.exe --sample` (PID 78540) to check the DLL search change, then stopped it by PID. It used a throwaway temp vault. No port, emulator or archive was used.

## HP-83 (2026-12-06)
- Started one debug `hushpad.exe --sample` (PID 36256, plus an earlier one, PID 85636, that found no window) to post forged messages, and stopped both by PID. A throwaway script lives in the session scratchpad only. No port, emulator or archive was used.
- For the live drop check, started one more debug `hushpad.exe --sample` from this checkout (PID 5660) and stopped it by PID. Test PNGs and a text file are in the session scratchpad only.
## HP-89 (2026-12-06)
- Nothing needed cleaning. Only a release build and unit tests ran. No process, port, emulator or archive was used.

## HP-81 (2026-12-06)
- Started debug `hushpad.exe --sample` through `tools\memscan.ps1` about 30 times and `tools\checks.ps1` three times (recovery, passwords). Each run stopped its own process by PID. Throwaway temp vaults only (`%TEMP%\Hushpad-sample`, `%TEMP%\hushpad-checks-recovery-*`, left in place for the archive-never-delete rule). No port, emulator or Docker container was used.
- Made a detached worktree `C:\working\_hp81-base` at the start commit to run the `recovery` check on the unchanged code. It failed the same way there (`vault.json` missing in the copied sample vault), so that failure is not from HP-81. Moved to `C:\working\_archive
ote master\HP-81\_hp81-base`, then `git worktree prune`. Bring it back with `git worktree add --detach C:\working\_hp81-base 6813c7e`.

## HP-84 (2026-12-06)
- Nothing set up outside the build. The test opens one message box on a test thread and closes it. No process, port, emulator or file was left behind.

## HP-87 (2026-12-06)
- Nothing set up outside the build. The `rollback` unit test writes one value under `HKCU\Software\Hushpad.Debug` and deletes it. No process, port or file was left behind.

## HP-95 (2026-12-06)
- Started debug `hushpad.exe` through `tools\checks.ps1` twice (one `-Only` run of five checks, one full run). Each run stopped its own process by PID and no hushpad process was left. The script left its usual throwaway folders in `%TEMP%` (`Hushpad-sample`, `hushpad-checks-recovery-<time>`, `hushpad-checks-export-<time>`) and the `hp79-*.png` screenshots, in place under the archive-never-delete rule. No real Hello prompt was raised: the recovery check no longer enters the right key, which re-enrolls Hello. No port, emulator or container was used.

## HP-61 by-hand run (2026-12-06)
- Seth's real vault `%APPDATA%\Hushpad` (two test notes, 1,972 bytes) predated note-password escrow, so `human.password-hello` could not set a password without a recovery-key unlock. At Seth's request the folder was moved, not deleted, so setup makes a fresh vault: `Move-Item "$env:APPDATA\Hushpad" "C:\working\_archive\note master\HP-61\Hushpad-vault-2026-12-06"`. To bring it back, exit Hushpad, move any newer `%APPDATA%\Hushpad` aside, then run `Move-Item "C:\working\_archive\note master\HP-61\Hushpad-vault-2026-12-06" "$env:APPDATA\Hushpad"`. Its Windows Hello key and its `Index-...` value under `HKCU\Software\Hushpad` were left in place.
- The installer run's restore step put the wrong backup back: `Desktop\Hushpad-backup` already held an older vault from 16 October, so `Copy-Item` nested the new backup inside it and the restore brought back the October vault, whose Hello copy no longer matched. The mixed folder was moved, not deleted: `Move-Item "$env:APPDATA\Hushpad" "C:\working\_archive\note master\HP-61\Hushpad-vault-mixed-restore-2026-12-06"`. Today's vault was copied back from `Desktop\Hushpad-backup\Hushpad`. The Desktop backup folder was left as it was.
## HP-97 (2026-12-06)
- Started the debug hushpad.exe with --sample once to press Ctrl+Alt+D with real key events, then stopped it by PID. No hushpad process, port or file was left behind. The real vault in %APPDATA%\Hushpad was not touched.
## HP-77 (2026-12-06)
Nothing needed cleaning. No processes, files or installs were left by this task.
## HP-78 (2026-12-06)
- Nothing needed cleaning. The task ran only `cargo test` and `cargo build --release`, started no app, port or emulator, and left no scratch files.
## HP-71 (2026-12-06)
- Nothing needed cleaning. Only a debug and release build and unit tests ran. No process, port, emulator or archive was used.

## HP-65 (2026-12-06)
Nothing needed cleaning. No processes, files or installs were left by this task.
## HP-69 (2026-12-06)
- Nothing needed cleaning. Only `cargo test` and `cargo build --release` ran. No app, process, port, emulator or scratch file was used.
## HP-98 (2026-12-06)
- Nothing needed cleaning. Only `cargo build`, `cargo test` and `cargo build --release` ran. No app, process, port or scratch file was used.
## HP-68 (2026-12-06)
- Nothing needed cleaning. Only `cargo build` and `cargo test` ran. No app, process, port or scratch file was used.
## HP-99 (2026-12-06)
- Nothing needed cleaning. Only `cargo build --release` and `cargo test` ran. No app, process, port or scratch file was used.
## HP-64 (2026-12-07)
- Nothing needed cleaning. Only `cargo build`, `cargo test` and `cargo build --release` ran. No app, process, port or scratch file was used. The patch scripts are in the session scratchpad outside the repo.
## HP-94 (2026-12-07)
Nothing needed cleaning. The task ran only `cargo build`, `cargo build --release` and `cargo test`, started no app, port or emulator, and left no scratch files.
## HP-62 (2026-12-06)
- The tabpanel and passwords checks started debug Hushpad instances; each was stopped by its PID when the check ended, and none is running. Check results went to a scratch file in %TEMP% (hp62-results.md), nothing in the repo. Nothing else to clean.

## HP-100 (2026-12-06)
- Nothing needed cleaning. Only `cargo build --release` and `cargo test` ran. No app, process, port or scratch file was used. The patch script sat in the session scratchpad outside the repo.

## HP-76 (2026-12-06)
- tools/checks.ps1 started debug Hushpad instances and stopped each by its PID. None is running. Results lines went to docs/check-results.md. Nothing else to clean.

## HP-63 (2026-12-06)
- memscan.ps1 started the debug Hushpad on the sample vault and stopped it by PID at the end. None is running. Nothing else to clean. Scratch output stayed in the session scratchpad.
## HP-101 (2026-12-07)
- Nothing needed cleaning. Only `cargo build`, `cargo build --release` and `cargo test` ran. No app, process, port or scratch file was used.

## HP-102 (2026-12-07)
- Nothing needed cleaning. Only `cargo build`, `cargo test` and `cargo build --release` ran. No app, process, port or scratch file was used.
