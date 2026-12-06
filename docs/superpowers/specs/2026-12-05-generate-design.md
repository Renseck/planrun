# P12 — `planrun generate` (design)

Status: spec, for Rens' review. The proposal it implements is approved after four review rounds:
`docs/superpowers/specs/2026-12-05-pack-proposal.md` (revision 4; its file name keeps the working
name "pack"). This spec fixes the interfaces, the decisions (D102–D108), the tests and the task
order. The implementation plan follows once this spec is approved. It is one plan (review
condition 1).

## Goal

planrun writes the plan. Claude implements a slice in a planrun scratch clone, one commit per task,
writes a short prose file, and runs `planrun generate`. `generate`:

1. builds the plan's IR from the commits and the prose file;
2. executes it once, unattended, in a worktree at the base, recording the real summary lines and
   every task path's blob id;
3. writes the Markdown with an assay writer that lives beside the parser;
4. proves that the text parses back to the IR that ran.

At execution, the commit gate checks the staged blob ids before every commit. In this repository
it replaces the generators and replay scripts that were rewritten for every plan.

## Evidence (MOONSHOT principle 2, review S6)

**Measured** from the Claude Code transcripts kept on this machine, which are 16 sessions for
planrun and 26 for DevReady. Method: every Write or Edit tool call whose file name matches
`gen…`, `build_plan…`, `planbuild…` or `replay…` with `.py` or `.ps1`. Two files are excluded as
false hits: `AgentSession.ps1` (its name contains "gen") and `gen-vectors.py`, which writes test
vectors, not a plan. Lines count every line written by those calls, edits included, not a final
file size.

| Repository | Sessions with such scripts | Generator scripts | Replay scripts |
|---|---|---|---|
| planrun (2026-11-24 to 11-28) | 11 | 24 writes and edits, about 1,740 lines | 24 writes and edits, about 930 lines |
| DevReady (2026-11-30 to 12-05) | 8 | 38 writes and edits, about 1,040 lines | 12 writes and edits, about 560 lines |
| Total | 19 | 62 calls, about 2,780 lines | 36 calls, about 1,490 lines |

In 19 sessions, about 4,300 lines of one-off generator and replay code were written and thrown
away: roughly 230 lines per plan-writing session. The largest single loop was one DevReady session
that edited its `gen_plan.py` 13 times.

**Not measured:** the number of generate–check–replay cycles after each review, and their wall
time. Rens can count them with `gaps` (interactive) after this phase. The repo-aware replay's
39 minutes is from its own plan text.

## Decisions

Each one gets a `D<n>` in `docs/decisions.md`, with the text below shortened to the decision's
form.

### D102 `Import-Module DevReady` is Read (amends D68, D100)

- The pwsh statement `Import-Module DevReady` is Read when its arguments are exactly one bare word
  equal to `DevReady`, ignoring case. Any other parameter (`-Force`, `-Name`, `-Global`,
  `-Prefix`, …), a path, a second word, a variable or a quoted word keeps it Destructive.
- The arm sits in `heads::pwsh` before the `PWSH_DESTRUCTIVE` arm. `import-module` stays in
  `PWSH_DESTRUCTIVE`, so DevReady's effects file still cannot class any other form (D100).
- **The loosening, stated.** A step that was Destructive, and asked for a typed yes, now runs
  under its other statements' classes, so it runs unattended under `--auto read,build,modify`.
  - It loads the module pwsh resolves first on `PSModulePath`, the same module whose
    `devready-effects.json` planrun trusts (D100).
  - DevReady 1.27.0's `DevReady.psm1` only dot-sources its function files, and re-attaches hooks
    only when `$global:DevReadyHooksReattach` is set, which a planrun session (`-NoProfile`, D62)
    never sets.
  - DevReady takes "importing the module writes nothing" into its contract, with a guard test
    (DevReady backlog M5-6).
- **Not settled:** a step that calls `replace` without the import still runs `replace.exe` while
  planrun classes DevReady's `replace` (DevReady backlog, cross-phase). Steps that `generate`
  writes always carry the import (D105).

### D103 Generated plans: the marker

The first line of a generated plan is:

```
<!-- planrun-generate v1 format=assay planrun=<x.y.z> base=<sha> head=<sha> prose=<sha256> tasks=<fp>[,<fp>…] verified=<yes|no> reused=<n> sha256=<sha256> -->
```

- **Grammar.** One line, and exactly these fields in this order, separated by single spaces.
  - `<sha>` is 40 or 64 lowercase hex.
  - `<sha256>` is 64 lowercase hex.
  - `<fp>` is 12 lowercase hex.
  - The list after `tasks=` has one `<fp>` per task, and is empty for a zero-task plan.
  - `<n>` is a decimal from 0 to the number of tasks.
  - `<x.y.z>` is the version of the planrun that wrote the plan.
- **What `sha256` covers.** The SHA-256 of the file's bytes after the marker line and its `\n`,
  with CRLF and CR normalised to LF. The marker line itself is excluded.
- **Read by planrun-parse**, before format detection, as `PlanMeta::generated:
  Option<GeneratedMarker>`. A first line that starts `<!-- planrun-generate` but does not match
  the grammar is an error, `bad-marker`.
- **A marked plan is parsed with the built-in assay format.** Neither the user's nor the
  repository's format layers (D95) apply to it, so `.planrun/formats/` cannot change how a
  generated plan reads. `format=` names a built-in format; any other value is `bad-marker`.
- **Check rules:**
  - `edited-after-generate`, a warning: the hash does not match.
  - `unverified-plan`, an error: `verified=no`, unless `planrun check --draft`.
  - `prose-changed`, a warning: given only with `--prose <file>`, when that file's hash is not
    `prose`.
  - `blob-missing`, an error: a marked plan with `verified=yes` has a Create, Modify or Generated
    entry without a blob id (D104).
- **`planrun run` and `resume`** refuse a `verified=no` plan unless given `--unverified`, which
  is printed and journaled in the `run` record (`unverified: true`).

### D104 The assay grammar: blob ids in the Files list, wider task ids, Generated entries

- **Blob ids.** A Files item may end in ``(blob `<id>`)``, where `<id>` is the full id: 40 hex,
  or 64 for a SHA-256 repository. The item regex captures it as a new named group, `blob`.
  - A full id is used because the check is an exact comparison and the id costs nothing to
    write. Patches keep their abbreviated `index` ids.
  - `ManifestEntry` gains `blob: Option<ObjectId>`. A Delete entry carries none; its expected
    state is absent.
- **Spec schema.** An `item` regex may define the group `blob`. A spec loads only if the group
  matches only hex. `spec.rs`, extending.md §2 and `formats/*.toml` change together, and the
  `spec_files` test checks them.
- **Task ids.** The assay task regex widens from `P\d+[a-z]?(?:-\d+)?` to
  `[A-Z]\d+[a-z]?(?:-\d+)?` for the phase, so DevReady's `M8-T1` reads like planrun's `P12-T1`.
  The detect pattern widens the same way.
- **Generated entries.** The assay `changes` map gains `Generated = "generated"`, as
  `formats/devready.toml` has. A `Generated` entry needs no file action (`check.rs`, the existing
  `must_touch` rule), so a derived command's 40 paths are 40 Files lines with their blob ids, and
  no per-path sentence.

### D105 `planrun generate`

- **One run, one flow** (review B2). Two types meet: `WritePlan`, the writer's input (owned
  strings), and `Plan`, the parser's output. The flow, with the type at each step:

  | Step | From | Function | To |
  |---|---|---|---|
  | 1 | commits and prose file | `build` (planrun-generate) | `WritePlan` (draft: no summary lines, no blob ids, `verified=no`) |
  | 2 | `WritePlan` | `write::assay` | draft text, saved in the scratch folder |
  | 3 | draft text | `parse` | `Plan` (draft) |
  | 4 | `Plan` (draft) | the run (planrun-exec) | `Plan` (recorded): each script's `expect.lines` and each entry's `blob` filled in as `TextRef::Owned` and `ObjectId` |
  | 5 | `Plan` (recorded) and the marker fields | `write::from_ir` | `WritePlan` (final) |
  | 6 | `WritePlan` (final) | `write::assay` | final text |
  | 7 | final text | `parse` | `Plan` (final) |

  Two checks tie the types together:

  - **The draft check, after step 3:** `from_ir(Plan(draft)) == WritePlan(draft)`, compared as
    values. It proves the writer lost nothing that `build` put in, so the run in step 4 executes
    what the prose file and the commits say.
  - **The final check, after step 7:** `normalize(Plan(final)) == normalize(Plan(recorded))`. It
    proves the plan text reads back as exactly the IR that ran, plus its recorded results.

  The final `WritePlan` is never built by patching the draft `WritePlan`: it always comes from the
  recorded `Plan` through `from_ir`. The corpus test (T5) exercises the same `from_ir` path on
  hand-written assay plans.
- **The writer is planrun-parse's** (`write::assay`, `write::from_ir`, `write::normalize`), the
  inverse of the assay format. All three are pure: no execution, no repository, no file read (D2).
  The writer knows nothing about DevReady; it receives every script's final text.
- **A new crate, `planrun-generate`** (depends on planrun-model, planrun-parse and planrun-exec)
  does everything else: git reading, the prose file, the IR builder, derived changes, the run,
  `--since`, `--resume` and the round trip. `planrun-cli` gets the commands.
  - Reason: `generate` combines parse and exec, which D2 keeps apart.
  - A crate keeps that combination testable without the binary, and leaves exec free of parse.
- **Run rules.** The policy is that of `planrun run --auto read,build,modify`, repo-file classes
  (D101) included, never wider.
  - Any question the runner would ask ends the run with the question in the verdict, except one:
    a step the prose file marks `skip` is answered "skip". It is listed in the plan's verification
    note and in the JSON verdict.
  - A skipped step cannot be a derived change.
  - The worktree is not a sandbox: build caches and Modify steps reach outside it, as in any
    unattended run.
  - This run is the scratch build's own verification, moved into planrun, before any plan exists.
    It is not autonomous execution of a plan Rens approved (MOONSHOT §14).
- **After each task**, every path the task touched must have the source commit's blob. A
  difference stops `generate` and lists the paths.
- **Derived changes.** A prose `derived` entry is a command and the paths it produces.
  - The writer emits it as a script step, and the paths as `Generated` entries with their blobs
    (D104).
  - The run proves the command reproduces the commit's blobs. Otherwise `generate` stops.
  - A command that calls a DevReady function starts with `Import-Module DevReady` (D102).
    `build.rs` (planrun-generate) adds that line when the prose file omits it. It recognises a
    DevReady function by name, from the effects file that the run classifies with. The script
    text it passes on in the `WritePlan` is final, so the writer stays pure (review B1).
- **`restored`** (planbuild's key) is the default here: a path that is not derived is written as
  its verified bytes.
  - A path whose blob is not valid UTF-8 text, or is larger than 1 MiB, stops `generate` with
    `binary-content`. Binary content waits for a backlog item: a git bundle beside the plan.
- **The full-contents threshold** is fixed in the writer at 220 lines, planbuild's `FULL_LIMIT`.
  - An added file is always written as full contents.
  - A modified file of up to 220 lines is written as full contents, a longer one as `git diff`.
  - The prose file's `full` and `diff` override this per path.
- **Summary lines.** A line is kept when it starts with one of the patterns: the prose file's,
  else planbuild's default list. Durations are normalised (`finished in …s`), and ANSI escapes
  are removed.
- **Crash survival.** The run is a planrun run with its own journal (D76), in the run worktree's
  git directory. `generate --resume` continues it through resume (D77).
- **`--since <plan>`.** Leading tasks whose fingerprint equals the previous plan's take their
  recorded lines and blobs from it. The rest run in a new session, on a worktree at the first
  changed task's parent.
  - A fingerprint is the first 12 hex of the SHA-256 of: the parent tree, the commit tree, the
    task's prose entry (canonical TOML), its commands, the summary patterns, and the class of
    each of the task's steps as the current run computes it, with the skips (review S2).
  - So a changed effects file, repo file or planrun version that turns a step that ran into a
    skip, or the reverse, changes the fingerprint, and the task runs again.
  - `--since` refuses a previous plan whose `prose` or `head` does not match the previous inputs
    recorded in the scratch folder.
  - It relies on resume's contract that a task starts in a new session (D77).
- **`--no-replay`** writes a draft with `verified=no` (D103). It is the only case where
  `generate` runs a dry run instead.
- **Task order** (review B3). Every task, with or without a commit, is ordered by its id's ordinal
  (`T<n>`).
  - A task with a commit has a prose entry, and its ordinal comes from the commit subject.
  - A task with `commit = false` exists only in the prose file.
  - Refused:
    - ordinals that are not unique;
    - two phases in one plan;
    - commit tasks whose ordinals do not rise in commit order.
  - Ordering by ordinal makes the TOML table's key order irrelevant (serde's map does not keep it).
  - A zero-commit plan is the range `<base>..<base>`, which is legal.
- **The DevReady version** (review S3). `Import-Module DevReady` loads the installed module, not a
  repository's working copy. In DevReady's own repository, a derived `replace` is therefore proven
  against the installed DevReady. The run records the effects file's `devready` version in the
  plan's verification note and in the verdict (`devready`, `null` without a file), so a mismatch
  after a `devready update` between `generate` and execution can be explained.
- **Refusals:**
  - a range with a merge, a `fixup!` or `squash!` commit, or a subject without a task id
    (`<phase>-T<n>: <title>`);
  - a commit task with no prose entry, or a prose entry with neither a commit nor
    `commit = false`;
  - an empty plan goal or `intro`, or an empty task goal;
  - a task without a verify command, unless it says `verify = "none: <reason>"`.

### D106 Writing outside the repository (amends D7 and hard rule 6)

The rule now reads (CLAUDE.md hard rule 6 changes in the same task):

> Paths in actions are `RepoPath` (D7). Outside the repository planrun writes only `.git/planrun/`,
> the OS temp directory, and the scratch area (D107), which only `generate` and `scratch new` write.
> The working tree gets only what the plan writes, and the plan file that `generate -o` writes, only
> after its round trip passed (D3).

### D107 The scratch area and `planrun scratch`

- **Where.**
  - Windows: `%LOCALAPPDATA%\planrun\scratch\`.
  - Elsewhere: `$XDG_DATA_HOME/planrun/scratch/`, else `~/.local/share/planrun/scratch/`.
  - `PLANRUN_SCRATCH_DIR` overrides it; it exists for tests.
- **One folder per plan:** `<repo>-<plan stem>`, where `<repo>` is the origin repository's
  folder name. It holds:
  - `scratch.toml`: written by planrun. It records the origin repository's path, its origin URL,
    the base commit, the plan stem, and the creation time.
  - `prose.toml`: written by Claude.
  - `clone\`: the scratch clone. `generate`'s run worktree and journal sit under
    `clone\.git\planrun\generate\`.
- **Why a clone, not a worktree** (review condition 5, corrected): both see Rens' global git
  config, `core.autocrlf` included. Blob ids are of filtered content anyway (D56). The real gains
  are that Rens' repository gets no hooks run, no refs, no `git worktree list` entries and no
  repository-local config change. The clone's own config sets `core.autocrlf=false`.
  - **Cost.** On one volume, git hardlinks the object files of a local clone, so the copy is
    nearly free. On a different volume it copies the objects in full. Measured object stores
    (`.git`) on this machine: planrun 8.4 MB, DevReady 19 MB, assay 22 MB. A full copy is
    therefore an estimated well under a second each. Build caches, created later in the clone,
    are the real disk cost (`target\` is gigabytes for a Rust repository).
- **The clone's origin.** `scratch new` sets the clone's `remote.origin.url` to the origin
  repository's own origin URL. The repo file's key (D101) is then the same in the scratch, and
  repo classes apply in `generate`'s run. Without that, the clone's origin would be a local path
  and its key `path:…`.
- **Commands.**

  | Command | What it does | Agent mode |
  |---|---|---|
  | `planrun scratch new <plan stem> [--base <rev>]` | Run in the origin repository. Clones it at `--base` (default `HEAD`) and prints the folder. Writes nothing into the repository | safe |
  | `planrun scratch list` | One line per scratch: plan stem, origin, base, state (`new`, `generated`, `executed`), size on disk | safe |
  | `planrun scratch prune [--plan <stem>] [--executed] [--older-than <days>] [--apply]` | Without `--apply`, a preview: what would be removed and its size. With `--apply`, removes it, build caches included | dry-run-only (Claude previews, Rens applies) |

  `prune` removes only folders that hold a `scratch.toml`. With no filter it selects nothing.
- **Cleanup.**
  - Never after `generate`: `--since` and review fixes need the scratch.
  - `executed`: the origin repository's journal for the plan stem holds a completed run
    (`run-end`, D76). That run passed every blob check, so the scratch has nothing left to prove.
  - Age: only when given, with no default.

### D108 The capability file (amends D83)

- **The file.** `planrun-capabilities.json` sits beside the executable:
  `{"schema":1,"version":"0.4.0","capabilities":["generate"]}`.
- **Who writes it:**
  - the release archive carries it beside `planrun.exe` / `planrun`;
  - `install.ps1` and `install.sh` copy it, `--from-source` included (they write it from the
    built version);
  - `planrun update` replaces it together with the executable. This amends D83's "replaces only
    its own executable".
- **Who reads it:** the integration-kit's plan-gate guard. It resolves `planrun` on `PATH` and
  reads the file beside it. It never starts planrun.
  - No file, an unreadable file, or no `generate` in `capabilities` all mean "no planrun", and the
    guard does nothing (fail open).
  - An older planrun on `PATH` has no file, so it counts as no planrun.
- **Why a file, not `planrun --version`.**
  - Starting planrun from pwsh measured 17–35 ms here (5 runs), and resolving it 9 ms.
  - DevReady's measured pre-edit p50 is 416 ms for Write and 524 ms for Edit, against budgets of
    500 and 600 (`DevReady/docs/design/claude-integration.md:92, 329`). That leaves about 80 ms.
  - The file read leaves almost all of it.

## Components

### planrun-model

- `plan.rs`:
  - `ManifestEntry.blob: Option<ObjectId>`;
  - `PlanMeta.generated: Option<GeneratedMarker>`.
- `ids.rs`:
  - `ObjectId`, which is 40 or 64 lowercase hex, validated on construction;
  - `GeneratedMarker`, with every field of D103 typed (`Fingerprint`, a 12-hex newtype).

### planrun-parse

- `marker.rs` (new): `read_marker(text) -> Result<Option<(GeneratedMarker, body_hash_ok)>,
  Diagnostic>`.
- The registry's selection: a marked plan takes the built-in format named by `format=`.
- `spec.rs` and `manifest.rs`: the `blob` group (D104).
- `formats/assay.toml`: task ids, the `blob` group, `Generated`.
- `check.rs`: `edited-after-generate`, `unverified-plan`, `blob-missing`. `prose-changed` sits in
  the CLI, because it needs a file.
- `write/from_ir.rs` (new): `pub fn from_ir(plan: &Plan, marker: Option<&GeneratedMarker>) ->
  WritePlan`. It recovers the intro, decisions and outro from the plan's source text, through
  `PlanMeta.preamble` and `after_tasks`.
- `write/normal.rs` (new): `pub fn normalize(plan: &Plan) -> NormalPlan`, the IR as owned values
  without spans, text references or recognizer ids. It is used by both checks of D105 and by the
  corpus test.
- `write/mod.rs`, `write/assay.rs` (new): `pub fn assay(plan: &WritePlan) -> String`.
  - `WritePlan` is the writer's input: the IR's content as owned strings (title, intro,
    decisions, tasks, entries with blobs, steps and their blocks, outro), plus the marker
    fields.
  - The writer emits exactly the forms of plan-grammar §2 and `docs/plans/README.md`:
    - `### <id>: <title>`, then `**Goal:**`, then `**Files**` with blobs;
    - `**Step n — …**`;
    - ``File `p` (full contents):`` or ``(exact diff; save the block as …)`` with the absorbed
      ceremony;
    - ``Delete `p`.``;
    - script fences with `Expected (exit code 0; summary lines):`;
    - the gated commit step. Its last line prints `committed <task id>`, so its expectation is a
      summary line, not prose, and the run asks nothing (P11 stated decision 16).
  - Fences are long enough for their content (the longest backtick run inside plus one).

### planrun-exec

- `policy/heads.rs`: the D102 arm. Its table rows go in `policy/tests.rs`, with every rejected
  form.
- `runner/gate.rs`: a new gate input.
  - Before the Commit, the staged blob of each task path that has a manifest `blob` must equal
    it. A Delete entry's path must be absent from the index.
  - A difference closes the gate with the reason `blob mismatch: <path> staged <id>, plan
    <id>`. The reasons list the paths.
  - The commit script's own staging runs first, as now (D79's `action-start` already reads the
    ids), so the comparison uses those ids and adds no git call.
  - When the gate is closed, a typed `yes` opens it, as for every other reason (D75). The
    executed tree is then not the verified one, which is what `generate` exists to rule out.
  - So an opened blob mismatch is journaled as its own record, `blob-override`, beside
    `gate-override` (review S1): the task, and per path the staged id and the plan's id. This
    amends D76's record list. The journal adapter (M5 item 4, DevReady M6-4) can then report it.
- `scratch.rs` (new): the area's location, `scratch.toml` (serde, strict), new, list, prune
  (preview and apply), and the executed test (reads the origin repository's journal, D76).

### planrun-generate (new crate)

| File | Contents |
|---|---|
| `prose.rs` | The prose file: serde with `deny_unknown_fields` (schema below) |
| `history.rs` | `git rev-list --reverse`, `diff --name-status --no-renames`, `cat-file --batch`, all through planrun-exec's git wrapper; the refusals of D105 |
| `build.rs` | Commits and prose to a `WritePlan`; task order (B3); derived changes, with the inserted `Import-Module DevReady` (B1); the threshold; `binary-content` |
| `run.rs` | The flow of D105, both checks; a `Ui` that never asks; a journal observer that ties output lines to actions; the skip rule; the DevReady version |
| `since.rs` | Fingerprints, with each step's class (S2), and reuse |
| `verdict.rs` | The JSON verdict |

**Prose file schema** (`prose.toml`):

```toml
title = "planrun P12 — generate"         # required
goal = "…"                               # required, non-empty
intro = """…"""                          # required, non-empty Markdown before "## Tasks"
outro = """## After execution\n…"""      # optional; must start with a level-2 heading
decisions = ["…", "…"]                   # optional; "## Stated decisions" items
summary = ["test result: ", "gate exit code: "]   # optional; replaces the default list

[tasks."P12-T1"]
goal = "…"                               # required, non-empty
notes = """…"""                          # optional Markdown after the goal
pre = """…"""                            # optional Manual Markdown before the files (by hand)
commands = [["Targeted", "cargo test -p planrun-parse"], ["Gate", "…; $gate = $LASTEXITCODE; \"gate exit code: $gate\""]]
verify = "none: docs only"               # only when commands is empty
full = ["path"]                          # optional overrides
diff = ["path"]
skip = [{ command = 2, reason = "installs the module on the machine" }]   # by index into commands

[[tasks."P12-T1".derived]]
run = "Import-Module DevReady\nreplace 'Old' 'New' -Path module -All"
paths = ["module/**"]                     # globs over the commit's changed paths
```

The last command of a task must set `$gate = $LASTEXITCODE`, as planbuild requires. A task with
`commit = false` has no commit and no files: this is the zero-commit plan's form (release steps,
Manual-only steps).

**JSON verdict** (stdout with `--json`; a one-line summary otherwise):

```json
{"schema":1,"ok":true,"plan":"docs/plans/….md","verified":true,"reused":0,"devready":"1.27.0",
 "tasks":[{"id":"P12-T1","ok":true,"fingerprint":"…","skipped":[],"mismatch":null}],
 "error":null}
```

`ok:false` carries the first error: its code, task, step, and the paths or the question.

### planrun-cli

| Command | Notes |
|---|---|
| `planrun generate <base>..<head> --scratch <stem> -o <plan> [--since <plan>] [--resume] [--no-replay] [--json]` | Run in the origin repository. `--scratch` gives the clone and `prose.toml`. `<base>..<head>` resolves in the clone. Exit codes: 0 ok, 1 refused or failed, 2 usage |
| `planrun scratch new` / `list` / `prune` | D107 |
| `planrun check … [--draft] [--prose <file>]` | D103 |
| `planrun run …`, `planrun resume … [--unverified]` | D103 |

## Tests

- **Units.**
  - The marker grammar, a table with every field wrong once.
  - The `blob` group and the wider task ids in `formats/assay.toml`.
  - The D102 table rows.
  - The gate input with a scripted `Ui`.
  - `scratch.toml` and prune's selection.
  - The prose refusals.
  - Fingerprints.
  - `normalize`.
- **Writer round trip** (planrun-parse). For each plan in `tests/corpus/synthetic/` in assay
  format: `normalize(parse(assay(from_ir(parse(plan)))))` equals `normalize(parse(plan))`. A grammar
  change that the writer does not follow fails here. `build`'s path is covered by the draft check
  of D105 in the generate units and e2e.
- **Task order** (B3): a `commit = false` task between two commit tasks; ordinals that do not rise
  with commits (refused); a zero-commit `<base>..<base>` plan.
- **The blob override** (S1): a typed `yes` on a blob mismatch writes `blob-override` with the
  paths.
- **End to end (planrun-cli, `e2e` feature).**
  1. On a fixture copy of the greeter, two task commits are made in a scratch. `generate` writes
     the plan. `planrun run --auto read,build,modify` with stdin closed runs it to completion on
     a fresh fixture copy. The task commits' trees equal the scratch commits' trees.
  2. **The DevReady derived `replace` (review R1's acceptance case).**
     - A fixture module named DevReady, on a fixture `PSModulePath`, defines `replace`.
     - A fixture effects file, through `PLANRUN_DEVREADY_EFFECTS`, classes it Modify with apply
       `-All`.
     - A scratch commit renames an identifier in several files. The prose file declares the
       derived command.
     - `generate` succeeds, and the plan holds one script step and no diffs for those paths.
     - Running the plan passes the blob check.
     - Skipped with a message without pwsh. `PLANRUN_REQUIRE_SHELLS=1` makes that a failure (D63).
  3. `--resume`: the run is killed at a task through the journal's observer, then continued. The
     result equals an uninterrupted run.
  4. `--since`: a fixup to the second task reuses the first. The marker says `reused=1`.
  5. A hand edit after `generate`: `check` warns `edited-after-generate`. A `--no-replay` draft:
     `check` fails with `unverified-plan`, and `run` refuses it.
- **Tests never read Rens' files.**
  - `Fixture::env` sets `PLANRUN_SCRATCH_DIR` into the fixture, besides `DEVREADY_REPOS_DIR` and
    `PLANRUN_DEVREADY_EFFECTS` (D99).
  - The CLAUDE.md test section names the new variable.
- **Manual acceptance (Rens, after execution).** In a DevReady scratch: one rename through
  `replace`, generated and run.

## Docs

- `docs/decisions.md`: D102–D108, and "amended by" lines on D7, D68, D76 (`blob-override`), D83
  and D100.
- `CLAUDE.md`:
  - hard rule 6 (D106);
  - the layout: `planrun-generate`, `write/`, `scratch.rs`, `marker.rs`;
  - the test environment variable.
- `docs/architecture.md`: a section for `generate`, the gate input, and the scratch area.
- `docs/plan-grammar.md` §2: the Files `blob` form, `Generated`, the task ids, and the marker.
- `docs/extending.md` §2: the `blob` group.
- `docs/plans/README.md`: plans are generated. The full-contents rule cites the writer's 220. The
  hand-written shape stays documented, for plans made without planrun.
- `docs/roadmap.md`: P12.

## Release order across repositories (review condition 3)

1. **planrun 0.4.0:** `generate`, `scratch`, the capability file (D108), then the planrun plugin
   with the `planrun-generate` skill.
   - The plugin is made with `/integrate new` in its own session after this plan is executed,
     because it is generated from the finished repository.
   - The release waits for it.
2. **The integration-kit's plan-gate guard**, in a rens-claude-marketplace release. It acts only
   when the capability file says `generate`, and fails open on any doubt (D108). Each deny
   happens once per file per session. Its two checks need different inputs (review B4).
   - **Edit or overwrite of a generated plan:** keyed on the marker, not on a glob. On a Write or
     Edit to any existing `.md` file, the hook reads the target's first line, and denies when it
     is the marker. This covers every path `-o` can write.
   - **A new plan file without the marker:** keyed on globs, carried by the planrun plugin only.
     Its globs are planrun's discovery defaults (D96): `docs/plans/**/*.md`,
     `**/superpowers/**/plans/**/*.md` and `**/plans/**/*.md`, minus files named `README.md`.
     They cover planrun's own `docs/plans/` and DevReady's and assay's `docs/superpowers/plans/`.
   - **DevReady's plugin** keeps its `planGlobs`, `**/docs/superpowers/plans/*.md` (DevReady
     `claude-plugin/rules.json`), for plan-lint only, and does not carry the guard. One rule then
     lives in one plugin, and no file is denied twice.
3. **DevReady** re-vendors the kit and reruns its generator.
4. **Rens adds the global CLAUDE.md bullet** once (1) is installed.

Until (2) ships, nothing enforces; the skill and the bullet carry the rule.

## Bootstrapping (review condition 4)

This phase's plan cannot be generated, so it is the last plan written the old way. Its header
says so. It is verified as P11 was:

1. built in a scratch clone, one commit per task, with the gate at each commit;
2. generated from that history;
3. `planrun check`;
4. a dry run on a fresh clone of the base;
5. an unattended replay by the installed planrun 0.3.0 in a fresh clone, with stdin closed and
   `--auto read,build,modify`;
6. the replayed tree compared with the scratch clone's tree.

## Task order (one plan, the gate green after each task)

| Task | Crates | What |
|---|---|---|
| P12-T1 | exec | D102: the `Import-Module DevReady` arm and its table rows |
| P12-T2 | model, parse | D104: `ObjectId`, `ManifestEntry.blob`, the `blob` group in `spec.rs` and `manifest.rs`, `formats/assay.toml` (blob, task ids, `Generated`), extending.md §2, plan-grammar §2; snapshots re-pinned with the field |
| P12-T3 | exec | D104's gate input in `runner/gate.rs`, the `blob-override` journal record (S1), with runner tests |
| P12-T4 | model, parse, cli | D103: `GeneratedMarker`, `marker.rs`, selection by marker, the check rules, `check --draft/--prose`, `run`/`resume --unverified` |
| P12-T5 | parse | The assay writer, `from_ir` and `normalize`, and the round trip over the synthetic corpus |
| P12-T6 | exec, cli | D106, D107: `scratch.rs`, `planrun scratch new/list/prune`, `PLANRUN_SCRATCH_DIR` in `Fixture::env` |
| P12-T7 | generate (new) | The crate: prose, history, build (task order, derived changes); units with fixture commits (D9: no new dependency, `toml` and `serde` are in the workspace) |
| P12-T8 | generate, cli | The run, the recording, the round trip, the verdict, `--resume`, `--no-replay`; `planrun generate`; e2e cases 1, 3 and 5 |
| P12-T9 | generate | `--since`; e2e case 4; the DevReady derived `replace`, e2e case 2 |
| P12-T10 | scripts, workflows, cli | D108: the capability file in the release archive, both install scripts and `planrun update` |
| P12-T11 | docs | D102–D108 text, CLAUDE.md, architecture, plans/README.md, roadmap |

T1 comes first, as R1 asked. It is independent of the rest, and the DevReady case in T9 needs it.

## Out of scope (backlog)

- **The static IDL check** for DevReady calls in skipped steps.
- **The red-step proof at generate time.**
- **Binary content beside the plan** (a git bundle).
- **A superpowers writer** (a non-goal).
- **Classing a DevReady function as unknown** in a session that has not imported DevReady (the
  hand-written `replace` case).
- **The gap rules `plan-generator` and `plan-replay`**, DevReady's (80 % labelled precision first).
- **The kit guard itself:** rens-claude-marketplace (release step 2).

## Risks

- **Writer and parser drift.** The corpus round trip fails on any drift. Rare forms (a Note
  between steps, a Manual `pre`) get synthetic cases.
- **Summary lines that differ between machines.** `generate` records its own run's lines, and
  Rens' run reports a mismatch as today. The scratch and the execution happen on one machine.
- **The widened task ids** could tip format detection for an existing plan. The local-corpus test
  (`--ignored local_corpus`) and the synthetic snapshots run in T2.
- **Scope.** Eleven tasks, more than P7. One plan by review condition 1, because no release has to
  land between its parts.
