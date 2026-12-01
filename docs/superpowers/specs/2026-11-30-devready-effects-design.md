# P10 — DevReady classes from the installed module (design)

**Status:** approved in brainstorming on 2026-11-30 (sections 1-3, with the review's ten points
and three additions folded in). The plan follows in `docs/plans/` (assay format). Decision: D100,
amending D68.

## Goal

planrun classifies DevReady calls from the contract DevReady ships, `devready-effects.json` in
its module folder (DevReady 1.20.0 and later), instead of its own table in
`crates/planrun-exec/src/policy/heads.rs`. Runtime-first: nothing is copied into planrun, and a
DevReady release needs no step in planrun (Rens, 2026-11-30: no manual sync between tools).

Sources, in the sibling clone `../DevReady`:

- `docs/design/effects.md`: the file's shape and the six resolution rules (normative).
- `docs/superpowers/specs/2026-11-30-effects-contract-design.md` §5 and §10. This design amends
  §10's lookup (below).
- `docs/handovers/2026-11-30-m1-effects-contract.md`: facts for planrun's side, open items 5-7.

## Decisions taken in brainstorming

| Topic | Choice | Reason |
|---|---|---|
| Lookup | Ask pwsh: `Get-Module -ListAvailable DevReady \| Select-Object -First 1` | The module the plan's calls load; pwsh finds the user folder itself, OneDrive included. A Rust scan needs `SHGetKnownFolderPath` (second unsafe site, against D64) or a guess that misses localized folders |
| Which copy | The first on `PSModulePath`, not the highest version | pwsh resolves a module name by the first folder that holds it (reviewer tested pwsh 7 and 5.1 with two versions in two folders) |
| Unknown schema in that copy | None, no fallback to another copy | Another copy's file describes a module that does not run |
| Probe cost | Once per process, only when the plan has a pwsh script, 10 s timeout | D25; a cold pwsh plus a module scan can take seconds and must not stall `check` |
| Order against built-in tables | Built-ins first, the file after | The file can never loosen a cmdlet, git or cargo |
| Switch matching | Full name, bare literal, case-insensitive; no prefix, `:value`, variable or splat | DevReady's rule; errs towards Destructive. D68's prefix matching stays for everything else |
| Source visibility | `check`, dry run, run headers, and the journal's run record | Verdicts now depend on machine state; a resume after `devready update` can classify differently |
| Tests | Explicit file through `PLANRUN_DEVREADY_EFFECTS`; synthetic fixture | Tests never read the machine's module |
| Handover item 6 | Backlog (docs/roadmap.md), not this plan | Unrelated to classification; 6a needs debugging first |
| Handover item 7 | Nothing | `planrun status` is right after the hand commit and the squash merge |

## Components

### `crates/planrun-exec/src/policy/devready.rs` (new)

- `DevReadyEffects { source: EffectsSource, functions: HashMap<String, Entry> }`; keys
  lowercase.
- `Entry { interactive: bool, effects: PolicyClass, preview: Option<String>, apply:
  Option<String> }`. `interactive` is `agent == "interactive"`; other `agent` values and an
  absent `agent` are not interactive.
- `EffectsSource` (serde, for the journal):
  - `Found { version: String, path: PathBuf }`
  - `None { why: String }`, with these texts: `no pwsh`, `probe timed out`, `DevReady not
    installed`, `DevReady at <path> has no devready-effects.json`, `unknown schema <n> in
    <path>`, `invalid file <path>: <error>`, `disabled by PLANRUN_DEVREADY_EFFECTS`.
- `DevReadyEffects::none(why)` and `DevReadyEffects::parse(text, path) -> Result<Self,
  EffectsError>`. The parse:
  - `schema` must be 1, `devready` a string, `functions` an object;
  - `effects` one of `read`, `build`, `modify`, `destructive`;
  - `preview`/`apply`, when present, exactly one token `-Name` (letters and digits after the
    dash);
  - two names equal ignoring case is an error;
  - unknown fields, at the top level and in entries, are ignored (adding a field is a compatible
    change in DevReady's contract).
  Any error makes the whole file invalid: a warning naming the path, then `none`.
- `verdict(&self, name: &str, args: &[Word]) -> Option<Verdict>`, `name` already lowercase:
  1. not in `functions`: `None` (the caller's `unknown command` path is rule 1);
  2. `interactive`: Destructive, reason `` `name` (interactive) ``;
  3. `preview` present in `args`: Read;
  4. `apply` present in `args`: the `effects` class;
  5. `preview` or `apply` set, neither present: Destructive, reason `` `name` without -Preview
     or -Apply `` with the real switch names (it stops to ask);
  6. otherwise: the `effects` class.
  A Destructive `effects` class gives reason `` `name` ``, as today.
- `fn switch(arg: &Word, name: &str) -> bool`: `arg.literal && !arg.quoted &&
  arg.text.eq_ignore_ascii_case(name)`. Deliberately not `heads::param`.

### Lookup: `devready::installed(config: &SessionConfig, has_pwsh_script: bool)`

- Not needed (no pwsh script): no probe, no header line.
- Once per process: a `OnceLock<Arc<DevReadyEffects>>`, as `shell::locate` keeps its answer (D99).
- The logic is `locate_from(var, probe, read)` with the environment variable, the probe and the
  file read passed in, like `discover::user_dir_from`, so the unit tests need no pwsh and no disk
  outside the test's temp directory.
  1. `PLANRUN_DEVREADY_EFFECTS` set and empty: `none(disabled by PLANRUN_DEVREADY_EFFECTS)`.
  2. Set to a path: parse that file; no probe.
  3. Otherwise the probe: one block in a pwsh `Session` with the caller's `root` and `env` (so
     `PSModulePath` is what the plan's sessions see) and `timeout: Some(10 s)`. Timeout and the
     process tree kill are the session's (D64, D65); no new mechanism. The block:
     ```powershell
     $m = Get-Module -ListAvailable DevReady | Select-Object -First 1
     if ($m) { $m.ModuleBase }
     ```
  4. Probe output: the first non-empty line is the module base; later lines are ignored. Empty:
     `DevReady not installed`. Session start fails: `no pwsh`. Timeout: `probe timed out`.
  5. Read `<base>/devready-effects.json`: missing gives `DevReady at <base> has no
     devready-effects.json` (a pre-1.20 module); otherwise parse as above.
- `check` has no run config: it builds a `SessionConfig` with the repository root (or the current
  directory), no extra environment and the OS temp directory.

### Classifier

- `DefaultClassifier` loses `Copy`, gains `devready: Arc<DevReadyEffects>` and `new(devready)`.
  `Default` uses `none`, so a call site that forgets the table classes every DevReady call
  Destructive.
- `explain` passes `&DevReadyEffects` through `pwsh::classify` to `heads::pwsh`. bash does not
  take it (D68: DevReady is pwsh only).
- `heads::pwsh` order: alias, `tool`, `PWSH_READ`, `PWSH_MODIFY`, the cmdlet special cases
  (`remove-item`, `new-item`, `tee-object`, `foreach-object`), then `devready.verdict`, then
  `unknown command`.
- Deleted from `heads.rs`: `DEVREADY_VERSION`, `DEVREADY_SAFE`, `DEVREADY_DESTRUCTIVE`,
  `fn replace`, the `"replace"` and `"test" | "testfailed"` arms, and the `DEVREADY_SAFE` check
  next to `PWSH_READ`. `policy/mod.rs` drops `pub use heads::DEVREADY_VERSION` (nothing else
  reads it).
- `brief { … }` needs nothing: `brief` is Read in the file and its script block is classified by
  the generic recursion (`brief { cargo test -p x }; test` is Build today and stays Build).

### Call sites

Each builds the table once and passes it down; none constructs `DefaultClassifier` bare any more:

- `crates/planrun-cli/src/dry_run.rs:105` (also used by `check`);
- `crates/planrun-exec/src/runner/mod.rs:89/116`: `RunConfig` gains `devready:
  Arc<DevReadyEffects>`; `Runner::new` builds the classifier from it;
- `crates/planrun-exec/src/runner/preview.rs:152`: takes the table as a parameter;
- `crates/planrun-tui/src/inspect.rs:253` and `:469`, `crates/planrun-tui/src/run.rs:757`: from
  the table the TUI's worker loads once (on its worker thread, not the draw thread).

### Visible source

- `check`, the dry run, the CLI run header and the TUI run header, when the plan has a pwsh
  script, show one line:
  - `DevReady classes: 1.20.1 from C:\…\DevReady\devready-effects.json`
  - `DevReady classes: none (DevReady not installed)`
- An invalid file also prints its warning, once, before that line.

### Journal

- The `RunStart` record gains `devready: Option<EffectsSource>` with `#[serde(default,
  skip_serializing_if = "Option::is_none")]`; `None` when the plan has no pwsh script and in
  journals written before P10. `SCHEMA` stays 1 (additive). The plan checks first that the
  journal's `Line`/record types carry no `deny_unknown_fields`.
- On resume, when the last `RunStart` recorded a source and the current one differs, the header
  adds `DevReady classes changed since the run started: 1.20.0 → 1.20.1` (or the `none` reason).
  Nothing else changes: the current table classifies.

## D100 (text for docs/decisions.md)

```markdown
## D100 DevReady classes come from the installed module

Amends D68 (the DevReady bullet) and spec §10 of DevReady's effects contract. planrun keeps no
DevReady table: it reads `devready-effects.json` from the DevReady module the plan's calls load,
so a DevReady release needs no step in planrun.

- **Lookup, once per process, only when the plan has a pwsh script.** `PLANRUN_DEVREADY_EFFECTS`
  set: empty means none, a path is that file. Otherwise one block in a pwsh session (the program
  `shell::locate` found, `-NoProfile`, a 10 s timeout with the D64 tree kill) prints the
  `ModuleBase` of `Get-Module -ListAvailable DevReady | Select-Object -First 1`. pwsh resolves a
  module name by the first `PSModulePath` folder that holds it, not by the highest version
  (tested in pwsh 7 and 5.1), so this is the module that autoload and `Import-Module DevReady`
  load. pwsh adds the user's module folder itself, redirected Documents included, so planrun
  needs no known-folder call (D64 stays the only unsafe code). That module's file is used, or
  nothing is: another copy's file would describe a module that does not run.
- **None found** (no pwsh, the probe timed out, no module, no file, unknown `schema`, invalid
  file): no DevReady entries, so every DevReady call is an unknown command, Destructive. An
  invalid file is a warning naming the path. No embedded fallback: without the module the calls
  cannot run.
- **Resolution:** DevReady's six rules (its docs/design/effects.md). Switches match only as a bare
  literal token equal to the full name, ignoring case; unlike pwsh parameters elsewhere (D68),
  a prefix, `:value`, variable or splat does not match, so every mismatch errs towards
  Destructive. Unknown fields in a schema-1 file are ignored.
- **The built-in tables come first.** The file is consulted after the cmdlet, alias and tool
  tables, so it cannot loosen `Remove-Item`, git or cargo.
- **Visible:** `check`, the dry run and the run headers say `DevReady classes: <version> from
  <path>` or `DevReady classes: none (<why>)`. The journal's run record keeps the same source;
  a resume whose source differs says so in its header.
- **Known limit:** a plan that imports the repository's own module (DevReady's plans run
  `Import-Module ./module/DevReady/DevReady.psd1`) runs that copy while planrun classifies with
  the installed contract; during a release they can differ by one version: a new function is
  unknown (Destructive), but a contract tightened in the repository is still classed by the
  installed, looser one until `devready update`.
- **Tests never read the machine's module:** unit tests build the table from
  `tests/fixtures/devready-effects.json` (synthetic); `Fixture::env` sets
  `PLANRUN_DEVREADY_EFFECTS` for the binary; the probe's shell test prepends a fake module folder
  to `PSModulePath`. An ignored local test parses DevReady's generated file from the sibling
  clone, to catch drift between the two repositories.
- Gone: `DEVREADY_SAFE`, `DEVREADY_DESTRUCTIVE`, `DEVREADY_VERSION`, the `replace` and
  `test`/`testfailed` special cases. `brief { … }` needs none: its block is classified like any
  script block.
- Behaviour change against the 1.19.1 table: `depsclean -DryRun`, `dprune -DryRun`,
  `gprune -DryRun`, `jqpath` and `sha256` are Read.
```

D68 gets the line `Amended by D100 (DevReady classes from the installed module).` next to its
existing D72 line.

## Tests

### Fixture

`tests/fixtures/devready-effects.json`, synthetic and written for planrun (not a copy of
DevReady's file), `schema` 1, `devready` `"0.0.0-fixture"`. Entries, only what the tests use:

| Name | agent | effects | preview | apply |
|---|---|---|---|---|
| `brief`, `gitinfo`, `markers`, `jqpath`, `sha256` | safe | read | | |
| `Test-DevReadyPlan` (mixed case on purpose) | safe | read | | |
| `test`, `testfailed` | safe | build | | |
| `replace` | safe | modify | `-DryRun` | `-All` |
| `killport` | safe | destructive | | |
| `depsclean` | dry-run-only | destructive | `-DryRun` | |
| `dprune` | dry-run-only | destructive | `-DryRun` | `-Force` |
| `gprune` | dry-run-only | destructive | `-DryRun` | |
| `rewind` | interactive | destructive | | |

Plus one unknown top-level field and one unknown entry field, to prove they are ignored.

### Units in planrun-exec

- **Parse:** the fixture; `schema` 2; `effects: "write"`; `preview: "DryRun"` and `preview:
  "-A -B"`; `Replace` next to `replace`; malformed JSON; unknown fields ignored.
- **Rules** (`#[rustfmt::skip]`, one row per line, against the fixture):
  - rule 1: `notdevready x` Destructive (`unknown command`);
  - rule 2: `rewind` Destructive;
  - rule 3: `replace 'a' 'b' -DryRun` Read; `replace 'a' 'b' -DryRun -All` Read;
  - rule 4: `replace 'a' 'b' -All` Modify; `dprune -Force` Destructive;
  - rule 5: `replace 'a' 'b'` Destructive; `gprune -Force` Destructive;
  - rule 6: `gitinfo` Read; `test` Build; `killport 8080` Destructive; `Test-DevReadyPlan x.md`
    Read;
  - switch matching: `-dryrun` matches; `-Dry`, `-DryRun:$true`, `'-DryRun'`, `$sw` and `@a`
    do not (`replace 'a' 'b' -Dry` is Destructive);
  - order: a file entry named `remove-item` (in a second inline table) does not loosen
    `Remove-Item -Recurse x`.
- **Regression rows** (the behaviour change, named in the commit message): `depsclean -DryRun`,
  `dprune -DryRun`, `gprune -DryRun`, `jqpath x`, `sha256 x` Read; `depsclean`, `gprune`,
  `dprune` Destructive.
- **Existing `policy/tests.rs` rows** run against the fixture table. Checked during
  brainstorming: no existing row asserts a class for `depsclean`, `dprune`, `gprune`, `jqpath` or
  `sha256`, so no existing row changes; the plan re-checks with `rg` before the task.
- **None table:** the DevReady rows again with `DevReadyEffects::none(..)`: `gitinfo`, `replace
  'a' 'b' -DryRun`, `test` all Destructive; `brief { cargo test -p x }` Destructive.
- **Lookup** (`locate_from`, no pwsh): env path; env empty; probe finds nothing; probe output of
  two lines takes the first even when the second is a higher version; a module without the file;
  unknown schema; invalid file (warning, none); start failure (`no pwsh`); timeout (`probe timed
  out`).
- **Journal:** a `RunStart` without `devready` still reads; one with it round-trips.

### Shell test (skipped without pwsh, D63)

A temp folder holds `DevReady/DevReady.psd1` (`ModuleVersion = '999.0.0'`) and
`DevReady/devready-effects.json` (the fixture). The session env sets `PSModulePath` to `<temp>` +
the platform separator + the current value (prepend, not replace: a child pwsh whose path is only
the temp folder still puts the user's `Documents\PowerShell\Modules` first). Assert `Found` with
the fixture's version and the temp path. The first-folder rule makes it deterministic; 999 makes
a wrong pick obvious.

### CLI and TUI

- `Fixture::env` sets `PLANRUN_DEVREADY_EFFECTS` to the fixture's absolute path, so the binary
  never probes in tests.
- Snapshots of `check`, the dry run, the CLI run header and the TUI run header gain the
  `DevReady classes:` line where the plan has a pwsh script. A review item: the commit explains it.
- A resume test: journal written with one source, resumed with another (a second fixture path),
  header shows the change.

### Ignored local test

`crates/planrun-exec/tests/local_devready_effects.rs`, `#[ignore]`, in the style of
`local_corpus`: parses `CARGO_MANIFEST_DIR/../../../DevReady/module/DevReady/devready-effects.json`
when it exists (prints a skip message otherwise); asserts the parse succeeds, `schema` 1, more than
50 entries. It reads the sibling clone, not the machine's module. CLAUDE.md's command list gains:

```powershell
cargo test -p planrun-exec --test local_devready_effects -- --ignored --nocapture
```

### Parity check (manual step in the plan, Rens' machine)

After `devready update` (installed: 1.20.1), with `PLANRUN_DEVREADY_EFFECTS` unset:

```powershell
cargo test -p planrun-cli --test local_classes -- --ignored --nocapture
```

before the change (on the previous commit) and after it. Only the five regression calls may
differ. The output stays in the terminal (D16).

## Docs

- `docs/decisions.md`: D100; the amendment line on D68.
- `docs/architecture.md` §6.5: one paragraph on the table's source and the lookup.
- `README.md` and the CLI help for `check`/`run`: `PLANRUN_DEVREADY_EFFECTS`.
- `CLAUDE.md`: the local test command; the layout line for `policy/` gains `devready`.
- `docs/roadmap.md`: P10 (this design and its plan).

## Out of scope

- Handover item 6, both parts: backlog entries in `docs/roadmap.md` (§ Backlog), with the
  reproduction for 6a and the authoring-side mitigation for 6b.
- Handover item 7: nothing to do.
- Classifying `Import-Module DevReady` or `Import-Module ./module/DevReady/DevReady.psd1`: stays
  as today (unknown, Destructive).
- Any change on DevReady's side: the file ships in the module folder already. DevReady's spec
  §10 says "highest version wins"; D100 supersedes that for planrun, and DevReady's
  `docs/design/effects.md` does not claim otherwise.

## Risks

- **Probe cost on every pwsh plan.** One pwsh start (about 0.3-1 s, at most 10 s) per process.
  Acceptable against cargo and npm wall time (D25); bash-only plans and tests never pay it.
- **The file is looser than reality.** planrun trusts it; DevReady's guards and its "contract
  lines are part of the function" rule are the mitigation. The built-in tables come first, so
  the file can only affect DevReady names.
- **Installed module lags the clone.** The known limit in D100; depends on DevReady's fixed
  `devready update` (DevReady handover open item 1).
- **Snapshot churn.** Every snapshot of a pwsh plan gains one line; reviewed in the commit, not
  re-pinned by reflex.
