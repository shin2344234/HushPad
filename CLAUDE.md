# Hushpad

## Where things are
- `SCOPE.md`: the v1 fence. Source of truth for what is in and out.
- `docs/PRD.md`: features, user flows, acceptance criteria.
- `docs/ARCHITECTURE.md`: stack, components, data model, integrations.
- `docs/DECISIONS.md`: why things are the way they are. Check before re-deciding something.
- `docs/RISKS.md`: known risks and spikes.
- `docs/idea/interview-log.md`: raw interview transcript from /grill. Read only when asked.
- `docs/adopt/inventory.md`: what the app does today, with evidence, and a code map per feature.
- `docs/adopt/sources.md`: the design docs /adopt read.
- `docs/manual-checks.md`: checks that need a person at the keyboard.
- `backlog/`: all tasks (Backlog.md). The only place work is tracked.

## Security review (D-014)
- The v1 security review runs only on Seth's other Claude account, the one with CVP access, using Opus 5.5 (changed from Mythos on 6 December 2026). This account has no CVP access.
- Never run that review here, and never write or edit a report in `docs/security/` as if it were that review. When a task needs it, stop and ask Seth to run it from the CVP account.
- Turning a finished report's findings into tasks, and fixing them, is fine here.

## Keep it small (P9.14)
- Write the simplest code that meets the criteria. No new crate or crate feature without asking Seth.
- Every task keeps exe size and memory in mind. The pre-review cleanup pass and `docs/size-report.md` compare the v1.0 candidate with the baseline measured before F31 work.

## Building and testing
- `cargo build --release` and `cargo test`. Debug builds use `%APPDATA%\Hushpad.Debug`, never the real vault.
- `cargo build`, then `tools\memscan.ps1` and `tools\hotkey-timing.ps1` drive the debug sample vault.

## Task workflow (read every session)

Before doing anything:
1. Run `backlog instructions overview` once per session if you have not already.
2. Check `backlog task list -s "In Progress"`. Resume that task if one exists.

Rules:
- Work on exactly ONE task at a time. Set it to In Progress when you start.
- Read only the docs sections and code files the task needs. Do not scan the whole repo for "context".
- If a request is not covered by the current release's IN list in SCOPE.md (`vN: IN`), stop and
  say so. Do not build it.
- If `docs/adopt/inventory.md` exists, its code map says which files implement each feature.
  Read those instead of searching.
- Ideas, nice-to-haves, and refactors you notice become a new task titled "[LATER] <idea>".
  Do not implement them.
- If you need to make a design choice the docs do not cover, ask, then record it in docs/DECISIONS.md.
- A task is done only when every acceptance criterion is verified (run it, test it, build it)
  and the Definition of Done is met. Then mark it Done with a short note of what changed.
- If a task turns out bigger than about half a day of work, split it and ask before continuing.

<!-- BACKLOG.MD GUIDELINES START -->
<!-- backlog.md-instructions-version: 1.57.4 -->
<CRITICAL_INSTRUCTION>

## Backlog.md Workflow

This project uses Backlog.md for task and project management.

**At the beginning of each conversation in this project, run `backlog instructions overview` before answering or taking action. Re-read it only if you have not read it yet in the current conversation.**

Use the overview to decide whether to search, read, create, or update Backlog tasks.

Before task lifecycle actions, read the matching detailed guide:
- `backlog instructions task-creation` before creating or splitting tasks
- `backlog instructions task-execution` before planning, changing status or assignee, adding a plan or implementation notes, or implementing task work
- `backlog instructions task-finalization` before checking acceptance criteria, writing final summaries, or moving tasks to terminal statuses

Use `backlog <command> --help` before running unfamiliar commands. Help shows options, fields, and examples.

Do not edit Backlog task, draft, document, decision, or milestone markdown files directly. Use the `backlog` CLI so metadata, relationships, and history stay consistent.

</CRITICAL_INSTRUCTION>
<!-- BACKLOG.MD GUIDELINES END -->
