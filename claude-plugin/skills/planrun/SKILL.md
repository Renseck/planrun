---
name: planrun
description: Use when running, checking, inspecting or listing planrun plans, checking a plan before handing it over, or managing planrun scratch clones; lists every planrun command with its agent mode. For writing a plan, see the planrun-generate skill.
---

# planrun

planrun executes structured Markdown implementation plans against a git repository, task by task
and step by step: exactly what the plan says, nothing more. It is not an agent. Rens executes
plans; Claude builds, generates and checks them.

## Calling planrun

- planrun is one executable on `PATH` (`planrun.exe` on Windows); call it from any shell.
- A plan can be named instead of given by path: `planrun check p13` finds the one plan file whose
  name contains `p13` (`docs/plans/`, `**/superpowers/**/plans/`, `**/plans/` by default).
- `planrun <command> --help` shows a command's options and its agent line.
- No partial plans: a plan with any error is not run at all; `planrun check` lists the errors.

## Agent modes

- **safe**: run it when it fits the task.
- **dry-run-only**: run only the preview form (`run --dry-run`, `scratch prune` without
  `--apply`); show Rens the preview and the command that applies it.
- **interactive**: Rens runs it; give him the command.
- Under Claude Code, `planrun run` (without `--dry-run`) and `planrun resume` refuse (D110):
  plans are executed by Rens.

## Before handing a plan over

`planrun check <plan>` must pass; `planrun run --dry-run <plan>` shows what the run would do
against the working tree, script classes included. Report both results.

## Commands

Generated from planrun's clap tree and its agent lines (`planrun claude plugin`). Edit the
commands' help, not this list.

<!-- BEGIN GENERATED: planrun claude plugin (do not edit by hand) -->
- `planrun check [OPTIONS] <PLAN>` (safe): Parse and check a plan; print diagnostics and the coverage report. Writes nothing.
- `planrun show [OPTIONS] <PLAN> [TARGET]` (safe): Print the typed plan, or one task (`P1-T2`) or step (`P1-T2/1`, `P1-T2/intro`).
- `planrun run [OPTIONS] <PLAN>` (dry-run-only): Execute a plan in the git repository of the current directory, task by task. Only with --dry-run: plans are executed by Rens (D110).
- `planrun resume [OPTIONS] <PLAN>` (interactive): Go on with the plan's interrupted or stopped run (D14). Plans are executed by Rens (D110).
- `planrun status [OPTIONS] <PLAN>` (safe): What the plan's journal says: the tasks done, the one interrupted. Changes nothing.
- `planrun list` (safe): The plan files of the current directory's repository, with their formats and journals (D96, D97). Changes nothing.
- `planrun tui [PLANS_DIR]` (interactive): The TUI over the repository of the current directory (docs/tui-design.md, D84–D94).
- `planrun generate [OPTIONS] --scratch <SCRATCH> --output <OUTPUT> <RANGE>` (safe): Write a plan from a scratch's verified commits and its prose file, run it once in a worktree at the base, and prove it reads back as what ran (D105). Writes the -o plan into the working tree and the scratch area (D106), and runs the scratch's tasks under --auto read,build,modify (D105).
- `planrun scratch new [OPTIONS] <PLAN>` (safe): Clone the current directory's repository into the scratch area for a plan; writes nothing into the repository. Writes only the scratch area (D107).
- `planrun scratch list` (safe): Every scratch: its plan, state, size, base and origin. Changes nothing.
- `planrun scratch prune [OPTIONS]` (dry-run-only): Remove scratches, build caches included: a preview unless `--apply`; nothing is selected without a filter. Only without --apply.
- `planrun capabilities [OPTIONS]` (dry-run-only): What this planrun can do, as JSON; `--write` puts it beside the executable, where the integration-kit's plan-gate reads it (D108). Printing is the preview; --write is Rens'.
- `planrun update [OPTIONS]` (interactive): Install the latest GitHub release over this executable when it is newer (D83).
<!-- END GENERATED -->
