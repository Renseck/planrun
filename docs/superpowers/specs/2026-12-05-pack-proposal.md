# Proposal: `planrun pack`, plans generated from verified commits

Status: proposal, for review by DevReady's owner and reviewer. Not a design spec yet: once it is
approved, the spec and the implementation plan follow in the planrun repository.

Date: 2026-12-05. planrun 0.2.3; DevReady 1.25.0 (M6 done, M7 in progress).

## 1. Summary

Today a plan is written as a Markdown copy of work that already exists. Claude builds and
verifies the change in a scratch clone, then writes it out a second time as a plan: full file
contents, `git diff` blocks, blob ids, Files lists, the gate and commit blocks, and `Expected`
lines copied from real runs. Rens reviews the copy, and planrun parses it back into the same
commits.

`planrun pack` makes planrun write that copy. It reads a range of verified commits plus a short
prose file written by Claude, and emits the plan. Before it writes anything, it proves the plan
round-trips: the plan parses, it dry-runs on a fresh worktree at the base, and, when replayed,
each task produces the tree of its source commit.

For DevReady's MOONSHOT this replaces most of the M5 "planrun seam". M5 assumes Claude writes
plans by hand and adds checks to catch the errors. pack removes the hand-writing, so most of
those checks are no longer needed (section 6).

## 2. The problem, with evidence

Both projects already work this way, each with its own one-off tooling.

**planrun's own plans.** The P10 plan says it "was generated from that history (full contents
from `git show`, exact diffs from `git diff`, blob ids from `git rev-parse`). It was **not**
replayed by planrun" (`planrun/docs/plans/2026-11-30-p10-devready-effects.md`, "How this plan
was verified"). After execution, the handover compares patch-ids of the executed and the scratch
commits by hand. The phase plans are 2,137 to 14,825 lines long (`docs/plans/`).

**DevReady's plans.** The repo-aware plan says the code "was written and tested in a scratch
clone … this plan inlines those files verbatim (a generator wrote every Create block from the
tested files)", and "a script applied every Create and edit of this plan, in order, to a fresh
clone … (39 minutes) … The replay's tree equals the tested tree"
(`DevReady/docs/superpowers/plans/2026-12-04-repo-aware.md`, "Verified"). The same section
says `planrun run` could not do the replay, because the suites and the generator are classed
Destructive and a typed yes needs a terminal. December's DevReady plans are 1,334 to 4,336
lines long.

What this costs:

- **The code is written twice.** Once in the scratch clone, where the work happens, and once
  as plan text. The second copy adds nothing that git does not already hold.
- **The generator and the replay script are rebuilt for each plan, in each project.** That is
  one-off tooling, not maintained or tested.
- **Hand-written plan text causes the bugs.** planrun's first backlog bug (a mismatch reported
  without its reason) came from a hand-written `Expected:` line with a literal `...` and
  backticked fragments.
- **A review change means regenerating the plan.** The review lands as a fixup commit in the
  scratch history, then thousands of lines are produced again and checked again.
- **Proof of the round trip is manual.** Patch-id comparison in planrun, a custom replay in
  DevReady.

## 3. The feature

```
planrun pack <base>..<head> --prose <file> -o <plan.md> [--replay]
```

### 3.1 Inputs

- **The commit range.** One commit per task, subject `<task id>: <title>` (`P11-T3: …`,
  `M7-T2: …`). The commits are the single source of what the plan changes.
- **The prose file**, written by Claude: everything git cannot know. The plan's title, goal,
  base note, stated decisions and environment. For each task: its goal, its targeted verify
  commands, its Manual steps, and any derived changes (3.3). An illustrative shape (the spec
  settles it):

```toml
title = "planrun P11 — pack"
goal = "…"

[[decisions]]
text = "…"

[tasks."P11-T1"]
goal = "…"
verify = ["cargo test -p planrun-parse"]
manual = ["Manual step, by hand: …"]

[[tasks."P11-T2".derived]]
run = "replace 'OldName' 'NewName' -Path crates -All"
paths = ["crates/**"]
```

### 3.2 What pack emits, per task

1. **Files:** from `git diff --name-status` of the task's commit.
2. **File steps:** full contents for a new file or a file under about 300 lines; otherwise the
   real `git diff`, with real `index` lines. This is the rule planrun's `docs/plans/README.md`
   already states.
3. **Verify and gate steps:** pack checks out the commit in a temporary worktree and runs the
   task's verify commands and the gate. The real summary lines become the `Expected` blocks,
   with run times normalised to `…`. The rule "expected counts come from an actual run" stops
   being a convention and is enforced.
4. **Commit step:** the standard gated commit block with exactly the task's paths.
5. **Source record:** the plan records the head commit and each task's tree id.

### 3.3 Derived changes: a command instead of a diff

A rename across 40 files must not become 40 diffs: it is one `replace` (Rens' rule, enforced by
DevReady's plan-lint today). The prose file can declare that some of a task's paths come from a
command. pack runs that command on the parent commit in a temporary worktree. Only if the result
equals the commit's tree for those paths, byte for byte, does it emit the command instead of
the diffs. Otherwise pack refuses and names the paths that differ.

This is generic in planrun. It covers `replace`, `cargo fmt`, generators and anything else
deterministic. It also makes the claim honest: the plan does not just say the command produces
the change, pack has shown that it does. plan-lint's repeated-edit detection can run inside pack
as a warning: "these hunks look like one command; declare it".

### 3.4 The round-trip proof

pack writes the plan only after:

1. the plan parses with no error (`planrun check`'s rules, no Malformed, no Manual that was not
   asked for);
2. a dry run passes on a fresh worktree at `<base>`;
3. with `--replay`: the plan runs non-interactively in a temporary worktree, and each task's
   commit tree equals its source commit's tree.

Any failure means no plan, as planrun's existing rule D3 (no partial plans) already requires.
pack also prints a JSON summary of each task's verdict, which the eval judges and an MCP tool
can read.

### 3.5 At run time

- **Tree check.** After each Commit, `planrun run` compares the new tree with the task's
  recorded tree id and says whether they are equal, or shows the difference. This replaces the
  manual patch-id step after execution.
- **"Edited after pack" warning.** The plan carries a fingerprint of pack's output.
  `planrun check` warns when a packed plan was changed by hand, because the round-trip proof no
  longer holds for it.

### 3.6 What does not change

- planrun stays not an agent (D1). pack decides nothing: it writes commits out as a plan and
  records real output. There is no model anywhere in planrun.
- Patches still go through `git apply` with exact context (D20). pack's diffs come from git.
- Policy, the commit gate, the journal and resume are unchanged.
- The human still executes plans (MOONSHOT principle 4, §14 "no autonomous execution of plans").
  pack's replay runs only in a throwaway worktree, before the plan exists.
- Hand-written plans still parse and run. pack adds a way to make plans; it removes none.

## 4. What changes for Claude and for Rens

| Today | With pack |
|---|---|
| Claude writes the code in a scratch clone | Unchanged: this is the real work |
| Claude writes the code again as plan text, or rebuilds a generator | `planrun pack` |
| Claude copies `Expected` lines from runs | pack records them from runs it makes itself |
| Claude writes a replay script, or skips the replay | `pack --replay` |
| A review change: fixup commit, then regenerate and recheck the plan | Fixup commit, then `planrun pack` again |
| Rens compares patch-ids after the run | planrun reports the tree check after each Commit |
| Plan review reads thousands of lines of Markdown | The same plan, guaranteed consistent; the review can also read `git log -p base..head` plus the prose file |

Claude's plan-writing output drops from a full plan (1,300 to 15,000 lines here) to the prose
file, usually a few hundred lines.

**Teaching Claude.** planrun ships a Claude Code plugin made with the integration-kit
(`/integrate new`). It contains a skill that replaces the plan-writing part of
`superpowers:writing-plans` in repositories that use planrun:

1. build in a scratch clone, one commit per task;
2. write the prose file;
3. run `planrun pack`;
4. on a failure, fix the commits (fixup and autosquash) and pack again, never edit the plan;
5. stop and hand over.

It can expose `pack` and `check` as MCP tools with JSON results, plus evals scored by pack's
verdict.

## 5. Fit with the MOONSHOT

**Pillar G** aims to make "Claude writes a plan" and "Rens runs it in planrun" "one loop with no
gaps". pack closes the gap by removing the hand-writing in the middle: Claude builds, pack
writes, Rens runs.

**Principle 1**, "one source of truth, everything generated", now covers plans too: the commits
are the source and the plan is generated from them, as `functions`, the plugin and the hints are
generated from the docs.

**Principles 3 and 4** (preview then apply; the human executes plans) are kept: a packed plan is
reviewed and then run by Rens exactly as now.

**Pillar H** (self-improving integration) gets a stronger eval metric: "pack succeeded with the
round trip" is deterministic and covers both judges M5 proposed.

**M6** (timeline and gap mining) is a natural source of evidence: `gaps` can show how much
generator and replay code Claude hand-rolls per plan today, before and after pack.

**M7** (repo-aware) supports the replay: the repo file's `classes` (M7 slice 2, planrun 0.3.0's
planned D101) class a repo's own suites and generator as Build, not Destructive. That removes the
reason DevReady's replays could not use planrun (section 7.2).

## 6. What happens to each M5 item

| M5 item (MOONSHOT §8) | Status today | With pack |
|---|---|---|
| 1. `planrun check` in plan-gate | Open; blocked on machine-readable `check` output | **Replaced.** A packed plan cannot fail `check`. plan-gate guards packed plans instead: a hand Write or Edit to one (fingerprint mismatch) is denied with "change the commits, pack again". Hand-written plans keep the manual rule (`check` and a dry run before handover) |
| 2. One source for command classes | Done (planrun D100) | Unchanged |
| 3. Plan CI with DevReady semantics | Open | **Mostly absorbed.** pack runs every script and derived command for real on the commit's tree. A DevReady call that does not resolve fails there, and `replace` match counts are real output, not claims. A separate IDL check is not needed |
| 4. Journal as a timeline source | Open; was waiting on M6, which is done | Unchanged and unblocked. pack adds a per-task tree id the adapter can report: "executed tree = verified tree" |
| 5. Eval judges | Open | **Simplified.** One judge: pack's JSON verdict with the round trip |

Proposed text for DevReady's `docs/moonshot-backlog.md`, M5 section (for the reviewer to adjust):

```markdown
- 2026-12-05: planrun pack (planrun proposal `docs/superpowers/specs/2026-12-05-pack-proposal.md`)
  generates plans from verified commits and proves the round trip. Once it ships: item 1 becomes
  a plan-gate guard for packed plans, item 3 is absorbed by pack's replay, item 5's judge is
  pack's verdict. Item 4 stays as planned.
```

Proposed line for MOONSHOT §12, M5 row:

```markdown
| M5 | planrun seam: plans generated by `planrun pack` from verified commits; plan-gate guards packed plans; pack's verdict as the eval judge; journal as a timeline source | Every plan Claude hands over has already run |
```

## 7. Open questions for the review

1. **Plan format for DevReady.** DevReady plans are in planrun's `superpowers` format; pack
   writes `assay` first, the strictest format and the one planrun's own plans use. Once plans
   are generated, the format matters only for reading. Should DevReady switch to assay, or
   should pack also get a superpowers writer (a later phase)?
2. **Replay without a terminal.** pack's replay runs scripts non-interactively. Allowing
   everything is wrong: a script can still write outside the worktree (installing a module, for
   example). Proposed: Read, Build and Modify run; Destructive refuses the replay, unless a class
   from the repo file (D101) says otherwise. This needs its own planrun decision.
3. **Red steps.** DevReady plans keep TDD red steps ("All six red steps failed as written");
   planrun's own plans forbid them. A task as one commit cannot show a test failing before the
   code. Option: the scratch history has one commit per step, the prose file groups them into
   tasks, and pack records each red step's failure from a real run. Is that wanted, or do
   DevReady plans drop red steps?
4. **Where the packed-plan guard lives.** plan-gate is integration-kit runtime A
   (rens-claude-marketplace). The guard can be a kit feature, so every project gets it, or a
   project verdict (`Get-ProjectPlanVerdict`). Kit is proposed.
5. **The prose file's shape.** A TOML file (as in 3.1), commit-message trailers, or a Markdown
   skeleton with placeholders that pack fills. TOML is proposed: it is strict and easy for
   Claude to write.
6. **`--replay` by default.** It is the strongest proof, and it costs a full run (39 minutes for
   repo-aware). Proposed: on by default, with `--no-replay` for drafts.

## 8. Risks

- **A new surface in planrun.** pack needs git, the shells and the parser, which is planrun's
  layering rule D2: parse never executes, exec never depends on parse. Proposed: pack lives in
  the CLI, or in a new crate depending on model and exec, with the round-trip check in the CLI.
- **Output that differs between machines.** Summary lines can differ by platform or toolchain.
  pack records what it saw, and the run reports a mismatch as today. That is the same exposure
  as hand-copied lines, with less room for copying errors.
- **Line endings.** pack reads blobs from git, never the working tree. Working-tree copies can
  carry CRLF (a lesson from earlier planrun plans).
- **Hand edits after pack.** Mitigated by the fingerprint warning and the plan-gate guard.
- **Scope.** One planrun phase about the size of P7 (discovery), estimated from planrun's
  history, not measured. No new dependency is expected.

## 9. Decisions asked of the review

1. Approve pack as the direction for MOONSHOT M5 (section 6), so M5 items 1, 3 and 5 are not
   built in their hand-written-plan form.
2. Answer, or delegate to the spec, the open questions in section 7. Questions 1 to 3 change
   DevReady's own plans.
3. Agree on the order:
   1. planrun: pack for assay, with the round trip, JSON output, derived changes and the replay
      decision;
   2. DevReady: the skill and hints say "pack, don't write"; plan-gate guards packed plans; the
      eval judge is pack's verdict; the journal adapter (item 4);
   3. later: a superpowers writer, only if DevReady keeps that format.
