---
name: planrun-generate
description: Use when writing an implementation plan that Rens executes, including where superpowers:writing-plans would write one - this skill replaces its plan-writing part. Plans are generated from verified commits with planrun generate, never written or edited by hand.
---

# Plans are generated (planrun generate)

A plan is the Markdown form of work that already exists and already ran. Build and verify the
change in a scratch clone, one commit per task; `planrun generate` writes the plan from those
commits, runs it once at the base, and proves it reads back as what ran (D105). Rens' working
tree gets one file: the plan. The commands and their agent modes are in the planrun skill.

## The procedure

1. **The spec is approved first.** Brainstorm, write the spec, Rens reviews it. Nothing below
   starts before that.
2. **Make the scratch** in Rens' repository: `planrun scratch new <plan stem>`, where the stem is
   the plan's file name without `.md` (`2026-12-06-p13-claude-plugin`). It prints the clone and
   where the prose file goes.
3. **Implement in the clone only**, one commit per task, subject `<phase>-T<n>: <title>` (the
   repository's own phase ids: `P13`, `M8`, ...). Each task's tree passes the repository's gate.
   Review fixes are `git commit --fixup <task commit>` and `git rebase --autosquash`; never a
   merge or a loose fix commit.
4. **Write `prose.toml`** beside the clone: title, goal, intro, stated decisions, and per task its
   goal, notes and commands. Each task's last command sets `$gate = $LASTEXITCODE`. The schema is
   `crates/planrun-generate/src/prose.rs` in planrun's repository (D105). A file with control
   characters (CR, ESC) or binary content needs no `derived` entry: planrun writes its step and
   checks its SHA-256 (D123). Only a file over 1 MiB needs one.
5. **Generate**, in Rens' repository (`--scratch` also resolves from the clone, D121):
   `planrun generate <base>..HEAD --scratch <plan stem> -o <plan path> --json`.
   After a failed run, fix and run the same command again: the scratch's ledger reuses the
   leading tasks that passed (D122); `--fresh` reuses nothing. After a review fix of a passed
   plan: the same with `--since <plan path>`. After a crash, or a failed run generated with
   `--keep-run`: `--resume`; but after a corrupt build cache (a kept header that says
   `resumed`), generate without `--resume`. The run folder goes when the run ends (D114).
   A failed run prints `planrun: kept <path>` (JSON: `kept`): the failing script's full output.
   Read it before you fix, rerun or resume (D118). A refusal before the run lists every
   command that would stop it (`needs-question`, D119): fix them all, then generate again.
6. **Check and stop**: `planrun check <plan path>` must pass. Hand over the plan path, its line
   count and the verdict; Rens reviews and executes it.

## Rules

- Never write or edit a plan file by hand, not even a typo: change the commits or `prose.toml`
  and generate again. The plan guard denies a hand edit once per file per session (D111).
- A plan without code (release steps, manual steps, docs only) is a zero-commit generate:
  `<head>..<head>` with `commit = false` tasks in `prose.toml`.
- TDD happens in the scratch clone; a generated plan has no red steps.
- When `generate` refuses (a merge, a `fixup!` commit, a subject without a task id, a task without
  a command), fix the history or the prose file; never work around the refusal.
