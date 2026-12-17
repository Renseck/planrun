# P16: failures say why — design

Status: approved 2026-12-17 (Rens: "generate the plan"), with the recommended answers to Q1–Q4.
Date: 2026-12-08, renumbered 2026-12-17. Base: `main` at `cfbf3e3` (0.4.2: the zero-commit
generate fix, D115, which took D115 and 0.4.2; installed: 0.4.1).

## 1. Scope

P16 has three candidates: the oldest backlog bug ("A mismatch without its reason"), (b) "a gate
line that crashes only under the replay" and (c) "a failing gate's output is lost". (a), "a
script outside the repository cannot be classed", is design only (§6).

Before writing this, both bugs were investigated (§2). The findings change the scope:

- **(b) is closed without a code change.** It is the failing RAM, not planrun (§2.1).
- **The mismatch bug has a cause, and it is not the suspected one.** Two defects: a journal
  defect and a commit-check defect (§2.2).

So P16 covers three changes, in this order:

| Task | What | Decision |
|---|---|---|
| P16-T1 | A mismatch records its reasons in the journal | D116 |
| P16-T2 | The commit check reads the disk after the commit script | D117 (amends D79) |
| P16-T3 | `generate` keeps a failing script's full output | D118 |
| P16-T4 | Version 0.4.3 (Q1) | — |

**Why this order:** T1 is the bug's own fix and the smallest. T3 writes a file whose header
uses T1's reason text. T2 changes a decision (D79), so it is reviewed on its own commit. Every
task leaves the gate green.

## 2. Findings

### 2.1 (b): the 0xC0000005 exits were the failing RAM

**Reproduction attempts.** A DevReady scratch (`DevReady-2026-12-08-repro-audit-av`) at the
plan's base `5880a7f`, with planrun 0.4.1, the installed binary:

1. One task (D128-T1's tree) with the audit line as its gate: `verified=yes`, and the audit
   passed.
2. Three tasks (D128-T1 to T3, cherry-picked from the 1.28.0 scratch), with the T3 gate as it
   was when it crashed: the audit line first, then the claude, guards and graph suites. Result:
   `verified=yes`. The audit (L2140) passed, and `r/` was empty afterwards.

The T3 tree that crashed (`aeb5f4d`) differs from attempt 2's T3 (`c3e4347`) in one line of
`CLAUDE.md`. So the content is the same.

**The event log** (Application, 2026-12-08, local time):

- 17:13:24 onward: `powershell.exe` 5.1 crashes, `clr.dll`, `c0000005`. Also over 1,100
  `MoAppCrash` events from unrelated store apps.
- 17:35:49: `pwsh.exe` terminated in `RuntimeHelpers.CompileMethod` (a JIT failure, .NET
  Runtime event 1026). This is the first audit crash: `generate` reported it at 16:35:53Z.
- 17:36:32: `pwsh.exe` terminated by "an internal error in the .NET Runtime", exit code
  `0x80131506` (event 1023). This is the `--resume` crash: `generate` reported it at 16:36:35Z.
- 17:49:54: another `pwsh.exe` internal .NET Runtime error.
- 17:57:33: five `BlueScreen` reports, bugcheck `0x1A` (MEMORY_MANAGEMENT), parameter
  `0x41790` (a corrupted page table).

**Conclusion.** Both audit crashes fall inside a 45-minute period of machine-wide memory
corruption that ended in a bugcheck. "Same step twice" was two starts 40 seconds apart in that
period, so it does not show a planrun cause. No difference between the replay's process start
and a direct start was needed to explain the crash, and none showed up in two clean replays.

**What remains is (c).** The crash output was lost. With D118 the next one leaves its output
behind.

### 2.2 The mismatch without its reason

The backlog suspected the literal `...` and the backticked fragments of the prose `Expected:`
line. That cannot be the cause: a prose expectation never makes a mismatch. It adds
`Reason::Prose`, a confirmation (`expect.rs` `reasons`).

**The journal** (`DevReady/.git/planrun/2026-11-30-effects-contract.jsonl`, records 48-52)
shows the cause:

- The action is `kind: "commit"`: the step's whole block is one commit script (the generator,
  `-Check`, the guards under both shells, `git add`, `git commit`).
- Its `action-start` journals `expect` with `module/DevReady/devready-effects.json` at
  `"blob": null`. The file was absent when the Commit started, because this same script
  generates it.
- The script committed the new file. `commit_problem` (`runner/task.rs`) then compared the
  commit's tree with the start snapshot and found a mismatch: "the commit does not hold the
  task's files as they were: module/DevReady/devready-effects.json". The question showed this
  as `MISMATCH (Exited(0))`.
- The `answer` record says only `"question": "mismatch"`. The `action-end` record has
  `outcome: failed`, `status: Exited(0)` and the output's tail. Neither holds the reason.
- The retry re-ran the commit script. The second `action-start` journals the blob now on disk
  (`262c751…`). `git commit` then had nothing to commit, so HEAD did not move: another
  mismatch, which Rens accepted. This is the backlog's "Retry re-runs a non-idempotent script",
  seen from the other side.

**Two defects:**

1. **The journal.** No record says which expectation missed or why (T1).
2. **The check.** D79 compares the commit with the disk *when the Commit started*. When the
   commit script itself writes a task path (a generator, `cargo fmt`), the commit holds the
   new blob, which is what it should hold, and the check calls that a mismatch (T2).

Hand-written superpowers plans put the generator in the commit step. Generated plans (D105)
never do: their commit scripts only stage and commit. So the check defect hits hand-written
plans, and it can come back with any plan that commits in the same block that writes.

## 3. D116: a mismatch records its reasons (P16-T1)

**Change.** The journal's `answer` record gets an optional `why: [string]` field. It holds the
lines the question showed under `MISMATCH (...)`, the same text: `mismatch_line` for each
`Mismatch`, then the commit problem, if any (`runner/script.rs`). The field is written for
`question: "mismatch"` only, and left out when empty (`skip_serializing_if`). Reading an older
journal without it still works (`#[serde(default)]`). The journal's `v` stays 1: the field is
additive and optional, as `repo` on `action-start` was (D101).

**Why `answer` and not `action-end`.** A mismatch is a question. The reasons belong to the
question, and a retry asks again with new reasons. `action-end` records the attempt's outcome
for every action kind, most of which have no mismatch.

**The gate question too.** The gate's reasons are already journaled (`gate-override`). Nothing
changes there.

**Where it shows.** The journal is the record. Of the readers, only the TUI run view's event log
renders answers (`planrun-tui/src/run.rs`, "answered mismatch: retry"). It gets the `why`
lines under that line. `planrun status` and History show no answers today, and P16 adds none.

**Tests.** A runner test (`crates/planrun-exec/tests/runner.rs`): a gated script whose expected
line does not appear, and a commit script that writes a task path (before T2: a mismatch), each
answered `retry` then `quit`. The journal's `answer` records hold the expected `why` lines. A
journal unit test reads a v1 `answer` record without `why`.

## 4. D117: the commit check reads the disk after the commit script (P16-T2)

Amends D79.

**Change.** A Commit counts as made when HEAD moved by exactly one commit on the HEAD before it
and that commit's tree holds the task's paths **as they are on disk when the commit script
ended**. Absent paths stay absent. The `action-start` snapshot stays as it is: it is journaled,
and resume uses it to tell whether the Commit started. Before `commit_problem` runs,
`commit_expect` hashes the task's paths again. The commit is compared with that snapshot.

**The reason names both sides.** When a path differs, the problem line names it with the
commit's blob and the disk's: "`<path>` is `<commit blob or absent>` in the commit and
`<disk blob or absent>` on disk". The old wording named only the path.

**What still fails:**

- A commit script that leaves a task path changed but uncommitted (it staged too little).
- A script that changes a task path after its `git commit`.
- HEAD that did not move, or moved by more than one commit.

D79's intent was to catch these cases. The start snapshot only stood in for "the disk", and it
is wrong exactly when the script writes.

**Resume (D77).** For a Commit that was running, resume compares HEAD with the disk as it is
now. That was already the disk after the script, so resume and the live run now apply the same
rule.

**Generated plans (D104).** These are unaffected. The blob gate runs before the commit, and a
generated commit script only stages.

**Tests.** A runner test: a commit script that runs a generator (it writes a task path),
stages and commits now passes. A script that writes the path after `git commit` is a mismatch
whose reason names both blobs. The existing D79 tests keep passing: a gated script with `$gate`
unset, HEAD not moving, and two commits. An e2e run (`tests/run.rs`) of a synthetic superpowers
plan whose commit step generates its file. The synthetic corpus gains no new format, so no new
snapshot plan is needed.

## 5. D118: `generate` keeps a failing script's output (P16-T3)

**When.** In the replay, every script (gate line, commit or derived command) that ends the run
as a failure. That is a `Mismatch` question, a session that died, or a stop through
`GenerateUi::stop` while that script's output is current. Passing scripts keep only their
summary lines, as now.

**Where.** `<scratch>/kept/`, beside `clone/` and `r/`. D114 removes `r/<8 hex>`; `kept/`
outlives it. `planrun scratch prune` removes it with the scratch. Nothing goes into the
repository (hard rule 6: the scratch area is planrun's own).

**The file.** `<yyyyMMdd-HHmmss>-<task id>-s<step>-a<action>.log`, UTF-8, LF:

```
planrun <version> generate <base>..<head>, scratch <stem>, run <8 hex>
task <id>, step <n>, action <n>: <the command's first line>
status: Exited(-1073741819)
why: exit: expected Success, got Exited(-1073741819)
---
<every output line, stderr lines prefixed "! ">
```

The `why` lines are T1's text.

**Bounds.**

- Per file: at most 1 MiB. Past that, the first 64 KiB, a line `… <n> lines left out …`, then
  the last 960 KiB, cut at line boundaries. The tail is where a test summary is.
- Per scratch: at most 20 files. When a new file would be the 21st, the oldest by name goes
  first. So a scratch holds at most about 20 MiB of kept output, and normally a few KiB.

**Retention rule (D118).** Kept output lives as long as its scratch: until
`planrun scratch prune`, which removes the scratch. It is never removed by a later `generate`,
not by a passing resume either. That is the case (c) lost: a failure, then a passing resume.
Only the 20-file cap removes files, oldest first.

**Summary.** For each file written, `generate` prints `planrun: kept <path>` on stderr after
the error line. The JSON verdict gets `kept: [path, …]`, left out when empty. The schema stays
1: the field is additive. The `planrun-generate` skill tells the agent to read the kept file
before it reruns or resumes.

**Logs the plan names.** These are not in P16. The case at hand (DevReady's suites) prints its
failing case to stdout, which the kept file now holds. A suite's own log folder is removed by
its harness. Copying logs needs a prose field (`logs = [globs]`) and a size rule of its own.
Revisit if a kept file ever lacks the answer (Q3).

**Tests.** Unit tests: the file name, the header, the 1 MiB cut (first and last parts at line
boundaries, the elision line) and the 20-file cap. E2e tests (`tests/generate.rs`): a failing
gate leaves one kept file with the full output and the `kept:` line, and the JSON has `kept`. A
failing run, then a fixed commit and a passing `--resume` with `--keep-run`: the kept file is
still there, and `r/` is empty (D114 unchanged). A passing run keeps nothing.

## 6. (a): a script outside the repository (design only, not in P16)

**Problem.** `pwsh -NoProfile -File <absolute path> …` has no class under
`--auto read,build,modify`. A repo-file class refuses an absolute path (`policy/repo.rs`
`pwsh_form`, D101) for good reasons: the path is machine-specific, and the repo file is keyed
by repository, not by machine. The replay then cannot run a derived step that uses it.

**Options:**

1. **Allow absolute paths in repo-file classes.** Rejected. The plan text would carry
   `<marketplace>`, which is not a path. A class for a script outside the repository says
   nothing about what that script does to the repository.
2. **A derived step the replay does not run: `replay = false` in `prose.toml`.** The run takes
   the derived paths' blobs from the commit instead of running the command. The plan keeps the
   command as a step for Rens, under its own class, and the run asks there because it is
   destructive. The verdict lists the step as "not replayed", and the plan's "How this plan was
   verified" says so. This is the same trust as a skipped command (`skip`, D105), applied to a
   derived step.
3. **A pre-task by hand.** That is what DevReady did (Rens' `5880a7f`). It is right when the
   step belongs before the plan anyway, as vendoring does.

**Recommendation:** option 2, in a later phase, when a second case appears. Option 3 covers the
only case so far. Option 2 touches `prose.rs`, `build.rs`, the verdict and D105's derived-step
rule, which is more than "small".

## 7. Not in P16

- **Retry re-runs a non-idempotent script.** It is related: the mismatch case's retry hit it.
  T2 removes that case's first mismatch, so its retry no longer happens. The general question
  (warn before retrying a script that commits, or offer "mark done") stays in the backlog.
- The other open items of the P15 handover.

## 8. Docs and backlog

- `docs/decisions.md`: D116, D117 (amends D79; D79 gets an "Amended by D117" line), D118.
- `docs/roadmap.md`: a P16 section. In the Backlog, the mismatch entry is removed (fixed). (b)
  is removed, with a one-line note in P16's section: closed as the failing RAM, evidence in
  this spec §2.1. (c) is removed (fixed). (a) stays, pointing at §6.
- `docs/architecture.md`: the kept folder beside `r/` in the scratch layout.
- The `planrun-generate` skill: `kept:` and reading the kept file first.
- A handover `docs/handovers/2026-12-xx-p16-to-p17.md` at the end.

## 9. How the plan is made

The workflow is as for P13-P15. The commits go in a planrun scratch, one per task, each with
the gate green: fmt, clippy, test, also with `e2e` and `conformance`. Then `prose.toml`,
`planrun generate <base>..HEAD --scratch <stem> -o docs/plans/<stem>.md`, `planrun check` and
a dry run. The binary that generates is built from the scratch head and run from outside
`target`.

## 10. Open questions for Rens

- **Q1. Release at the end of P16?** Yes, as T4 (version only): 0.4.3, since 0.4.2 is the
  zero-commit generate fix (D115).
- **Q2. D117 changes when a commit counts as made.** Recommendation: accept. The alternative
  keeps D79 and journals the reason only (T1). The bug would then stay for any plan that
  commits in the block that writes, and every superpowers plan with a generator in its commit
  step would hit it.
- **Q3. Copy the log files a plan names into `kept/`?** Recommendation: not now (§5). Revisit
  if a kept file ever lacks the answer.
- **Q4. The repro scratch `DevReady-2026-12-08-repro-audit-av`.** Recommendation: remove it
  with `planrun scratch prune` once the review seat has accepted §2.1. It holds no run folder.
