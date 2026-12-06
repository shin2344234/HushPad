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

## HP-2 (2026-12-06)

The spike is `examples/hp2_spike.rs`, kept in the repo as an example target. The app build (`cargo build --release`, checked) does not compile it, and its extra `windows` features are dev-dependencies only. It starts no window and no app, only its own short-lived process, which exits on its own. Nothing was moved or removed. To archive it later, move the file to `C:\working\_archive
ote master\HP-2\examples\` and delete the `[dev-dependencies.windows]` block from `Cargo.toml`.

## HP-11 (2026-12-06)

Nothing needed cleaning. Only `cargo build` and `cargo test` ran, in this worktree. No processes were started and no files were moved.

## HP-12 (2026-12-06)

Nothing needed cleaning. Only `cargo build` and `cargo test` ran, in this worktree. No processes were started and no files were moved.

## HP-13 (2026-12-06)

Nothing needed cleaning. Only `cargo build` and `cargo test` ran, in this worktree. No processes were started and no files were moved.
