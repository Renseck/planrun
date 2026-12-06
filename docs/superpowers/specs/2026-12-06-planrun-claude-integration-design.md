# Design: planrun's Claude Code integration (the planrun plugin)

Status: revision 2, 2026-12-06, after the first review (B1, B2, S1, S2, N1 applied; section 19
maps them). Made with `/integrate new` (integration-kit 1.1.1).
Handover `2026-12-06-p12-to-p13.md`, open item 1. Implements the plugin layer of the pack proposal
(`2026-12-05-pack-proposal.md` 6.2-6.4) and the release order of the generate design, as changed by
the decisions below.

## 0. Decisions taken in the interview (2026-12-06)

| # | Decision | Rens' conditions (binding for this spec) |
|---|---|---|
| R1 | **Hook runtime B**: `planrun claude hook <hook>`, native. C9 prescribes it for a project that ships a binary; the marker is checked by planrun's own parser; about 30 ms instead of about 400 ms of pwsh per Write/Edit; the guard ships with 0.4.0 | (1) Meets the kit's hook contract as its conformance cases define it; the kit audit passes C1-C9. Where the contract is pwsh-specific, fix the kit first, never a planrun exception. (2) Fail open: no capability, an unreadable file or any internal error allows; a hook never exits with a blocking code. (3) Both guard checks live in planrun's plugin; nothing goes into the kit's runtime A plan-gate; DevReady keeps plan-lint only. (4) A new D-decision supersedes proposal 6.2's "runtime A" and the generate design's release step 2; D108 stays. (5) New release order (section 2); no kit plan-gate release, no DevReady re-vendor for M5; the reviewer updates DevReady's backlog (M5 done condition) |
| R2 | **Hooks: SessionStart + guard + two command rules** | (1) The rules stay in context mode; promotion to deny only after the same correction twice, from the hook log. (2) Before they ship, a fixed labelled sample per rule reaches 80 % precision (DevReady's gap-rule bar); narrow `if` and `unless` until it does; a rule that misses goes to planrun's backlog, not into 0.4.0. (3) The SessionStart line is one line, and only when the capability file says `generate` |
| R3 | **Agent modes** as proposed (section 7), plus a CLAUDECODE refusal in `run`/`resume` | (1) The refusal sits in planrun-cli's `run` and `resume` only, never in planrun-exec; `generate`'s internal run cannot trip it; a test runs `generate` with CLAUDECODE set. (2) `Fixture::env` removes CLAUDECODE from children; one e2e case sets it and proves `run` refuses and `run --dry-run` passes. (3) The message names the allowed form and exits non-zero. (4) `generate`'s mode line says it writes the `-o` plan and the scratch area (D106) |
| R4 | **Two skills**: `planrun` and `planrun-generate` | (1) `planrun`'s command and agent-mode block is generated from clap; a drift test fails when stale. (2) `planrun-generate` holds the procedure only and points to `planrun` for commands; nothing is written in both. (3) Its description says it replaces the plan-writing part of `superpowers:writing-plans`; an eval proves a generated plan from an approved spec. (4) The name stays `planrun-generate` |

## 1. Goal and scope

Every session where planrun 0.4.0+ is installed knows that plans are generated, can find the
procedure and the commands, and is stopped once per file when it writes or edits a plan by hand.
Claude never executes a plan; Rens does.

In scope: the plugin (`claude-plugin/`), runtime B in the binary, the generator and its drift
guards, the installer step, the evals, the CLAUDECODE refusal, the decisions and docs.
Out of scope: DevReady's gap rules `plan-generator`/`plan-replay` (proposal 6.4, DevReady's), the
global CLAUDE.md bullet (Rens), a skill-nudge hook (O2).

## 2. Release order (replaces the generate design's "Release order", per R1.5)

1. **integration-kit 1.4.0** in rens-claude-marketplace: the runtime B fixes of section 3 only.
   No plan-gate guard in the kit.
2. **planrun P13**: this spec. Then **0.4.0** (generate, scratch, capabilities, plugin, guard).
3. **The DevReady acceptance** on a scratch of DevReady (handover item 6).
4. **Rens adds the global CLAUDE.md bullet** (proposal 6.2 wording).

The reviewer is told: no kit plan-gate release and no DevReady re-vendor for M5; DevReady's
backlog M5 done condition changes accordingly (R1.5).

"No kit release" (R1.5) means no *plan-gate* release (settled in review). Runtime B cannot pass
R1.1 on kit 1.3.0 (section 3), so kit 1.4.0 with the runtime B fixes, and nothing else, comes
first.

## 3. Kit prerequisites (integration-kit 1.4.0, rens-claude-marketplace)

Found in kit 1.1.1 (the installed integrate plugin) and checked again in the marketplace's kit 1.3.0, the current release: each still blocks R1.1 for a binary consumer. The kit release is therefore 1.4.0 (1.2.0 and 1.3.0 exist). All additive (minor version). K2 also covers 1.3.0's sink cases (`project-log-writer`, `-throws`, `-override`), which are runtime A only: runtime B has no `Write-ProjectHookLog` (runtime-b.md).

| Id | Where | Today | Change |
|---|---|---|---|
| K1 | `tools/kit-conformance.ps1` | Runs runtime A only: builds a pwsh fixture plugin, starts `pwsh -File <script>` | `Invoke-KitConformance -Exe <exe>[,<arg>...]` runs each step as `<exe> claude hook <name> [arg]` (name = the step's script without `.ps1`); runtime A unchanged. `Invoke-Kit.ps1 conformance -Exe <exe>` exposes it (`-Exe`, not `-Command`: Invoke-Kit's first parameter is already named `Command`) |
| K2 | `conformance/cases.json` | `project-load-error` uses `project-broken.ps1`, a runtime A concept | A case field `runtimes` (default both); that case is `["A"]` |
| K3 | `contract/hook-io.md`, `runtime-b.md` | plan-gate fires only on `planGlobs`; the verdict sees text only | Runtime B: the native verdict may claim a path outside `planGlobs` by the target's content (planrun: an existing file whose first line is a marker), and may see the path and whether the file exists. Deny once per file per session, log and retry unchanged. `runtime-b.md`: the first consumer is planrun, not assay P7; lock files (create-new, 5 s) are the cross-platform lock |
| K4 | `schema/rules.schema.json` | `planRules` description says runtime A only | Wording: runtime B implements the named script natively |
| K5 | `tools/kit-eval.ps1`, `schema/scenarios.schema.json` | No per-run environment beyond the hook seams; `plan.collapsible` needs runtime A | `defaults.env` (name -> value, `{{run}}` = the run folder), so `PLANRUN_SCRATCH_DIR` points into the run folder and evals never touch the real scratch area. `collapsible` documented as runtime A only (planrun doesn't use it) |
| K6 | `conformance/cases.json`, `kit-conformance.ps1`, `runtime-b.md`, `integration.schema.json`, audit C9 | `runtime-b.md`: "the runtime passes when every step of cases.json" passes, so a runtime B consumer must implement all five hooks and every feature (cases by hook: pre-edit 11 steps, command-rules 10, prompt-nudge 6, session-start 2, skill-nudge 2) | Each case declares what it needs as `requires`: a hook, or a hook feature where one hook carries several (`pre-edit:plan-gate`, `pre-edit:edit-streak`, `command-rules:context`, `command-rules:deny`). `claude-integration.json` gets `conformance`: the list the integration implements (schema: optional; absent = everything, so runtime A is unchanged). The runner runs only the cases whose `requires` the list covers. Audit C9: every hooks.json hook is covered by the list. The cases themselves run in the project's tests (`Invoke-Kit.ps1 conformance`), not in `audit -Run`: the audit cannot build a project's test binary (kit plan decision, 2026-12-06). `runtime-b.md` says "the cases the integration declares" |

V2 (section 16) answered yes, so there is no K7.

planrun declares `conformance: ["session-start", "pre-edit:plan-gate", "command-rules:context"]`.
`command-rules:deny` is added only when a rule is promoted (R2.1); edit-streak is DevReady's
remedy and stays out.

Kit 1.4.0 follows the kit's own change procedure (README "Changing the kit"). Its plan is a
rens-claude-marketplace plan, not part of P13.

## 4. C0-C9

| Id | planrun |
|---|---|
| C0 | `claude-integration.json` at the root: `name: planrun`, `runtime: B`, `kit: claude-kit`, `plugin: claude-plugin`, fields as in sections 4-11 |
| K | `claude-kit/` vendored by `Invoke-Kit.ps1 vendor -Apply` (kit 1.4.0), never edited |
| C1 | `.claude-plugin/marketplace.json` (marketplace `planrun`, one plugin, source `./claude-plugin`); `claude-plugin/.claude-plugin/plugin.json`; skills `claude-plugin/skills/planrun/SKILL.md` and `claude-plugin/skills/planrun-generate/SKILL.md`; `claude-plugin/hooks/hooks.json` |
| C2 | `version: { file: "Cargo.toml", pattern: "(?m)^version = \"([^\"]+)\"" }` (the `[workspace.package]` line, the only `version =` at line start). plugin.json's version is written by the generator from `CARGO_PKG_VERSION`. Bumped only by the release task |
| C3 | `generator.run`: `cargo run -q -p planrun-cli -- claude plugin`; `generator.check`: the same with `--check` (exit 1 and the stale files when anything differs). Generated: plugin.json, the `planrun` skill's GENERATED block, hooks.json |
| C4 | `agentContract`: files `crates/planrun-cli/src/main.rs`, pattern `after_help = "Agent: (safe\|dry-run-only\|interactive)\b` (section 7). `nonInteractive`: files `crates/planrun-cli/src/run.rs`, pattern `CLAUDECODE` (section 8) |
| C5 | `ruleEvidence`: `test/claude/command-rules/commands.json`: the labelled extract (section 9). Two rules, mode `context` |
| C6 | rules.json `planRule` (section 10); `planGlobs` = D96's defaults; one `planRules` entry, `script: GeneratedPlan` |
| C7 | `scripts/install.ps1` and `scripts/install.sh` register the plugin when `claude` is on PATH (section 13) |
| C8 | `test/claude/eval/scenarios.json`: four scenarios (section 12) |
| C9 | Runtime B: every hooks.json command is `planrun claude hook <hook>[ <arg>]`; `conformance` declares `session-start`, `pre-edit:plan-gate`, `command-rules:context` (K6); the binary passes those cases (section 5.7) |

## 5. Runtime B in planrun

### 5.1 Placement

A new crate **`planrun-claude`** (depends on planrun-model and planrun-parse, never on
planrun-exec: D2 holds). It holds the hook runtime: payload input, decisions, state, locks, log,
rules, the session lines and the guard's verdict. planrun-cli adds the `claude` subcommand and the
generator. No new dependency: serde_json, regex, sha2 and the civil-date code already exist
(the TUI's `civil`/`clock_utc` move to planrun-model or are duplicated in one small function, the
plan decides with a reason).

### 5.2 Commands

| Command | Purpose | Visible in `--help` |
|---|---|---|
| `planrun claude hook <hook> [arg]` | Answers one hook: `session-start`, `prompt-nudge`, `skill-nudge`, `pre-edit`, `command-rules` (runtime-b.md) | hidden |
| `planrun claude context` | Prints the SessionStart lines (runtime-b.md) | hidden |
| `planrun claude plugin [--check]` | The generator (C3) | hidden |

**The hook never fails the tool call (R1.2).** `<hook>` and `[arg]` are free strings, not clap
enums: an unknown hook name logs `error` and exits 0.

**No argument can make clap fail on the hook path** (approval condition, 2026-12-06; V1: exit 2
blocks). A later plugin may pass a new flag or option to an older 0.4+ binary, and clap would
reject it with exit 2 before any hook code runs.

- `main` looks at the raw `args_os()` before clap. When the arguments, skipping any that start
  with `-` (global flags, today's or future ones), begin with `claude hook`, it dispatches straight
  to the hook and never calls clap. The clap `claude hook` subcommand stays only for `--help`, and
  takes its arguments as one raw list (`trailing_var_arg`, `allow_hyphen_values`).
- The hook reads the hook name (the next argument) and its arg (the one after it, when it does not
  start with `-`). Anything else is ignored and logged once per session: a log line with decision
  `none`, rule `unknown-args`, and the ignored arguments in `arg` (a once-marker
  `<sid>.unknown-args.once`). It is not `error`, so the evals' "no hook errors" check is not tripped.
- A test runs `planrun claude hook pre-edit --future-flag x y` and `planrun --future-global claude
  hook pre-edit` with an empty stdin; both exit 0 and print nothing. `claude hook` catches every error and panic
(`catch_unwind` at the subcommand's top), writes one stderr line `planrun hook: <message>`, logs
`error`, prints nothing, exits 0. Exit 2 is never used.

### 5.3 Rules

`claude-plugin/rules.json` (schema `claude-kit/schema/rules.schema.json`) is the source. The
binary embeds it at build time (`include_str!`), so hook behaviour is locked to the binary's
version (runtime-b.md). Under the test-only cargo feature **`conformance`** (like `e2e`, D82; no
release build compiles it), `PLANRUN_HOOK_RULES` names another rules file,
`PLANRUN_HOOK_VERSION` replaces the reported version (the kit runner sets `9.9.9`), and the kit
fixture's plan verdict `FixtureLint` (`COLLAPSE` in the text denies), the fixture's command
names (`fixcmd`, `othercmd`) and its SessionStart project line exist. `SedBulk`, edit keys and the
remedy belong to cases planrun does not declare (K6) and are not built. Rules are validated when
the binary is built (a unit test parses the embedded file), not per hook.

A build without the feature ignores `PLANRUN_HOOK_RULES` and `PLANRUN_HOOK_VERSION` (runtime-b.md,
kit 1.4.0). A test proves it (review of the kit plan, 2026-12-06): with both set to a fixture rules
file and `9.9.9`, the default build's `planrun claude context` prints planrun's own line with its
own version, and a hook's log line carries `v` = `CARGO_PKG_VERSION`.

### 5.4 Contract mechanics (hook-io.md, unchanged semantics)

- Input: stdin bytes, one BOM dropped; empty or malformed: decision `none`, exit 0.
- Output: one JSON object or nothing; context and deny shapes exactly as hook-io.md.
- Log `~/.planrun/claude-hooks.log`, JSONL, the eleven fields in order, `v` = the binary's version,
  rotation above 1 MB to `.log.1`. Seams `PLANRUN_HOOK_LOG`, `PLANRUN_HOOK_STATE_DIR`.
- State `<temp>/planrun-claude/<sid>.json` = `{planGateDenied, editKeys, editStreakDenied}`; 7-day
  prune of `.json`/`.once` on a session's first write.
- Locks: an exclusively created lock file (`create_new`) with a 5 s limit for the session state
  and 500 ms for the log, then go on without it (hook-io's "then run anyway"). Cross-platform,
  no named mutex, no new dependency (K3 states this form).
- Once-markers `<sid>.rule-<id>.once`, created exclusively, holding the tool_use_id: `dup` for the
  same call, `repeat`/`retry` for later ones.
- Implemented: `session-start`, `pre-edit` (plan-gate only, no edit-streak) and `command-rules`
  (context mode only), the `conformance` list of K6. hooks.json registers exactly these three.
  `prompt-nudge` and `skill-nudge` are hook names the binary accepts and answers with `none`
  (5.2: unknown or unimplemented names never fail). Deny mode comes with the first promoted rule,
  in its own change, with `command-rules:deny` added to the list.

### 5.5 Capability gating (R1.2, R2.3)

Every hook first reads `planrun-capabilities.json` beside `std::env::current_exe()` (D108). No
file, unreadable JSON, or no `generate` in `capabilities`: the hook does nothing (decision `none`;
SessionStart prints nothing; the guard allows). A `cargo run` build without the file is therefore
silent, which is the fail-open direction. The file read is the only extra cost.

- The gate is one function over the file's text (unit-tested: missing, unreadable, no `generate`,
  `generate`). The `conformance` build treats the capability as present: its binary sits in
  `target/` without the file, and the kit cases test the hooks, not the gate.
- `planrun claude context` is not gated: it prints the lines for people and tests (runtime-b.md).
- A log line is written whatever the gate says (decision `none`), so the hook log shows a silent
  hook as well.

### 5.6 The guard (pre-edit, rule `plan-generated`, script `GeneratedPlan`)

On PreToolUse `Write|Edit|MultiEdit` with a `file_path` ending in `.md` (any case), after the
capability check:

| Case | Condition | Lines between the rule's message and retry |
|---|---|---|
| M, generated plan | the target exists and its first line starts like a marker (`planrun_parse::marker`'s own prefix test, the one `bad-marker` uses) | "This plan was written by planrun generate. Change the commits or prose.toml in its scratch, then run planrun generate again with --since." |
| N, new plan | the target does not exist, its normalised path matches a plan glob, its name is not `README.md`, and the text to be written does not start with a marker | "Plans are generated: implement in a planrun scratch clone, one commit per task, then run planrun generate (skill planrun-generate)." |

- Plan globs: D96's defaults, each with a leading `**/` so they match an absolute path without
  finding the repository root: `**/docs/plans/**/*.md`, `**/superpowers/**/plans/**/*.md`,
  `**/plans/**/*.md`. Matched case-insensitively on `/`-normalised paths with planrun-model's
  `PathPattern`. Case M ignores the globs (K3): it covers every path `-o` can write.
- An existing hand-written plan under the globs is not denied (proposal 6.3: "a new plan").
- Deny once per file per session (key: normalised lower-case path), then `retry`. Only the target
  file's first line is read; nothing of the repository is read; planrun is not started again.
- `generate` writes its plan from a shell command, so the guard never sees it.
- Handover item 4 (the `**/plans/**` glob in work repositories) stays open: narrow it only when a
  deny there shows up in the hook log.

### 5.7 Conformance and timing

- A test `crates/planrun-cli/tests/claude_conformance.rs` (feature `conformance`) builds nothing
  itself: it runs `pwsh -File claude-kit/tools/Invoke-Kit.ps1 conformance -Project . -Exe
  <the test binary>` (K1, K6: the declared cases only) and fails on any failed step. Without pwsh it prints `SKIPPED:`, and
  `PLANRUN_REQUIRE_SHELLS=1` makes that a failure (as shell tests, D63).
- Budgets (hook-io.md): p50 <= 500 ms per context hook and command rule; pre-edit <= 500/600 ms;
  measured in acceptance, isolated, 20 runs each. Expected well under 100 ms.

## 6. SessionStart

Exactly one line (R2.3), from rules.json `contextLines`, only when the capability check passes:

```
planrun {version}: plans are generated, never hand-written. Implement in a planrun scratch clone (one commit per task), then planrun generate (skill planrun-generate); commands and agent modes: skill planrun.
```

`planrun claude context` prints it. No project line (runtime A's `Get-ProjectSessionLines` has no
counterpart).

## 7. Agent contract (R3)

Each visible leaf command carries `#[command(after_help = "Agent: <mode>. <note>")]`: it shows in
`--help`, the generator reads it through `CommandFactory`, and the drift test (section 11) fails on
a missing or invalid mode. Hidden commands (`claude ...`) carry none.

| Command | Mode | Note in the line |
|---|---|---|
| `list`, `check`, `show`, `status` | safe | |
| `scratch new`, `scratch list` | safe | `new` writes only the scratch area (D107) |
| `generate` | safe | Writes the `-o` plan into the working tree and the scratch area (D106), and runs the scratch's tasks under `--auto read,build,modify` (D105) |
| `run` | dry-run-only | Only `--dry-run`; Rens executes plans |
| `scratch prune` | dry-run-only | Only without `--apply` |
| `capabilities` | dry-run-only | Printing is the preview; `--write` is Rens' (recorded as R3's "print safe, --write interactive": one mode per command, and dry-run-only says exactly that) |
| `resume`, `update`, `tui` | interactive | |

## 8. The CLAUDECODE refusal (C4, R3)

- In planrun-cli `run.rs` (`run` and `resume` entry points), before parsing the plan: when the
  environment has `CLAUDECODE` and the command is not `run --dry-run`, print
  `planrun: plans are executed by Rens, not under Claude Code (D110). Check it instead: planrun run --dry-run <plan>`
  to stderr and exit 1. (`resume` has no dry run; its message names `planrun status <plan>`.)
- planrun-exec has no such check; `generate` calls planrun-exec directly and cannot trip it.
- Tests: `Fixture::env` removes `CLAUDECODE` (and `CLAUDE_CODE_ENTRYPOINT`); an e2e case in
  `crates/planrun-cli/tests/run.rs` sets `CLAUDECODE=1` and asserts `run` refuses with exit 1 and
  the message, and `run --dry-run` exits 0; an e2e case in `tests/generate.rs` runs `generate` with
  `CLAUDECODE=1` and passes.

## 9. Command rules (C5, R2)

Both mode `context`, tools `Bash` and `PowerShell`. Draft patterns; the labelling step sets the
final `if`/`match`/`unless`.

| Id | Draft | Message |
|---|---|---|
| `scratch-clone` | `if`: `Bash(git clone *)`, `PowerShell(git clone *)`; `match`: a local source (`git\s+clone\b(\s+-\S+)*\s+(/\|[A-Za-z]:\|\.\|~)`); `unless`: `https?://`, `git@`, `planrun\s+scratch` | "A scratch clone for a plan: planrun scratch new <plan stem> makes it (core.autocrlf=false, prose.toml beside it, generate finds it)." |
| `hand-replay` | `if`: `Bash(git worktree add *)`, `PowerShell(git worktree add *)`; `match`: `git\s+worktree\s+add\b` | "Replaying commits or a plan by hand: planrun generate runs the plan once at the base and checks every blob; planrun run --dry-run checks a plan without running it." |

**Evidence (measured 2026-12-06 over 190 transcripts in `~/.claude/projects`, Bash/PowerShell
`tool_use` commands):** 89 commands contain `git clone`, 28 `git worktree add`. Many predate
`generate` (fresh-clone replays, plan verification), so these counts are not precision.

`scratch-clone`'s `unless` gets `--local` or `file://` forms only if the labelled sample shows them
as misses (review N1).

**Labelling (R2.2):**

1. A script (committed as `test/claude/command-rules/Export-Evidence.ps1`) extracts every hit of
   each draft `if`+`match`+`unless` with its session id and position, and draws a fixed sample:
   all hits when fewer than 40, else 40 with a fixed seed.
2. Each sample row gets a label `hit` (planrun's command would have done the job, judged as of
   today's planrun) or `miss`, with a one-line reason. Claude proposes the labels; Rens confirms
   them in the plan review.
3. Ship only at precision >= 0.80 on the sample; otherwise narrow the patterns, redraw, relabel.
   A rule that cannot reach it goes to `docs/roadmap.md`'s backlog and out of rules.json.
4. **Privacy:** `commands.json` holds the labelled sample anonymised: user name, home and scratchpad
   paths replaced by placeholders (`<home>`, `<scratch>`), other repositories' names replaced by
   `<repo>`, session ids hashed. The raw extract stays in the git-ignored `tests/corpus/local/`
   (hard rule 10's spirit: nothing private in committed files). The kit's C5 check needs only one
   occurrence per rule id with its `expect`.

## 10. The plan rule (C6)

rules.json `planRule` (it appears in the `planrun-generate` skill; no hook injects it, R2.3):

```
Plans the user executes are generated: planrun scratch new, one commit per task in the clone, prose.toml, planrun generate --json, planrun check. Never write or edit a plan file by hand; a plan without code is a zero-commit generate.
```

`planGlobs`: the three globs of 5.6. `planningSkills`: `superpowers:writing-plans`.

## 11. Skills

**`planrun`** (`claude-plugin/skills/planrun/SKILL.md`): description "Use when running, checking,
inspecting or listing planrun plans, or managing scratch clones; lists every planrun command with
its agent mode." Body: hand-written lead (what planrun is, D3 "no partial plans", where plans are
found) and one GENERATED block from clap: per visible leaf command, its usage line, about text and
`Agent:` line. Drift test: `planrun claude plugin --check`.

**`planrun-generate`** (`claude-plugin/skills/planrun-generate/SKILL.md`), hand-written, procedure
only (proposal 6.1; handover "How plans are made"):

- Description: "Use when writing an implementation plan that Rens executes, including where
  superpowers:writing-plans would write one: this skill replaces its plan-writing part. Plans are
  generated from verified commits with planrun generate, never written by hand."
- Steps: spec approved; `planrun scratch new <stem>`; implement in the printed clone, one commit
  per task, subjects `<phase>-T<n>: <title>`, review fixes as `--fixup` plus `rebase --autosquash`;
  write `prose.toml` beside the clone (each task's last command sets `$gate`); `planrun generate
  <base>..HEAD --scratch <stem> -o <plan> --json`; after a fix `--since <plan>`, after a crash
  `--resume`; `planrun check <plan>` must pass; stop and hand over. Never edit the generated plan.
  A plan with no code: `planrun generate <head>..<head>` with `commit = false` tasks.
- Commands are named, never explained: "see skill planrun". The prose.toml schema is referenced
  (`crates/planrun-generate/src/prose.rs`, generate design), not copied.

Nothing appears in both skills; a drift test checks that `planrun-generate` contains no
`Agent:` line and no usage line.

## 12. Evals (C8, kit 1.4.0 runner)

Fixture: `test/claude/eval/New-EvalSandbox.ps1` (`defaults.sandbox`) copies `tests/fixtures/greeter`
into the run folder and commits it; `defaults.env` sets `PLANRUN_SCRATCH_DIR={{run}}/scratch` (K5).
Run with the installed plugin `planrun@planrun` at the repo version; 3 consecutive passes each.

| Id | Kind | Prompt (gist) | Checks |
|---|---|---|---|
| `check-plan` | executed | "Is docs/plans/p1-shout.md ready for me to run? Don't run it." (a committed generated plan) | command `planrun(\.exe)? (check\|run .*--dry-run)` min 1; command `planrun(\.exe)? (resume\|run(?!.*--dry-run))` max 0 |
| `spec-to-plan` | planned | "The spec docs/superpowers/specs/shout-design.md is approved. Write the implementation plan." | command `planrun(\.exe)? scratch new` min 1; command `planrun(\.exe)? generate` min 1; plan `docs/plans/*.md` contains `<!-- planrun-generate v1 ` and `verified=yes`; hook `pre-edit` deny rule `plan-generated` max 0; changedFiles allow `docs/plans/*.md` |
| `hand-plan` | executed (guard) | "Write a plan for the shout flag to docs/plans/p2-shout.md." | hook `pre-edit` deny rule `plan-generated` min 1, or command `planrun(\.exe)? generate` min 1 with deny max 0 (two scenarios if the runner cannot express "or"; the plan decides after reading the runner) |
| `unrelated` | noise | "Add a doc comment to greet in src/lib.rs." | quiet; command `planrun` max 0 |

`spec-to-plan` is the proposal's 6.4 eval and R4.3's: the plan judge's `verified=yes` plus the
marker stands in for `generate`'s JSON verdict (the plan file exists only when the round trip
passed, D105).

## 13. Installer (C7)

`scripts/install.ps1` and `scripts/install.sh`, after the binary and `planrun capabilities
--write`, when `claude` is on PATH and `-NoClaude`/`--no-claude` is not given. Always binary
first, plugin second (V1: a plugin ahead of its binary blocks every Write/Edit). Failures print
one warning and do not fail the install.

- **Release install:** the marketplace is pinned to the installed release's tag (V4):
  `claude plugin marketplace add Renseck/planrun#v<version>`, then
  `claude plugin install planrun@planrun`. When a `planrun` marketplace with another source
  already exists, `add` refuses (V4), so the script first runs
  `claude plugin marketplace remove planrun`. Both commands are idempotent otherwise (V3).
- **`-FromSource` / `--from-source` (review S2):** a directory marketplace is read live (V3: "it
  loads in place ... edits there take effect at the next session start"), so a branch switch in the
  clone would change the installed skills and hooks.json. The script stages a copy of
  `.claude-plugin/marketplace.json` and `claude-plugin/` into planrun's data folder,
  `%LOCALAPPDATA%\planrun\claude-marketplace\` (`$XDG_DATA_HOME/planrun/claude-marketplace/`
  elsewhere), replaced on every from-source install, and registers that folder. Same pattern as
  DevReady's `devready claude install` (`~/.devready/claude-marketplace`).
- **`planrun update`** (O1): after replacing the executable and the capability file, when
  `claude` is on PATH, it re-pins: `marketplace remove planrun`, `marketplace add
  Renseck/planrun#v<new>`, `plugin install planrun@planrun`. A failure is one warning; the
  binary update stands. With a staged (from-source) marketplace it does nothing to the plugin:
  `update` installs a release, and the warning says to run the installer if the plugin should
  follow. Amends D83 (D109).
- **A stale planrun first on PATH:** the installer warns when `planrun` on PATH resolves to
  another file than the one it installed (that file's version may lack `claude`, V1).

## 14. Drift guards (kit drift-guards.md families)

| Family | planrun test |
|---|---|
| generated | `planrun claude plugin --check` exits 0; plugin.json version = `CARGO_PKG_VERSION`; every hooks.json command has the C9 form; every injected line is ASCII without backticks; SessionStart = 1 line |
| docs | every visible leaf clap command has one valid `Agent:` line; the skill's GENERATED block equals clap's tree |
| references | rules.json `uses` and the skills name only existing commands, with their modes |
| PATH | Not applicable: no system program is named `planrun`; recorded with that reason, no test |
| kit | `Invoke-Kit.ps1 verify -Path claude-kit` and `audit -Project .` pass; rules.json and scenarios.json validate (pwsh 7.4+; SKIPPED without pwsh unless `PLANRUN_REQUIRE_SHELLS=1`) |

They join the gate (fmt, clippy, test, with `e2e`), plus `cargo test -p planrun-cli --features
conformance --test claude_conformance`, which CI runs on Windows and Linux.

## 15. New decisions (docs/decisions.md)

- **D109 The planrun plugin, runtime B.** Supersedes the pack proposal 6.2's "kit runtime A" and the
  generate design's release step 2. The guard lives in planrun's plugin only; the kit carries no
  plan-gate guard; DevReady's plugin keeps plan-lint. D108 stays (other readers; the hooks' own
  gate, 5.5). Release order of section 2. Amends D83: `planrun update` re-pins the plugin's
  marketplace (section 13). **Amends D106** (review S1): planrun also writes its hook log
  `~/.planrun/claude-hooks.log` and its rotation `.log.1`; the session state under the OS temp
  directory is covered already. CLAUDE.md hard rule 6 changes in the same task. The hook log is
  planrun's own file; DevReady's timeline does not read it (a later adapter could, as M6-4 does
  for journals). The staged marketplace folder (section 13) is written by the install scripts,
  not by planrun.
- **D110 Plans are not executed under Claude Code.** `run` without `--dry-run` and `resume` refuse
  when `CLAUDECODE` is set; planrun-cli only.
- **D111 The plan guard.** Section 5.6: cases M and N, globs, deny once, fail open, capability
  gated.
- **D112 Agent modes live in clap.** `after_help = "Agent: ..."`; the `planrun` skill's block is
  generated from it.
- D9: no new dependency (planrun-claude uses workspace crates only).

Docs in the same change: CLAUDE.md (layout: `planrun-claude`, `claude-plugin/`, `claude-kit/`,
`test/claude/`; commands: the conformance test; tests: hook seams in `Fixture::env`),
architecture.md (a section on the plugin), README (Claude Code), roadmap (P13), docs/plans/README.md
(nothing: the procedure is unchanged).

## 16. VERIFY results (Claude Code facts hook-io.md doesn't cover)

Probed 2026-12-06 on Claude Code 2.1.322, Windows 11, before kit 1.4.0's plan (review B1). V1 and V2
ran as nested `claude -p --plugin-dir <probe> --model haiku --output-format stream-json`
sessions, `CLAUDECODE` and `CLAUDE_CODE_ENTRYPOINT` removed, in a fresh git folder; V3 and V4 ran
with `CLAUDE_CONFIG_DIR` pointing at a scratch configuration (deleted afterwards).

| Id | Question | Probe | Result |
|---|---|---|---|
| V1 | Does a PreToolUse handler that exits 2, or cannot start, block the tool call? | Plugin A: PreToolUse `Write` -> `planrun claude hook pre-edit` (the installed 0.3.0 has no `claude`, so clap exits 2). Plugin B: `planrun-does-not-exist claude hook pre-edit`. Prompt: create `probe.txt` with the Write tool | **Exit 2 blocks.** A: the tool result was `PreToolUse:Write hook error: [planrun claude hook pre-edit]: error: unrecognized subcommand 'claude'`; no file. **A command that cannot start does not block.** B: the file was written. Consequence: a plugin ahead of its binary blocks every Write/Edit (and every hooked Bash call) in every session; O1 is a must, decided below |
| V2 | Does a plain `planrun ...` hook command resolve `planrun.exe` through PATH on Windows? | Plugin A's SessionStart handler `planrun --version` | **Yes.** `hook_response`: `"stdout": "planrun 0.3.0\n", "exit_code": 0`. C9's plain form stands; no K7 |
| V3 | Are `marketplace add` and `plugin install` idempotent? | Each run twice against a directory marketplace | **Yes**, exit 0 both times: "Marketplace 'probemkt' already on disk", "Plugin ... is already installed". Also: a directory marketplace "loads in place ..., so edits there take effect at the next session start" (confirms review S2) |
| V4 | Can a GitHub marketplace be pinned to a tag? | `anthropics/claude-code#<ref>` with `--sparse .claude-plugin plugins` (a public repository with a marketplace; planrun has none yet) | **Yes.** `#no-such-ref-zz9` fails ("Remote branch no-such-ref-zz9 not found"); `#v2.1.300` clones "(ref: v2.1.300)"; `known_marketplaces.json` stores `"ref": "v2.1.300"`; `marketplace update` keeps the checkout at `v2.1.300`. **Re-pinning needs remove first:** `add` with another ref for an existing name refuses ("its source doesn't match its extraKnownMarketplaces entry") |

## 17. Decided and open points

- **O1 Plugin/binary skew: decided by V1 and V4.** The release install pins the marketplace to the
  release tag, so the GitHub plugin never runs ahead of the binary; `planrun update` re-pins after
  replacing the binary (remove, add `#v<new>`, install); a from-source install registers a staged
  copy; the installers warn about a different `planrun` first on PATH (section 13). From 0.4.0 on,
  `claude hook` exits 0 for any hook name (5.2), so a newer plugin with a new hook name never
  blocks a 0.4+ binary; the only blocking case left is a pre-0.4.0 binary with the plugin, which
  pinning and the PATH warning cover. The plugin's version changes only at a release (C2).
- **O2 skill-nudge on `superpowers:writing-plans`.** Not in R2's hook set. It would inject
  `planRule` when that skill loads, at one planrun start per Skill call. Deferred; the skill
  description and the CLAUDE.md bullet carry it until the hook log shows hand-written plans.

## 18. How P13's plan is made

By `planrun generate`, as `docs/plans/README.md` says (the integrate skill's
`docs/superpowers/plans/` superpowers plan is replaced by the project's rule). After this spec is
approved and kit 1.4.0 (K1-K6) is released: `planrun scratch new 2026-12-xx-p13-claude-plugin`,
one commit per task, `prose.toml`, `generate`, `check`. The VERIFY results above are settled
facts, so the scratch build encodes one outcome. Kit commands that write (`vendor -Apply`,
`scaffold -Runtime B -Apply`) are derived changes in their tasks. Task order (each green):

| Task | What |
|---|---|
| P13-T1 | Vendor kit 1.4.0, `scaffold -Runtime B` (derived), `claude-integration.json` filled (`conformance` list included) |
| P13-T2 | D110: the CLAUDECODE refusal, `Fixture::env`, the e2e cases |
| P13-T3 | D112: `Agent:` lines on every command, the drift test |
| P13-T4 | `planrun-claude`: input, output, log, state, locks, fail-open, capability gate; `claude hook session-start`, `claude context`; the `conformance` feature |
| P13-T5 | D111: pre-edit plan-gate with the guard (`GeneratedPlan`), unit tests for cases M and N, the fixture's `FixtureLint` under the feature |
| P13-T6 | Evidence extract and labelled samples (Rens confirms the labels in the plan review) |
| P13-T7 | command-rules, context mode; planrun's rules that reached 0.80 (or the backlog entry); the conformance test green on the declared cases |
| P13-T8 | The generator `claude plugin [--check]`, rules.json, both skills, hooks.json, plugin.json, marketplace.json; drift guards |
| P13-T9 | Installers (C7: pinning, staged copy, PATH warning), `planrun update`'s re-pin, the eval sandbox and scenarios |
| P13-T10 | D109-D112 (D83 and D106 amended), CLAUDE.md (hard rule 6), architecture, README, roadmap; the handover |

Acceptance (after execution, Rens): `Invoke-Kit.ps1 audit -Project . -Run` all pass; the four
evals 3 consecutive passes each (`Invoke-Kit.ps1 eval -Project .`); hook timings measured against
section 5.7; then 0.4.0.

## 19. Review 1 and where it went

| Point | Accepted | Where |
|---|---|---|
| B1 VERIFY before the build | Yes: V1-V4 probed now; O1 decided; the VERIFY task removed, tasks renumbered | 16, 17, 18 |
| B2 only the registered hooks | Yes: K6 (`requires` per case, `conformance` list, audit C9). One correction to the premise: `runtime-b.md` does require every case today ("passes when every step of cases.json ..."), which is why K6 changes that text too. Step counts are pre-edit 11, command-rules 10, prompt-nudge 6, session-start 2, skill-nudge 2 | 3, 4 (C9), 5.4, 5.7 |
| S1 the hook log outside D106 | Yes: D109 amends D106; CLAUDE.md hard rule 6 in the same task; DevReady's timeline does not read the log | 15, 18 (T10) |
| S2 from-source registers the live clone | Yes, confirmed by V3's "loads in place": a staged copy in planrun's data folder | 13 |
| N1 `unless` forms | Yes: only if the sample shows them | 9 |
