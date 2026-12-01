# planrun P10 — DevReady classes from the installed module

**Goal:** planrun classifies DevReady calls from the contract DevReady ships, `devready-effects.json` in its module folder, instead of its built-in DevReady table (D100, amending D68). The file is found at run time through pwsh (`Get-Module -ListAvailable DevReady | Select-Object -First 1`, once per process, 10 s timeout), so a DevReady release needs no step in planrun. Without a usable file every DevReady call is unknown, so Destructive. Tests pin a synthetic file through `PLANRUN_DEVREADY_EFFECTS` and never read the machine's module. Design: `docs/superpowers/specs/2026-11-30-devready-effects-design.md` (reviewed by Rens, its rulings folded in).

- **P10-T1** (planrun-exec): the effects file's parser and DevReady's six rules in `policy/devready.rs`; the classifier carries the table; the built-in DevReady table goes; the synthetic fixture; the ignored local test against `../DevReady`.
- **P10-T2** (planrun-exec): `devready.rs`, the lookup: the variable, the pwsh probe, the file; `local_classes` reads the installed module.
- **P10-T3** (planrun-exec, planrun-cli): `RunConfig.devready`, the journal's `run` record, resume and its preview; the dry run, `run` and `resume` print the source; `Fixture::env` pins the fixture.
- **P10-T4** (planrun-tui): Inspect gets the table from its dry-run job, a run from the worker; DRY RUN and the console name it.
- **P10-T5** (docs): D100 and the D68 line; architecture §6.5; CLAUDE.md.

**Base:** the commit that adds this plan, its spec and the roadmap's P10 and Backlog entries, on top of `b00d9d7` (`Probe each shell once per process; give test sessions their own cache`); there fmt, clippy (with and without `e2e`), `cargo test` with `PLANRUN_REQUIRE_SHELLS=1` (36 `test result: ok` lines, 355 tests) and the `e2e` test (6) pass. After P10-T5: 38 lines, 372 tests. Execute from the commit of this plan. Gate per task: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo clippy -p planrun-cli --all-targets --features e2e -- -D warnings`, `cargo test`, `cargo test -p planrun-cli --features e2e --test run`, with `PLANRUN_REQUIRE_SHELLS=1` (D82).

**Shell and environment:** PowerShell 7 on Windows; Rust 1.95.0 (stable); git on `PATH`; pwsh 7 and Git for Windows (D63). No new crate (`serde_json` is in planrun-exec already, D9).

**Before P10-T1:** this plan committed, and a clean `git status --porcelain`. Manual step, by hand: the parity check's first half. Make sure the installed DevReady module is current (`devready update` in the DevReady clone; `Get-Module -ListAvailable DevReady | Select-Object -First 1` shows 1.20.1 or later), then run `cargo test -p planrun-cli --test local_classes -- --ignored --nocapture` and keep its output in the terminal (D16: never in a file of this repository). Next to it, by hand, check the overrides the 1.19.1 table made on purpose against the installed file; every line must end in `bare: Destructive`, and a line that says `bare: <class>` is a finding to settle before P10-T1 (on 1.20.1 all 16 say Destructive). The names are typed here only, never committed: a frozen list would put a DevReady table back into planrun.

```powershell
$m = Get-Module -ListAvailable DevReady | Select-Object -First 1
$fx = Get-Content (Join-Path $m.ModuleBase 'devready-effects.json') -Raw | ConvertFrom-Json
"DevReady $($fx.devready) from $($m.ModuleBase)"
'dbconnect','depsclean','dprune','gbackup','gprune','gtag','killport','mergeback','newgo','newpython','newrust','note','notify','purge','rewind','secrets' | ForEach-Object {
  $e = $fx.functions.$_
  $bare = if (-not $e -or $e.agent -eq 'interactive' -or $e.effects -eq 'destructive' -or $e.preview -or $e.apply) { 'Destructive' } else { $e.effects }
  '{0,-10} agent={1,-13} effects={2,-12} preview={3,-8} apply={4,-8} bare: {5}' -f $_, $e.agent, $e.effects, $e.preview, $e.apply, $bare
}
```

To run the plan with planrun itself, run a copy outside `target/`, since every gate builds `target/debug/planrun.exe`: `cargo build --release`, `Copy-Item target/release/planrun.exe $env:TEMP\planrun-p10.exe`, then `& $env:TEMP\planrun-p10.exe run p10 --auto read,build,modify`. Every commit asks to confirm its prose expectation: **answer `y`, not `q`**. The real plans stay in `tests/corpus/local/` (D16); this plan quotes none of them.

**How this plan was verified:** every task was built in a scratch clone of `b00d9d7` plus the spec and the roadmap entries, outside this repository (`core.autocrlf=false`), one commit per task. At each commit the gate passes, and so does the task's targeted command; the summary lines below come from those runs. `cargo clippy --all-targets --target x86_64-unknown-linux-gnu -- -D warnings` passed on P10-T5's tree. `local_devready_effects` passed against DevReady 1.20.2's generated file (59 functions). Every changed snapshot was read against the spec before it was pinned; each task's goal says what changed in them. The plan was generated from that history (full contents from `git show`, exact diffs from `git diff`, blob ids from `git rev-parse`). It was **not** replayed by planrun.

## Stated decisions made while building

Where the build departs from the spec, or settles what the spec left open:

1. **`check` shows no source line.** It only parses and never classifies a script, so it neither starts pwsh nor names the classes. The dry run, `run`, `resume` and the TUI do (spec: "check, the dry run and the run headers").
2. **No separate warning for an invalid file.** Its path and the parse error are the source line's reason: `DevReady classes: none (invalid file C:\…\devready-effects.json: unknown schema 2)`. One line, where the classes are named anyway.
3. **`EffectsSource::Missing { why }`, not `None`**: `None` would shadow `Option::None` in every pattern. Serialized as `{"found":{"version":…,"path":…}}` or `{"missing":{"why":…}}`.
4. **The TUI shows the version only** (`DevReady classes: 1.20.2`); the CLI also names the file. The panel is narrow, and a path would make the snapshot depend on the machine. A missing source shows its reason in both.
5. **P10-T1 builds every classifier with no DevReady classes** (`DefaultClassifier::default()`) until P10-T3 and P10-T4 wire the looked-up table: every DevReady call is Destructive between those commits, the safe direction. No snapshot shows a DevReady class, so none changes at P10-T1.
6. **The probe's timeout covers the session's start.** A session whose prologue ran past 10 s fails with `ShellError::Start` and status `TimedOut`; that counts as `probe timed out`, not as a failure.
7. **`PLANRUN_DEVREADY_EFFECTS` is read from the sessions' extra environment first, then planrun's own.** The TUI's in-process tests pass the fixture's environment in `Context::env`, not in the process; without this they would probe the machine.
8. **Once per process means the first lookup wins**, as `shell::locate` (D99). Tests that need another source use `locate_from` or pass `RunConfig.devready` themselves; the CLI's resume test starts the binary twice.
9. **Inspect has no DevReady classes until its dry run brings them** (the dry-run job looks them up beside the dry run). Until then ACTION says `class pending: DevReady's classes are being looked up` for a pwsh script instead of a wrong class (`Inspect.classes_pending`), and the navigator's tags treat a DevReady call as Destructive. Run starts with Inspect's classifier (review item 5), so a run started after the dry run never has that window; a run resumed from History starts without classes until `RunMsg::Started` brings the run's own. Only tags: the run decides with its own table.
10. **`local_classes` reads the installed module** (`devready::installed`) and prints the source first, so the parity check compares what a run would do. `PLANRUN_DEVREADY_EFFECTS` still pins it.
11. **The resume preview takes the classifier** (`preview(ws, plan, analysis, classifier)`): which actions ask again depends on their class, and the preview must agree with the resume.
12. **Reasons changed wording:** `` `rewind` (interactive) ``, `` `replace` without -DryRun or -All ``, `` `killport` `` (Destructive effects), and DevReady names missing from the file stay `unknown command`. `gitinfo @a` is Read (no switch to miss: rule 6); `dprune -Force` is Destructive (its `effects` class).
13. **`PLANRUN_DEVREADY_EFFECTS` is documented in D100 and architecture §6.5**, not in the README or the CLI help: the README has no environment section, and the variable is an override for tests and debugging.
14. **The spec's table test `remove-item` in a second file** also covers `git`, bash `rm`, and every name of `PWSH_DESTRUCTIVE` (decision 15): names in the file never reach a command planrun names.
15. **`PWSH_DESTRUCTIVE`** (review item 1): the pwsh commands that were Destructive only because no table matched them, and that §6.5 or D68 name as Destructive on purpose, are now an explicit list checked before the file: `add-type`, `bash`, `cmd`, `curl`, `import-module`, `invoke-command`, `invoke-expression`, `invoke-restmethod`, `invoke-webrequest`, `new-object`, `npx`, `powershell`, `pwsh`, `start-process`, `wget`, `wsl`; `icm` joins the aliases (`iex`, `iwr`, `irm`, `saps`, `start` were there). Their reason is now `` `name` `` instead of ``unknown command `name` ``. A name planrun does not know at all (any other exe) can still be classed by the file: that is the point of the file.
16. **Exact duplicate names are refused** (review item 2): `functions` is read with a map visitor that keeps every key, since `serde_json`'s map keeps only the last of two equal keys. The `schema` is read first in a pass of its own.
17. **`ShellError::Start` carries the prologue's `RunStatus`** (review item 4), so the probe maps a slow start to `probe timed out` by its status, not by the message's wording (`devready::not_started`, with a unit test). The message is unchanged.
18. **The TUI worker keeps `ws.root()` as its sessions' root** (review question 2): `SessionConfig { root: ws.root().to_path_buf(), ..ctx.session() }`. `ctx.root` and `ws.root()` are both canonical, but come from different calls; this keeps the config exactly as before, the other three fields from `Context::session` are the same values.
19. **Within one module folder the highest version is listed first** (review question 1): tested with `ProbeVer` 1.0.0, 2.0.0 and 10.0.0 as version subfolders of one folder, in pwsh 7 and 5.1: `Get-Module -ListAvailable` lists 10.0.0, 2.0.0, 1.0.0, `Select-Object -First 1` and autoload both give 10.0.0. So the probe's pick matches autoload in both layouts.

## Tasks

### P10-T1: DevReady classes from an effects file

**Goal:** D100's table and rules, before the lookup. `policy/devready.rs` parses a `devready-effects.json` strictly (`schema` 1, the four classes, one `-Switch` per preview or apply, names unique ignoring case, an exact duplicate included, unknown fields ignored) and applies DevReady's rules 2 to 6; a name not in the file falls through to `unknown command` (rule 1). Switches match only as a bare literal full name, ignoring case. `DefaultClassifier` carries the table (`new`, `devready`); `Default` has none. `heads.rs` loses `DEVREADY_VERSION`, `DEVREADY_SAFE`, `DEVREADY_DESTRUCTIVE`, `replace` and the `test`/`testfailed` arm, gains `PWSH_DESTRUCTIVE` (the pwsh commands Destructive on purpose) and the alias `icm`, and consults the table after all of them. The policy tests run against the synthetic `tests/fixtures/devready-effects.json`, with rows for each rule, the switch cases, the five regression calls (`depsclean`/`dprune`/`gprune -DryRun`, `jqpath`, `sha256`: Destructive before, Read now), the table without classes, and a file that tries to loosen `Remove-Item`, `git`, `rm` and every `PWSH_DESTRUCTIVE` name. No existing row changes; no snapshot changes. The ignored `local_devready_effects` parses `../DevReady`'s generated file.

**Files**

- Modify `crates/planrun-cli/src/dry_run.rs`
- Modify `crates/planrun-cli/tests/local_classes.rs`
- Modify `crates/planrun-exec/src/policy/decide.rs`
- Create `crates/planrun-exec/src/policy/devready.rs`
- Create `crates/planrun-exec/src/policy/devready_tests.rs`
- Modify `crates/planrun-exec/src/policy/heads.rs`
- Modify `crates/planrun-exec/src/policy/mod.rs`
- Modify `crates/planrun-exec/src/policy/pwsh.rs`
- Modify `crates/planrun-exec/src/policy/tests.rs`
- Modify `crates/planrun-exec/src/runner/mod.rs`
- Modify `crates/planrun-exec/src/runner/preview.rs`
- Create `crates/planrun-exec/tests/local_devready_effects.rs`
- Modify `crates/planrun-tui/src/inspect.rs`
- Modify `crates/planrun-tui/src/run.rs`
- Create `tests/fixtures/devready-effects.json`

Over 300 lines, so they come as exact diffs: `crates/planrun-exec/src/policy/heads.rs`, `crates/planrun-exec/src/policy/pwsh.rs`, `crates/planrun-exec/src/policy/tests.rs`, `crates/planrun-exec/src/runner/mod.rs`, `crates/planrun-tui/src/inspect.rs`, `crates/planrun-tui/src/run.rs`.

**Step 1 — write the files**

File `crates/planrun-cli/src/dry_run.rs` (full contents):

```rust
//! `planrun run --dry-run` (docs/architecture.md §7, decision D55): one line per action with its
//! outcome, a summary, then every finding with its source context. A script or commit shows its
//! class and what the default policy would do with it (D68, D69).

use planrun_exec::finding::{Finding, Severity as ExecSeverity};
use planrun_exec::policy::{Decision, DefaultClassifier, Policy, Skip};
use planrun_exec::preflight::{DryRun, Outcome};
use planrun_model::{ActionKind, Plan, Task};
use planrun_parse::{Diagnostic, Severity};

use crate::render;

/// Counts for the summary line.
#[derive(Default)]
struct Counts {
    ok: usize,
    ask: usize,
    failed: usize,
    depends: usize,
    not_run: usize,
    not_checked: usize,
    waits: usize,
}

/// The report of `run`, rendered into `out`.
pub fn report(plan: &Plan, run: &DryRun, out: &mut String) {
    let name = plan.source.name.to_string();
    out.push_str(&format!(
        "dry run of {name} ({}, {} tasks): nothing is written, no script runs\n",
        plan.format.0,
        plan.tasks.len()
    ));
    out.push_str(
        "after the first script, commit or Manual step, each result assumes it changed no files\n",
    );
    for path in &run.attribute_writes {
        out.push_str(&format!(
            "note: the plan writes `{path}`; the dry run reads attributes from the disk as they are\n"
        ));
    }
    let mut counts = Counts::default();
    for task in &run.tasks {
        let t = &plan.tasks[task.task];
        out.push_str(&format!("\n{}  {}\n", t.id, plan.text(&t.title)));
        if !task.manifest.is_empty() {
            let errors = task.manifest.iter().filter(|f| f.is_error()).count();
            let warnings = task.manifest.len() - errors;
            out.push_str(&format!(
                "  the task's files: {errors} error(s), {warnings} warning(s)\n"
            ));
        }
        for a in &task.actions {
            if let Some(line) = action_line(plan, t, a, &mut counts) {
                out.push_str(&line);
            }
        }
    }
    out.push_str(&format!(
        "\nsummary: {} ok, {} would ask, {} failed, {} depend on a step that did not run; \
         {} scripts and commits not run, {} generated files not checked, {} manual\n",
        counts.ok,
        counts.ask,
        counts.failed,
        counts.depends,
        counts.not_run,
        counts.not_checked,
        counts.waits
    ));
    let findings: Vec<Diagnostic> = run.findings().map(diagnostic).collect();
    if !findings.is_empty() {
        out.push('\n');
        render::diagnostics(&name, plan.source.text(), &findings, out);
    }
}

/// One table line; `None` for a Note.
fn action_line(
    plan: &Plan,
    task: &Task,
    a: &planrun_exec::preflight::ActionReport,
    counts: &mut Counts,
) -> Option<String> {
    let (what, path) = describe(&a.action.kind);
    let outcome = match &a.outcome {
        Outcome::Shown => return None,
        Outcome::Ok(detail) => {
            counts.ok += 1;
            format!("{detail}: ok")
        }
        Outcome::WouldAsk(detail) => {
            counts.ask += 1;
            format!("{detail}: would ask (not in the task's files, D50)")
        }
        Outcome::Failed(f) => {
            counts.failed += 1;
            format!("FAILED {}", f.code)
        }
        Outcome::Depends(f) => {
            counts.depends += 1;
            format!("unverified {} (depends on a step that did not run)", f.code)
        }
        Outcome::NotRun => {
            counts.not_run += 1;
            let decision = Policy::default().decide(
                task,
                &a.action,
                &plan.source,
                &DefaultClassifier::default(),
            );
            format!("not run; {}", decided(decision))
        }
        Outcome::NotChecked => {
            counts.not_checked += 1;
            "not checked (its script did not run)".to_owned()
        }
        Outcome::Waits => {
            counts.waits += 1;
            "waits for you".to_owned()
        }
    };
    let line = plan.source.line_col(a.action.span.start).line;
    Some(format!(
        "  L{line:<5} {what:<9} {path:<24} {outcome}\n",
        path = path.unwrap_or_default()
    ))
}

/// What the default policy (no `--auto`) would do with a script or commit.
fn decided(decision: Decision) -> String {
    match decision {
        Decision::Ask(class) => format!("would ask ({class:?})"),
        Decision::TypedYes => "typed yes (Destructive)".to_owned(),
        Decision::Skip(Skip::ExpectedFailure) => "skipped: expected failure".to_owned(),
        other => format!("{other:?}"),
    }
}

fn describe(kind: &ActionKind) -> (&'static str, Option<String>) {
    match kind {
        ActionKind::WriteFile { path, .. } => ("write", Some(path.to_string())),
        ActionKind::ApplyPatch { path, .. } => ("patch", Some(path.to_string())),
        ActionKind::ReplaceExact { path, .. } => ("replace", Some(path.to_string())),
        ActionKind::Delete { path, .. } => ("delete", Some(path.to_string())),
        ActionKind::Generated { path } => ("generated", Some(path.to_string())),
        ActionKind::RunScript(_) => ("script", None),
        ActionKind::Commit(_) => ("commit", None),
        ActionKind::Manual { .. } => ("manual", None),
        ActionKind::Note { .. } => ("note", None),
    }
}

/// A finding as a diagnostic, so it renders like the parser's.
fn diagnostic(f: &Finding) -> Diagnostic {
    Diagnostic {
        severity: match f.severity {
            ExecSeverity::Error => Severity::Error,
            ExecSeverity::Warning => Severity::Warning,
        },
        code: f.code,
        span: f.span,
        message: f.message.clone(),
        related: Vec::new(),
    }
}
```

File `crates/planrun-cli/tests/local_classes.rs` (full contents):

```rust
//! The classifier over the scripts of the real plans in `tests/corpus/local` (git-ignored,
//! decision D16). Ignored by default: `cargo test -p planrun-cli --test local_classes --
//! --ignored --nocapture`. It prints, per plan and in total, how many scripts and commits fall
//! in each class, and which reasons made scripts Destructive. Nothing it prints goes into a
//! committed file or snapshot.

use std::collections::BTreeMap;
use std::path::Path;

use planrun_exec::policy::{DefaultClassifier, PolicyClass};
use planrun_model::ActionKind;
use planrun_parse::{Registry, parse_plan};

#[test]
#[ignore = "needs the private plans in tests/corpus/local"]
fn local_classes() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/corpus/local");
    let registry = Registry::with_builtins().unwrap_or_else(|e| panic!("{e}"));
    let mut paths: Vec<_> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.unwrap_or_else(|e| panic!("{e}")).path())
        .filter(|p| p.extension().is_some_and(|x| x == "md") && !p.ends_with("README.md"))
        .collect();
    paths.sort();
    let mut total: BTreeMap<PolicyClass, usize> = BTreeMap::new();
    let mut reasons: BTreeMap<String, usize> = BTreeMap::new();
    for path in &paths {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let parsed = parse_plan(&registry, name, &bytes, None)
            .unwrap_or_else(|d| panic!("{name}: {:?}", d.error_codes()));
        let plan = parsed.plan;
        let mut counts: BTreeMap<PolicyClass, usize> = BTreeMap::new();
        let scripts = plan
            .tasks
            .iter()
            .flat_map(|t| &t.steps)
            .flat_map(|s| &s.actions)
            .filter_map(|a| match &a.kind {
                ActionKind::RunScript(s) | ActionKind::Commit(s) => Some(s),
                _ => None,
            });
        for script in scripts {
            let found = DefaultClassifier::default().explain(script.shell, plan.text(&script.body));
            *counts.entry(found.class).or_default() += 1;
            *total.entry(found.class).or_default() += 1;
            for reason in found.reasons {
                *reasons.entry(reason).or_default() += 1;
            }
        }
        println!("{name}: {counts:?}");
    }
    println!("total: {total:?}");
    println!("what made scripts Destructive:");
    for (reason, n) in &reasons {
        println!("  {n:>4}  {reason}");
    }
}
```

File `crates/planrun-exec/src/policy/decide.rs` (full contents):

```rust
//! What happens to an action before it runs (decisions D13, D50, D67, D69). P4 computes the
//! decision; P5's runner acts on it and prompts.

use planrun_model::{Action, ActionKind, ExitExpect, PlanSource, Script, ScriptIntent, Task};

use super::{CommandClassifier, PolicyClass};

/// What the runner does with an action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// It runs without asking.
    Auto,
    /// It asks first; the class that made it ask.
    Ask(PolicyClass),
    /// A file action outside the task's declared files (D50): it always asks.
    AskUnscoped,
    /// A Destructive script: shown whole, it needs a typed `yes`.
    TypedYes,
    /// A Manual: it waits until acknowledged.
    Wait,
    /// A Note: shown in place.
    Show,
    /// It does not run (D67).
    Skip(Skip),
}

/// Why an action does not run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skip {
    /// A verification expected to fail, without `--run-expected-failures` (D12, D67).
    ExpectedFailure,
}

/// A refused `--auto` value.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PolicyError {
    /// Not a class name.
    #[error("`--auto` takes read, build and modify; `{0}` is not one of them")]
    Unknown(String),
    /// `destructive`: a Destructive script always needs a typed `yes` (D69).
    #[error("`--auto destructive` is refused: a Destructive script always needs a typed `yes`")]
    Destructive,
}

/// The run's policy: which classes run without asking, and whether expected failures run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Policy {
    auto: Vec<PolicyClass>,
    run_expected_failures: bool,
}

impl Policy {
    /// A policy; `auto` may hold Read, Build and Modify, never Destructive.
    pub fn new(auto: &[PolicyClass], run_expected_failures: bool) -> Result<Policy, PolicyError> {
        if auto.contains(&PolicyClass::Destructive) {
            return Err(PolicyError::Destructive);
        }
        Ok(Policy {
            auto: auto.to_vec(),
            run_expected_failures,
        })
    }

    /// Parses `--auto`'s value: `read,build,modify`, any of them, in any case.
    pub fn parse_auto(text: &str) -> Result<Vec<PolicyClass>, PolicyError> {
        text.split(',')
            .map(|part| match part.trim().to_ascii_lowercase().as_str() {
                "read" => Ok(PolicyClass::Read),
                "build" => Ok(PolicyClass::Build),
                "modify" => Ok(PolicyClass::Modify),
                "destructive" => Err(PolicyError::Destructive),
                _ => Err(PolicyError::Unknown(part.trim().to_owned())),
            })
            .collect()
    }

    /// The classes that run without asking (`--auto`).
    pub fn auto(&self) -> &[PolicyClass] {
        &self.auto
    }

    /// Whether Verify scripts that expect failure run (`--run-expected-failures`).
    pub fn runs_expected_failures(&self) -> bool {
        self.run_expected_failures
    }

    /// The decision for `action` of `task`; scripts are classified by `classifier`.
    pub fn decide(
        &self,
        task: &Task,
        action: &Action,
        source: &PlanSource,
        classifier: &dyn CommandClassifier,
    ) -> Decision {
        match &action.kind {
            ActionKind::Note { .. } => Decision::Show,
            ActionKind::Manual { .. } => Decision::Wait,
            ActionKind::Generated { .. } => Decision::Auto,
            ActionKind::WriteFile { path, .. }
            | ActionKind::ApplyPatch { path, .. }
            | ActionKind::ReplaceExact { path, .. }
            | ActionKind::Delete { path, .. } => {
                if task.manifest.scopes(path) {
                    Decision::Auto
                } else {
                    Decision::AskUnscoped
                }
            }
            ActionKind::RunScript(script) if self.skips(script) => {
                Decision::Skip(Skip::ExpectedFailure)
            }
            ActionKind::RunScript(script) | ActionKind::Commit(script) => {
                let class = classifier.classify(script.shell, source.resolve(&script.body));
                self.script(script, class)
            }
        }
    }

    /// D67: a Verify script that expects failure, unless expected failures run. A Gate, a
    /// Preview or an Apply runs (a skipped Gate leaves `$gate` unset for the commit), and a
    /// `Code(n)` is never an expected failure.
    fn skips(&self, script: &Script) -> bool {
        let failure = script
            .expect
            .as_ref()
            .is_some_and(|e| e.exit == ExitExpect::Failure);
        failure && script.intent == ScriptIntent::Verify && !self.run_expected_failures
    }

    fn script(&self, script: &Script, class: PolicyClass) -> Decision {
        if class == PolicyClass::Destructive {
            return Decision::TypedYes;
        }
        if script.intent == ScriptIntent::Apply || !self.auto.contains(&class) {
            return Decision::Ask(class);
        }
        Decision::Auto
    }
}

#[cfg(test)]
mod tests {
    use planrun_model::{ActionKind, ChangeKind, Expectation, PathOrigin, WriteMode};

    use super::*;
    use crate::ir::Ir;
    use crate::policy::devready::fixture;

    fn expecting(mut action: Action, exit: ExitExpect, intent: ScriptIntent) -> Action {
        if let ActionKind::RunScript(script) | ActionKind::Commit(script) = &mut action.kind {
            script.intent = intent;
            script.expect = Some(Expectation {
                exit,
                lines: None,
                prose: None,
                comments: None,
            });
        }
        action
    }

    #[test]
    fn decisions() {
        use Decision::{Ask, AskUnscoped, Auto, Show, TypedYes, Wait};
        use PolicyClass::{Build, Modify, Read};
        use ScriptIntent::{Apply, Gate, Preview, Verify};
        let mut ir = Ir::default();
        let manifest = ir.manifest(&[
            ("src/lib.rs", ChangeKind::Modify, PathOrigin::Written),
            ("README.md", ChangeKind::Modify, PathOrigin::Bare),
        ]);
        let none = Policy::default();
        let build = Policy::new(&[Read, Build], false).unwrap_or_else(|e| panic!("{e}"));
        let all = Policy::new(&[Read, Build, Modify], true).unwrap_or_else(|e| panic!("{e}"));
        let fails =
            |ir: &mut Ir, intent| expecting(ir.script("cargo test"), ExitExpect::Failure, intent);
        #[rustfmt::skip]
        let rows: Vec<(Action, &Policy, Decision)> = vec![
            (ir.note("a note"), &none, Show),
            (ir.manual("by hand"), &all, Wait),
            (ir.generated("Cargo.lock"), &none, Auto),
            (ir.write("src/lib.rs", "x", WriteMode::Overwrite), &none, Auto),
            (ir.write("src/new.rs", "x", WriteMode::Create), &all, AskUnscoped),
            (ir.replace("README.md", "a", "b"), &all, AskUnscoped),
            (ir.delete("src/lib.rs", true), &none, Auto),
            (ir.script("git status"), &none, Ask(Read)),
            (ir.script("git status"), &build, Auto),
            (ir.script("cargo test"), &build, Auto),
            (ir.script("git add -A"), &build, Ask(Modify)),
            (ir.script("git add -A"), &all, Auto),
            (ir.script("git push"), &all, TypedYes),
            (ir.commit("git add -A; git commit -m x"), &all, Auto),
            (expecting(ir.script("replace a b -All"), ExitExpect::Success, Apply), &all, Ask(Modify)),
            (fails(&mut ir, Verify), &none, Decision::Skip(Skip::ExpectedFailure)),
            (fails(&mut ir, Verify), &build, Decision::Skip(Skip::ExpectedFailure)),
            (fails(&mut ir, Verify), &all, Auto),
            (fails(&mut ir, Gate), &build, Auto),
            (fails(&mut ir, Preview), &none, Ask(Build)),
            (expecting(ir.script("rg x"), ExitExpect::Code(1), Verify), &none, Ask(Read)),
            (expecting(ir.commit("git commit -m x"), ExitExpect::Failure, Verify), &all, Auto),
        ];
        let task = ir.task("P1-T1", manifest, vec![]);
        let source = ir.source();
        for (action, policy, expected) in rows {
            let got = policy.decide(&task, &action, &source, &fixture());
            assert_eq!(got, expected, "{:?}", source.slice(action.span));
        }
    }

    #[test]
    fn auto_values() {
        use PolicyClass::{Build, Modify, Read};
        assert_eq!(
            Policy::parse_auto("read,Build, MODIFY"),
            Ok(vec![Read, Build, Modify])
        );
        assert_eq!(
            Policy::parse_auto("read,destructive"),
            Err(PolicyError::Destructive)
        );
        let unknown = PolicyError::Unknown("all".to_owned());
        assert_eq!(Policy::parse_auto("all"), Err(unknown));
        let refused = Policy::new(&[PolicyClass::Destructive], false);
        assert_eq!(refused, Err(PolicyError::Destructive));
    }
}
```

File `crates/planrun-exec/src/policy/devready.rs` (full contents):

```rust
//! DevReady's effects contract (decision D100): the classes of DevReady's functions, read from
//! the `devready-effects.json` its module ships, and the six rules of DevReady's
//! `docs/design/effects.md` that turn a call into a class.
//!
//! The table is data planrun does not own: it is parsed strictly, and any error makes the whole
//! file unusable, so every DevReady call is then an unknown command (Destructive).

use std::collections::HashMap;
use std::fmt;
use std::path::Path;

use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

use super::PolicyClass::{self, Build, Destructive, Modify, Read};
use super::Word;
use super::heads::{Verdict, no, ok};

/// The only `schema` this planrun knows.
pub const SCHEMA: u64 = 1;

/// Where the DevReady classes came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EffectsSource {
    /// A file was read.
    Found {
        /// The DevReady version the file names.
        version: String,
        /// The file.
        path: String,
    },
    /// No usable file: every DevReady call is unknown.
    Missing {
        /// Why (`DevReady not installed`, `probe timed out`, …).
        why: String,
    },
}

impl fmt::Display for EffectsSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EffectsSource::Found { version, path } => write!(f, "{version} from {path}"),
            EffectsSource::Missing { why } => write!(f, "none ({why})"),
        }
    }
}

/// Why a file was refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EffectsError {
    /// Not JSON, or not the expected shape.
    #[error("not a DevReady effects file: {0}")]
    Shape(String),
    /// A `schema` this planrun does not know.
    #[error("unknown schema {0}")]
    Schema(String),
    /// An entry breaks the contract.
    #[error("`{name}`: {why}")]
    Entry {
        /// The function's name as written.
        name: String,
        /// What is wrong.
        why: String,
    },
}

/// One function of the file.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    /// Its agent mode is `interactive`.
    interactive: bool,
    /// What the applying form does.
    effects: PolicyClass,
    /// The switch that makes the call read-only.
    preview: Option<String>,
    /// The switch that makes the call run without a prompt.
    apply: Option<String>,
}

/// The file's `schema`, read first: the rest of the shape depends on it.
#[derive(Deserialize)]
struct RawSchema {
    schema: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct RawFile {
    devready: String,
    functions: RawFunctions,
}

/// `functions` with every key as written: a JSON object read into a map keeps only the last of
/// two equal keys, and an exact duplicate must be refused like one that differs in case.
struct RawFunctions(Vec<(String, serde_json::Value)>);

impl<'de> Deserialize<'de> for RawFunctions {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(FunctionsVisitor)
    }
}

struct FunctionsVisitor;

impl<'de> Visitor<'de> for FunctionsVisitor {
    type Value = RawFunctions;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an object of functions")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<RawFunctions, A::Error> {
        let mut entries = Vec::new();
        while let Some(entry) = map.next_entry::<String, serde_json::Value>()? {
            entries.push(entry);
        }
        Ok(RawFunctions(entries))
    }
}

#[derive(Deserialize)]
struct RawEntry {
    agent: Option<String>,
    effects: String,
    preview: Option<String>,
    apply: Option<String>,
}

/// The DevReady classes: the functions of one `devready-effects.json`, or none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevReadyEffects {
    source: EffectsSource,
    functions: HashMap<String, Entry>,
}

impl Default for DevReadyEffects {
    fn default() -> Self {
        DevReadyEffects::missing("not looked up")
    }
}

impl DevReadyEffects {
    /// No DevReady classes, for `why`.
    pub fn missing(why: impl Into<String>) -> DevReadyEffects {
        DevReadyEffects {
            source: EffectsSource::Missing { why: why.into() },
            functions: HashMap::new(),
        }
    }

    /// The classes in `text`, the contents of the file at `path`.
    pub fn parse(text: &str, path: &Path) -> Result<DevReadyEffects, EffectsError> {
        let shape = |e: serde_json::Error| EffectsError::Shape(e.to_string());
        let head: RawSchema = serde_json::from_str(text).map_err(shape)?;
        match head.schema.as_ref().and_then(serde_json::Value::as_u64) {
            Some(SCHEMA) => {}
            Some(other) => return Err(EffectsError::Schema(other.to_string())),
            None => return Err(EffectsError::Shape("no numeric `schema`".to_owned())),
        }
        let raw: RawFile = serde_json::from_str(text).map_err(shape)?;
        let mut functions = HashMap::new();
        for (name, value) in raw.functions.0 {
            let entry = entry(&name, value)?;
            let key = name.to_lowercase();
            if functions.insert(key, entry).is_some() {
                return Err(EffectsError::Entry {
                    name,
                    why: "named twice (ignoring case)".to_owned(),
                });
            }
        }
        Ok(DevReadyEffects {
            source: EffectsSource::Found {
                version: raw.devready,
                path: path.display().to_string(),
            },
            functions,
        })
    }

    /// Where the classes came from.
    pub fn source(&self) -> &EffectsSource {
        &self.source
    }

    /// How many functions the file lists.
    pub fn len(&self) -> usize {
        self.functions.len()
    }

    /// Whether it lists none.
    pub fn is_empty(&self) -> bool {
        self.functions.is_empty()
    }

    /// The class of a call of `name` (lowercase) with `args`, by DevReady's rules 2-6; `None`
    /// when the file does not list `name` (rule 1: the caller's unknown command).
    pub(super) fn verdict(&self, name: &str, args: &[Word]) -> Option<Verdict> {
        let entry = self.functions.get(name)?;
        if entry.interactive {
            return Some(no(format!("`{name}` (interactive)")));
        }
        let given = |switch: &Option<String>| {
            switch
                .as_deref()
                .is_some_and(|s| args.iter().any(|a| is_switch(a, s)))
        };
        if given(&entry.preview) {
            return Some(ok(Read));
        }
        if given(&entry.apply) {
            return Some(class(name, entry.effects));
        }
        let switches: Vec<&str> = [&entry.preview, &entry.apply]
            .into_iter()
            .flatten()
            .map(String::as_str)
            .collect();
        if !switches.is_empty() {
            return Some(no(format!("`{name}` without {}", switches.join(" or "))));
        }
        Some(class(name, entry.effects))
    }
}

fn class(name: &str, effects: PolicyClass) -> Verdict {
    if effects == Destructive {
        return no(format!("`{name}`"));
    }
    ok(effects)
}

/// DevReady's switch rule: a bare literal token equal to the full name, ignoring case. Unlike
/// [`super::heads`]' pwsh parameters, a prefix, `:value`, a variable or a splat does not match.
fn is_switch(arg: &Word, switch: &str) -> bool {
    arg.literal && !arg.quoted && arg.text.eq_ignore_ascii_case(switch)
}

fn entry(name: &str, value: serde_json::Value) -> Result<Entry, EffectsError> {
    let bad = |why: String| EffectsError::Entry {
        name: name.to_owned(),
        why,
    };
    let raw: RawEntry = serde_json::from_value(value).map_err(|e| bad(e.to_string()))?;
    let effects = match raw.effects.as_str() {
        "read" => Read,
        "build" => Build,
        "modify" => Modify,
        "destructive" => Destructive,
        other => return Err(bad(format!("unknown effects `{other}`"))),
    };
    for switch in [&raw.preview, &raw.apply].into_iter().flatten() {
        if !valid_switch(switch) {
            return Err(bad(format!("`{switch}` is not one -Switch")));
        }
    }
    Ok(Entry {
        interactive: raw.agent.as_deref() == Some("interactive"),
        effects,
        preview: raw.preview,
        apply: raw.apply,
    })
}

fn valid_switch(text: &str) -> bool {
    text.strip_prefix('-')
        .is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_ascii_alphanumeric()))
}

/// The classifier with the synthetic fixture's classes, for the policy tests.
#[cfg(test)]
pub(crate) fn fixture() -> super::DefaultClassifier {
    let text = include_str!("../../../../tests/fixtures/devready-effects.json");
    let effects = DevReadyEffects::parse(text, Path::new("devready-effects.json"))
        .unwrap_or_else(|e| panic!("{e}"));
    super::DefaultClassifier::new(std::sync::Arc::new(effects))
}

#[cfg(test)]
#[path = "devready_tests.rs"]
mod tests;
```

File `crates/planrun-exec/src/policy/devready_tests.rs` (full contents):

```rust
//! Parsing DevReady's effects file. The classes it gives are in `tests.rs`, with the other
//! classifier tables.

use std::path::Path;

use super::{DevReadyEffects, EffectsError, EffectsSource};

const FIXTURE: &str = include_str!("../../../../tests/fixtures/devready-effects.json");

fn parse(text: &str) -> Result<DevReadyEffects, EffectsError> {
    DevReadyEffects::parse(text, Path::new("x/devready-effects.json"))
}

fn refused(text: &str) -> EffectsError {
    match parse(text) {
        Ok(_) => panic!("accepted: {text}"),
        Err(e) => e,
    }
}

fn file(functions: &str) -> String {
    format!(r#"{{ "schema": 1, "devready": "9.9.9", "functions": {{ {functions} }} }}"#)
}

#[test]
fn the_fixture_parses_and_names_its_source() {
    let effects = parse(FIXTURE).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(effects.len(), 14);
    let source = effects.source();
    assert_eq!(
        source,
        &EffectsSource::Found {
            version: "0.0.0-fixture".to_owned(),
            path: Path::new("x/devready-effects.json").display().to_string(),
        }
    );
    assert!(source.to_string().starts_with("0.0.0-fixture from x"));
}

#[test]
fn missing_says_why() {
    let effects = DevReadyEffects::missing("DevReady not installed");
    assert!(effects.is_empty());
    assert_eq!(
        effects.source().to_string(),
        "none (DevReady not installed)"
    );
    assert_eq!(
        DevReadyEffects::default().source().to_string(),
        "none (not looked up)"
    );
}

#[test]
fn unknown_fields_are_ignored() {
    let text = r#"{ "schema": 1, "devready": "1", "new": [1], "functions": {
        "x": { "effects": "read", "returns": "text" } } }"#;
    let effects = parse(text).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(effects.len(), 1);
}

#[test]
fn a_bad_file_is_refused_whole() {
    #[rustfmt::skip]
    let rows: Vec<(String, &str)> = vec![
        (r#"{ "schema": 2, "devready": "1", "functions": {} }"#.to_owned(), "unknown schema 2"),
        (r#"{ "devready": "1", "functions": {} }"#.to_owned(), "not a DevReady effects file: no numeric `schema`"),
        ("{ not json".to_owned(), "not a DevReady effects file: "),
        (r#"{ "schema": 1, "functions": {} }"#.to_owned(), "not a DevReady effects file: missing field `devready`"),
        (file(r#""x": { "effects": "write" }"#), "`x`: unknown effects `write`"),
        (file(r#""x": { "agent": "safe" }"#), "`x`: missing field `effects`"),
        (file(r#""x": { "effects": "modify", "preview": "DryRun" }"#), "`x`: `DryRun` is not one -Switch"),
        (file(r#""x": { "effects": "modify", "apply": "-A -B" }"#), "`x`: `-A -B` is not one -Switch"),
        (file(r#""x": { "effects": "modify", "apply": "-" }"#), "`x`: `-` is not one -Switch"),
    ];
    for (text, message) in rows {
        let error = refused(&text);
        assert!(error.to_string().starts_with(message), "{text}: {error}");
    }
}

#[test]
fn names_equal_ignoring_case_are_refused() {
    #[rustfmt::skip]
    let rows = [
        r#""Replace": { "effects": "read" }, "replace": { "effects": "read" }"#,
        r#""x": { "effects": "read" }, "x": { "effects": "destructive" }"#,
    ];
    for functions in rows {
        let error = refused(&file(functions));
        assert!(
            error.to_string().ends_with("named twice (ignoring case)"),
            "{functions}: {error}"
        );
    }
}
```

File `crates/planrun-exec/src/policy/heads.rs` (exact diff; save the block as `$env:TEMP\p10-t1-crates-planrun-exec-src-policy-heads-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-exec/src/policy/heads.rs b/crates/planrun-exec/src/policy/heads.rs
index 91d9773..6dc5cc6 100644
--- a/crates/planrun-exec/src/policy/heads.rs
+++ b/crates/planrun-exec/src/policy/heads.rs
@@ -1,42 +1,23 @@
 //! The command tables (decision D68): which command, with which arguments, is which class.
-//! A command that is not here is Destructive. Build may fetch dependencies into caches and
-//! ignored directories; Modify changes tracked files, manifests or lockfiles.
+//! A command that is not here, nor in DevReady's effects file (D100), is Destructive. Build may
+//! fetch dependencies into caches and ignored directories; Modify changes tracked files,
+//! manifests or lockfiles.
 
 use super::PolicyClass::{self, Build, Destructive, Modify, Read};
 use super::Word;
+use super::devready::DevReadyEffects;
 
 /// A class, with the reason when it is Destructive.
 pub(super) type Verdict = (PolicyClass, Option<String>);
 
-fn ok(class: PolicyClass) -> Verdict {
+pub(super) fn ok(class: PolicyClass) -> Verdict {
     (class, None)
 }
 
-fn no(reason: impl Into<String>) -> Verdict {
+pub(super) fn no(reason: impl Into<String>) -> Verdict {
     (Destructive, Some(reason.into()))
 }
 
-/// The DevReady version the pwsh list below was taken from (its agent modes).
-pub const DEVREADY_VERSION: &str = "1.19.1";
-
-/// DevReady functions whose agent mode is `safe`: Read.
-#[rustfmt::skip]
-const DEVREADY_SAFE: &[&str] = &[
-    "brief", "decode", "deps", "depsaudit", "depscheck", "depsoutdated", "depswhy", "dimages",
-    "dps", "dstats", "encode", "functions", "gitinfo", "json2yaml", "jsonvalidate", "lines",
-    "logerrors", "logfilter", "logsearch", "logstats", "markers", "netdns", "nettest", "ports",
-    "test-devreadyplan", "tfchanges", "tfdrift", "tferrors", "tfparse", "tfrisk", "tfshow",
-    "tfsummary", "todos", "unixtime", "urlinfo", "what", "yaml2json", "yamlvalidate",
-];
-
-/// DevReady functions whose mode is `dry-run-only` or `interactive`, and `killport` (safe for
-/// DevReady, but it kills a process): Destructive.
-#[rustfmt::skip]
-const DEVREADY_DESTRUCTIVE: &[&str] = &[
-    "dbconnect", "depsclean", "dprune", "gbackup", "gprune", "gtag", "killport", "mergeback",
-    "newgo", "newpython", "newrust", "note", "notify", "purge", "rewind", "secrets",
-];
-
 /// pwsh aliases, resolved before the table.
 #[rustfmt::skip]
 const PWSH_ALIASES: &[(&str, &str)] = &[
@@ -50,7 +31,8 @@ const PWSH_ALIASES: &[(&str, &str)] = &[
     ("gc", "get-content"), ("gci", "get-childitem"), ("gcm", "get-command"),
     ("gi", "get-item"), ("gl", "get-location"), ("gm", "get-member"),
     ("gp", "get-itemproperty"), ("group", "group-object"), ("gv", "get-variable"),
-    ("iex", "invoke-expression"), ("irm", "invoke-restmethod"), ("iwr", "invoke-webrequest"),
+    ("icm", "invoke-command"), ("iex", "invoke-expression"), ("irm", "invoke-restmethod"),
+    ("iwr", "invoke-webrequest"),
     ("ls", "get-childitem"), ("md", "mkdir"), ("measure", "measure-object"),
     ("mi", "move-item"), ("move", "move-item"), ("mv", "move-item"), ("ni", "new-item"),
     ("popd", "pop-location"), ("pushd", "push-location"), ("pwd", "get-location"),
@@ -80,6 +62,15 @@ const PWSH_READ: &[&str] = &[
     "write-output", "write-progress", "write-verbose", "write-warning",
 ];
 
+/// pwsh commands that are Destructive on purpose (D68): they run code, start processes, reach
+/// the network or start a shell. Named, so that DevReady's file cannot class them (D100).
+#[rustfmt::skip]
+const PWSH_DESTRUCTIVE: &[&str] = &[
+    "add-type", "bash", "cmd", "curl", "import-module", "invoke-command", "invoke-expression",
+    "invoke-restmethod", "invoke-webrequest", "new-object", "npx", "powershell", "pwsh",
+    "start-process", "wget", "wsl",
+];
+
 /// pwsh cmdlets that write files in place.
 #[rustfmt::skip]
 const PWSH_MODIFY: &[&str] = &[
@@ -102,8 +93,10 @@ const BASH_READ: &[&str] = &[
 /// bash commands that write files in place.
 const BASH_MODIFY: &[&str] = &["chmod", "cp", "mkdir", "mv", "rmdir", "tee", "touch"];
 
-/// A pwsh command by its name (lowercase, `.exe`/`.cmd` already dropped).
-pub(super) fn pwsh(name: &str, args: &[Word]) -> Verdict {
+/// A pwsh command by its name (lowercase, `.exe`/`.cmd` already dropped). The built-in tables
+/// come first, so DevReady's file cannot loosen any command planrun names; it only classes
+/// names planrun does not know (D100).
+pub(super) fn pwsh(name: &str, args: &[Word], devready: &DevReadyEffects) -> Verdict {
     let name = PWSH_ALIASES
         .iter()
         .find(|(alias, _)| *alias == name)
@@ -111,7 +104,7 @@ pub(super) fn pwsh(name: &str, args: &[Word]) -> Verdict {
     if let Some(verdict) = tool(name, args) {
         return verdict;
     }
-    if PWSH_READ.contains(&name) || DEVREADY_SAFE.contains(&name) {
+    if PWSH_READ.contains(&name) {
         return ok(Read);
     }
     if PWSH_MODIFY.contains(&name) {
@@ -122,10 +115,10 @@ pub(super) fn pwsh(name: &str, args: &[Word]) -> Verdict {
         "new-item" => new_item(args),
         "tee-object" => tee_object(args),
         "foreach-object" => foreach_object(args),
-        "replace" => replace(args),
-        "test" | "testfailed" => ok(Build),
-        _ if DEVREADY_DESTRUCTIVE.contains(&name) => no(format!("`{name}`")),
-        _ => no(format!("unknown command `{name}`")),
+        _ if PWSH_DESTRUCTIVE.contains(&name) => no(format!("`{name}`")),
+        _ => devready
+            .verdict(name, args)
+            .unwrap_or_else(|| no(format!("unknown command `{name}`"))),
     }
 }
 
@@ -260,17 +253,6 @@ fn foreach_object(args: &[Word]) -> Verdict {
     ok(Read)
 }
 
-/// DevReady `replace`: `-DryRun` previews, `-All` writes, neither stops to ask.
-fn replace(args: &[Word]) -> Verdict {
-    if args.iter().any(|a| param(a, "all")) {
-        return ok(Modify);
-    }
-    if args.iter().any(|a| param(a, "dryrun")) {
-        return ok(Read);
-    }
-    no("replace without -DryRun or -All")
-}
-
 fn find(args: &[Word]) -> Verdict {
     let acting = [
         "-delete", "-exec", "-execdir", "-ok", "-okdir", "-fprint", "-fprint0", "-fprintf", "-fls",
```

File `crates/planrun-exec/src/policy/mod.rs` (full contents):

```rust
//! Policy classes and the command classifier (docs/architecture.md §6.5; decisions D13, D68).
//!
//! The classifier is a built-in allowlist: a script's class is the highest class of any command
//! in it, a command the tables do not know is Destructive, and so is a script the splitter
//! cannot take apart with confidence. No format spec, `[checks]` entry or flag changes a class,
//! and a runner has one classifier, not one per format.

mod bash;
mod decide;
mod devready;
mod heads;
mod pwsh;
mod sed;

pub use decide::{Decision, Policy, PolicyError, Skip};
pub use devready::{DevReadyEffects, EffectsError, EffectsSource};

use std::sync::Arc;

use planrun_model::Shell;

/// The command classes of decision D13, least to most dangerous.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PolicyClass {
    /// Reads only (`git status`, `rg`).
    #[default]
    Read,
    /// Builds or tests (`cargo test`, `dotnet build`, `npm ci`).
    Build,
    /// Changes the repository (`git add`, `git commit`, `replace … -All`, file actions).
    Modify,
    /// Destroys or reaches outside (`Remove-Item -Recurse`, `git reset --hard`, `git push`,
    /// anything unclassified).
    Destructive,
}

/// Classifies a script: the most dangerous class of any command in it.
pub trait CommandClassifier: Send + Sync {
    /// The class of `script` run by `shell`.
    fn classify(&self, shell: Shell, script: &str) -> PolicyClass;
}

/// A script's class with the reasons that made it Destructive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Classification {
    /// The highest class of any command.
    pub class: PolicyClass,
    /// What made it Destructive (`git push`, `unknown command \`foo\``, `unparsed: …`), in
    /// script order; empty below Destructive.
    pub reasons: Vec<String>,
}

/// The built-in classifier (D68), with the tables of `heads.rs` and DevReady's classes (D100).
/// `Default` has no DevReady classes, so every DevReady call is Destructive.
#[derive(Debug, Clone, Default)]
pub struct DefaultClassifier {
    devready: Arc<DevReadyEffects>,
}

impl DefaultClassifier {
    /// The classifier with DevReady's classes from `devready`.
    pub fn new(devready: Arc<DevReadyEffects>) -> DefaultClassifier {
        DefaultClassifier { devready }
    }

    /// The DevReady classes it uses.
    pub fn devready(&self) -> &DevReadyEffects {
        &self.devready
    }

    /// The class of `script` and why.
    pub fn explain(&self, shell: Shell, script: &str) -> Classification {
        let mut acc = Acc::default();
        let parsed = match shell {
            Shell::Pwsh => pwsh::classify(script, &mut acc, &self.devready),
            Shell::Bash => bash::classify(script, &mut acc),
        };
        if let Err(why) = parsed {
            acc.add(PolicyClass::Destructive, Some(format!("unparsed: {why}")));
        }
        Classification {
            class: acc.class,
            reasons: acc.reasons,
        }
    }
}

impl CommandClassifier for DefaultClassifier {
    fn classify(&self, shell: Shell, script: &str) -> PolicyClass {
        self.explain(shell, script).class
    }
}

/// One word of a command as the splitter saw it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Word {
    /// Its text: the value without quotes when `literal`, the raw spelling otherwise.
    pub text: String,
    /// No variable, subexpression or other expansion: `text` is exactly the value.
    pub literal: bool,
    /// Some part was quoted (a quoted word is never a parameter or a keyword).
    pub quoted: bool,
}

impl Word {
    /// A literal word that was not quoted.
    pub fn bare(&self) -> Option<&str> {
        (self.literal && !self.quoted).then_some(self.text.as_str())
    }
}

/// What the splitter found so far: the highest class, and the reasons for Destructive.
#[derive(Debug, Default)]
pub(crate) struct Acc {
    pub class: PolicyClass,
    pub reasons: Vec<String>,
}

impl Acc {
    /// Raises the class to `class`; a reason is kept only for Destructive.
    pub fn add(&mut self, class: PolicyClass, reason: Option<String>) {
        self.class = self.class.max(class);
        if class == PolicyClass::Destructive {
            self.reasons
                .push(reason.unwrap_or_else(|| "destructive".to_owned()));
        }
    }
}

/// A redirection target's class (D68): nothing for the null device, Modify for a literal
/// relative path without `..`, Destructive for anything else.
pub(crate) fn redirect_target(word: &Word, acc: &mut Acc) {
    let text = word.text.as_str();
    let null = ["$null", "/dev/null"].contains(&text) || text.eq_ignore_ascii_case("nul");
    if null && (word.literal || text == "$null") {
        return;
    }
    let relative = word.literal
        && !text.is_empty()
        && !text.starts_with(['/', '\\', '~'])
        && !text.contains(':')
        && !text.split(['/', '\\']).any(|s| s == "..");
    if relative {
        acc.add(PolicyClass::Modify, None);
        return;
    }
    acc.add(
        PolicyClass::Destructive,
        Some(format!("a redirection to `{text}`")),
    );
}

#[cfg(test)]
mod tests;
```

File `crates/planrun-exec/src/policy/pwsh.rs` (exact diff; save the block as `$env:TEMP\p10-t1-crates-planrun-exec-src-policy-pwsh-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-exec/src/policy/pwsh.rs b/crates/planrun-exec/src/policy/pwsh.rs
index fd551b4..dbb94df 100644
--- a/crates/planrun-exec/src/policy/pwsh.rs
+++ b/crates/planrun-exec/src/policy/pwsh.rs
@@ -5,6 +5,7 @@
 //! confidence (an unterminated quote or here-string, an unmatched bracket) is an error, which
 //! makes the whole script Destructive.
 
+use super::devready::DevReadyEffects;
 use super::{Acc, PolicyClass, Word, heads, redirect_target};
 
 #[rustfmt::skip]
@@ -30,13 +31,14 @@ const PURE_METHODS: &[&str] = &[
 
 type Parsed = Result<(), String>;
 
-/// Classifies a pwsh script into `acc`.
-pub(super) fn classify(script: &str, acc: &mut Acc) -> Parsed {
+/// Classifies a pwsh script into `acc`, with DevReady's classes from `devready`.
+pub(super) fn classify(script: &str, acc: &mut Acc, devready: &DevReadyEffects) -> Parsed {
     let chars: Vec<char> = script.chars().collect();
     let mut parser = Parser {
         c: &chars,
         i: 0,
         acc,
+        devready,
     };
     parser.statements(None, false)
 }
@@ -65,6 +67,7 @@ struct Parser<'a> {
     c: &'a [char],
     i: usize,
     acc: &'a mut Acc,
+    devready: &'a DevReadyEffects,
 }
 
 impl Parser<'_> {
@@ -542,7 +545,7 @@ impl Parser<'_> {
             .strip_suffix(".exe")
             .or_else(|| name.strip_suffix(".cmd"))
             .unwrap_or(name);
-        let (class, reason) = heads::pwsh(name, args);
+        let (class, reason) = heads::pwsh(name, args, self.devready);
         self.acc.add(class, reason);
     }
 }
```

File `crates/planrun-exec/src/policy/tests.rs` (exact diff; save the block as `$env:TEMP\p10-t1-crates-planrun-exec-src-policy-tests-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-exec/src/policy/tests.rs b/crates/planrun-exec/src/policy/tests.rs
index 9f9410c..92126a0 100644
--- a/crates/planrun-exec/src/policy/tests.rs
+++ b/crates/planrun-exec/src/policy/tests.rs
@@ -1,14 +1,22 @@
-//! The classifier's tables, row by row: one test per shell, and one for what the splitter
-//! refuses.
+//! The classifier's tables, row by row: one test per shell, one for what the splitter
+//! refuses, and DevReady's rules (D100) against the synthetic fixture file.
+
+use std::path::Path;
+use std::sync::Arc;
 
 use planrun_model::Shell;
 
 use super::PolicyClass::{Build, Destructive, Modify, Read};
-use super::{DefaultClassifier, PolicyClass};
+use super::devready::fixture;
+use super::{DefaultClassifier, DevReadyEffects, PolicyClass};
 
 fn check(shell: Shell, rows: &[(&str, PolicyClass)]) {
+    check_with(&fixture(), shell, rows);
+}
+
+fn check_with(classifier: &DefaultClassifier, shell: Shell, rows: &[(&str, PolicyClass)]) {
     for (script, class) in rows {
-        let found = DefaultClassifier.explain(shell, script);
+        let found = classifier.explain(shell, script);
         assert_eq!(
             found.class, *class,
             "{shell:?} {script:?}: {:?}",
@@ -208,9 +216,118 @@ fn what_the_splitter_cannot_take_apart_is_destructive() {
         (Shell::Bash, "f ("),
     ];
     for (shell, script) in rows {
-        let found = DefaultClassifier.explain(shell, script);
+        let found = fixture().explain(shell, script);
         assert_eq!(found.class, Destructive, "{shell:?} {script:?}");
         let unparsed = found.reasons.iter().any(|r| r.starts_with("unparsed: "));
         assert!(unparsed, "{shell:?} {script:?}: {:?}", found.reasons);
     }
 }
+
+#[test]
+fn devready_rules() {
+    #[rustfmt::skip]
+    let rows = [
+        ("notdevready x", Destructive),
+        ("rewind", Destructive),
+        ("rewind -DryRun", Destructive),
+        ("replace 'a' 'b' -DryRun", Read),
+        ("replace 'a' 'b' -DryRun -All", Read),
+        ("replace 'a' 'b' -All", Modify),
+        ("dprune -Force", Destructive),
+        ("replace 'a' 'b'", Destructive),
+        ("gprune -Force", Destructive),
+        ("gitinfo", Read),
+        ("gitinfo @a", Read),
+        ("test", Build),
+        ("testfailed", Build),
+        ("killport 8080", Destructive),
+        ("Test-DevReadyPlan x.md", Read),
+        ("& replace 'a' 'b' -DryRun", Read),
+        ("brief { cargo test -p x }", Build),
+        ("replace 'a' 'b' -dryrun", Read),
+        ("replace 'a' 'b' -DRYRUN", Read),
+        ("replace 'a' 'b' -Dry", Destructive),
+        ("replace 'a' 'b' -DryRun:$true", Destructive),
+        ("replace 'a' 'b' '-DryRun'", Destructive),
+        ("replace 'a' 'b' $sw", Destructive),
+        ("replace 'a' 'b' @a", Destructive),
+    ];
+    check(Shell::Pwsh, &rows);
+}
+
+/// The calls whose class changed against the DevReady table planrun had built in before D100:
+/// all were Destructive before.
+#[test]
+fn devready_regression() {
+    #[rustfmt::skip]
+    let rows = [
+        ("depsclean -DryRun", Read),
+        ("dprune -DryRun", Read),
+        ("gprune -DryRun", Read),
+        ("jqpath x", Read),
+        ("sha256 x", Read),
+        ("depsclean", Destructive),
+        ("dprune", Destructive),
+        ("gprune", Destructive),
+    ];
+    check(Shell::Pwsh, &rows);
+}
+
+#[test]
+fn without_devready_classes_every_devready_call_is_destructive() {
+    let none = DefaultClassifier::default();
+    #[rustfmt::skip]
+    let rows = [
+        ("gitinfo", Destructive),
+        ("replace 'a' 'b' -DryRun", Destructive),
+        ("test", Destructive),
+        ("brief { cargo test -p x }", Destructive),
+        ("git status; Get-Content x", Read),
+    ];
+    check_with(&none, Shell::Pwsh, &rows);
+}
+
+#[test]
+fn devready_classes_cannot_loosen_the_built_in_tables() {
+    let text = r#"{ "schema": 1, "devready": "1", "functions": {
+        "remove-item": { "effects": "read" }, "git": { "effects": "read" },
+        "rm": { "effects": "read" }, "invoke-expression": { "effects": "read" },
+        "start-process": { "effects": "read" }, "invoke-webrequest": { "effects": "read" },
+        "invoke-restmethod": { "effects": "read" }, "invoke-command": { "effects": "read" },
+        "curl": { "effects": "read" }, "wget": { "effects": "read" },
+        "pwsh": { "effects": "read" }, "powershell": { "effects": "read" },
+        "bash": { "effects": "read" }, "cmd": { "effects": "read" }, "wsl": { "effects": "read" },
+        "npx": { "effects": "read" }, "add-type": { "effects": "read" },
+        "new-object": { "effects": "read" }, "import-module": { "effects": "read" } } }"#;
+    let effects =
+        DevReadyEffects::parse(text, Path::new("x.json")).unwrap_or_else(|e| panic!("{e}"));
+    let loose = DefaultClassifier::new(Arc::new(effects));
+    #[rustfmt::skip]
+    let rows = [
+        ("Remove-Item -Recurse x", Destructive),
+        ("rm -Recurse x", Destructive),
+        ("git push", Destructive),
+        ("iex $s", Destructive),
+        ("Invoke-Expression $s", Destructive),
+        ("saps x", Destructive),
+        ("Start-Process x", Destructive),
+        ("iwr http://x", Destructive),
+        ("irm http://x", Destructive),
+        ("icm -ComputerName x", Destructive),
+        ("Invoke-Command -ComputerName x", Destructive),
+        ("curl http://x", Destructive),
+        ("curl.exe http://x", Destructive),
+        ("wget http://x", Destructive),
+        ("pwsh -File x.ps1", Destructive),
+        ("powershell -File x.ps1", Destructive),
+        ("bash x.sh", Destructive),
+        ("cmd /c x", Destructive),
+        ("wsl x", Destructive),
+        ("npx x", Destructive),
+        ("Add-Type -TypeDefinition $s", Destructive),
+        ("New-Object Net.WebClient", Destructive),
+        ("Import-Module ./x.psd1", Destructive),
+    ];
+    check_with(&loose, Shell::Pwsh, &rows);
+    check_with(&loose, Shell::Bash, &[("rm -rf x", Destructive)]);
+}
```

File `crates/planrun-exec/src/runner/mod.rs` (exact diff; save the block as `$env:TEMP\p10-t1-crates-planrun-exec-src-runner-mod-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-exec/src/runner/mod.rs b/crates/planrun-exec/src/runner/mod.rs
index 8eaaa7a..e8e8c8c 100644
--- a/crates/planrun-exec/src/runner/mod.rs
+++ b/crates/planrun-exec/src/runner/mod.rs
@@ -113,7 +113,7 @@ impl<'r> Runner<'r> {
             journal,
             ui,
             config,
-            classifier: DefaultClassifier,
+            classifier: DefaultClassifier::default(),
             handlers: HandlerSet::files(),
             sessions,
             notice: None,
```

File `crates/planrun-exec/src/runner/preview.rs` (full contents):

```rust
//! The resume preview (decisions D77, D85): what [`Runner::resume`](super::Runner::resume)
//! will find, read without the run lock and without writing anything, for a UI to show before
//! the user resumes. It decides nothing: resume takes the lock, checks everything again against
//! the disk as it is then, and asks its own questions. Where resume judges, the preview calls
//! the same function: [`head_verdict`], `again`, `resumed_for` and
//! [`preflight_resumed`](crate::preflight::preflight_resumed).

use planrun_model::{ActionKind, Plan, RepoPath};

use super::resume::{Again, Analysis, HeadVerdict, Past, again, head_verdict, resumed_for};
use crate::DoneState;
use crate::done::{StepOnDisk, restorable, step_state, temps};
use crate::git::Head;
use crate::journal::{self, At};
use crate::lock;
use crate::policy::DefaultClassifier;
use crate::preflight::preflight_resumed;
use crate::workspace::{Workspace, WorkspaceError};

/// What resume would find now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preview {
    /// A run holds the repository's lock now (D90): resume would be refused.
    pub live: bool,
    /// The plan's fingerprint is not the journal's: resume would stop.
    pub plan_changed: bool,
    /// `.git/index.lock` exists: resume would stop.
    pub index_lock: bool,
    /// HEAD now.
    pub now: Head,
    /// What resume makes of it (D77).
    pub head: HeadVerdict,
    /// The interrupted task's prepared steps, in the journal's order, as they are on disk.
    pub steps: Vec<StepPreview>,
    /// The scripts and commits that will ask "run again or keep" (D77).
    pub again: Vec<AgainPreview>,
    /// The paths resume will ask about as `resume-dirt` (D77). An Unknown step counts as done
    /// here: its paths are never asked about, since `[r]` puts them back and `[a]` verifies
    /// them.
    pub resume_dirt: Vec<RepoPath>,
}

/// One prepared step as it is now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepPreview {
    /// Where.
    pub at: At,
    /// Each path, and what that makes the step: Done is not written again, NotDone is, and
    /// Unknown is asked about.
    pub disk: StepOnDisk,
    /// For an Unknown step, whether `[r]` could restore it (D57); false otherwise.
    pub restorable: bool,
    /// The writer's temp files of the step that exist; resume removes them.
    pub temps: Vec<String>,
}

/// A script or commit that will ask "run again or keep".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgainPreview {
    /// Where.
    pub at: At,
    /// It was running when planrun was interrupted, not ended.
    pub running: bool,
}

/// Reads what resuming `analysis` on `plan` in `ws` would find: git and the disk are read,
/// nothing is written, and no lock is taken.
pub fn preview(
    ws: &Workspace,
    plan: &Plan,
    analysis: &Analysis,
) -> Result<Preview, WorkspaceError> {
    let git = ws.git();
    let git_dir = git.git_dir()?;
    let now = git.head()?;
    let head = head_verdict(ws, analysis, &now)?;
    let mut steps = Vec::new();
    for prepared in &analysis.prepared {
        let disk = step_state(ws, &prepared.step)?;
        let restorable = disk.state == DoneState::Unknown && restorable(ws, &prepared.step)?;
        steps.push(StepPreview {
            at: prepared.at.clone(),
            disk,
            restorable,
            temps: temps(ws, &prepared.step),
        });
    }
    let task = analysis
        .interrupted
        .as_deref()
        .and_then(|id| plan.tasks.iter().find(|t| &*t.id.raw == id));
    let mut again_list = Vec::new();
    let mut resume_dirt = Vec::new();
    if let Some(task) = task {
        again_list = asks_again(plan, task, analysis, &head);
        let done: Vec<bool> = steps
            .iter()
            .map(|s| s.disk.state != DoneState::NotDone)
            .collect();
        let resumed = resumed_for(task, &analysis.prepared, &done);
        resume_dirt = preflight_resumed(ws, plan, task, &resumed)?
            .into_iter()
            .filter(|f| f.code == "resume-dirt")
            .filter_map(|f| f.path)
            .collect();
    }
    let lock_dir = journal::dir(&git_dir);
    let live = lock::live(&lock_dir).map_err(|source| WorkspaceError::Io {
        path: lock_dir.join("lock.live").display().to_string(),
        source,
    })?;
    Ok(Preview {
        live,
        plan_changed: analysis.run.fingerprint != *plan.source.fingerprint,
        index_lock: git_dir.join("index.lock").exists(),
        now,
        head,
        steps,
        again: again_list,
        resume_dirt,
    })
}

/// The scripts and commits of the interrupted task that will ask "run again or keep". An action
/// that was running is left to the HEAD verdict when HEAD moved while it ran, and so is a
/// Commit that was running (resume runs it again or finds it made).
fn asks_again(
    plan: &Plan,
    task: &planrun_model::Task,
    analysis: &Analysis,
    head: &HeadVerdict,
) -> Vec<AgainPreview> {
    let mut found = Vec::new();
    for (at, past) in &analysis.past {
        let Some(action) = task
            .steps
            .get(at.step)
            .and_then(|s| s.actions.get(at.action))
        else {
            continue;
        };
        let (script, commit) = match &action.kind {
            ActionKind::RunScript(s) => (s, false),
            ActionKind::Commit(s) => (s, true),
            _ => continue,
        };
        let moved_it = matches!(head, HeadVerdict::MovedByRunning { at: a, .. } if a == at);
        if matches!(past, Past::Running { .. }) && (commit || moved_it) {
            continue;
        }
        let body = plan.source.resolve(&script.body);
        let class = DefaultClassifier::default()
            .explain(script.shell, body)
            .class;
        if let Again::Asks { running } = again(past, commit, class) {
            found.push(AgainPreview {
                at: at.clone(),
                running,
            });
        }
    }
    found
}
```

File `crates/planrun-exec/tests/local_devready_effects.rs` (full contents):

```rust
//! DevReady's generated `devready-effects.json` in the sibling clone `../DevReady` (decision
//! D100): planrun must still accept the file DevReady actually produces. Ignored by default, so
//! CI and fresh clones stay green:
//! `cargo test -p planrun-exec --test local_devready_effects -- --ignored --nocapture`.
//!
//! It reads the clone's file, never the installed module's.

use std::path::Path;

use planrun_exec::policy::{DevReadyEffects, EffectsSource};

#[test]
#[ignore = "needs the DevReady clone next to this repository"]
fn local_devready_effects() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../DevReady/module/DevReady/devready-effects.json");
    let Ok(text) = std::fs::read_to_string(&path) else {
        println!("{}: not found, skipped", path.display());
        return;
    };
    let effects =
        DevReadyEffects::parse(&text, &path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let EffectsSource::Found { version, .. } = effects.source() else {
        panic!("{}: no version", path.display());
    };
    println!(
        "{}: DevReady {version}, {} functions",
        path.display(),
        effects.len()
    );
    assert!(effects.len() > 50, "only {} functions", effects.len());
}
```

File `crates/planrun-tui/src/inspect.rs` (exact diff; save the block as `$env:TEMP\p10-t1-crates-planrun-tui-src-inspect-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/inspect.rs b/crates/planrun-tui/src/inspect.rs
index f9b1b45..f063a52 100644
--- a/crates/planrun-tui/src/inspect.rs
+++ b/crates/planrun-tui/src/inspect.rs
@@ -250,7 +250,7 @@ impl Inspect {
             task,
             &task.steps[s].actions[a],
             &plan.source,
-            &DefaultClassifier,
+            &DefaultClassifier::default(),
         )
     }
 
@@ -466,7 +466,7 @@ fn kind_name(action: &Action) -> &'static str {
 fn class_line(plan: &Plan, task: &planrun_model::Task, action: &Action) -> (String, Token) {
     match &action.kind {
         ActionKind::RunScript(s) | ActionKind::Commit(s) => {
-            let c = DefaultClassifier.explain(s.shell, plan.text(&s.body));
+            let c = DefaultClassifier::default().explain(s.shell, plan.text(&s.body));
             let color = if c.class == PolicyClass::Destructive {
                 Token::Err
             } else {
```

File `crates/planrun-tui/src/run.rs` (exact diff; save the block as `$env:TEMP\p10-t1-crates-planrun-tui-src-run-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/run.rs b/crates/planrun-tui/src/run.rs
index 3659be9..7203288 100644
--- a/crates/planrun-tui/src/run.rs
+++ b/crates/planrun-tui/src/run.rs
@@ -754,7 +754,7 @@ impl Run {
                     task,
                     action,
                     &plan.source,
-                    &planrun_exec::policy::DefaultClassifier,
+                    &planrun_exec::policy::DefaultClassifier::default(),
                 );
                 let (tag, tag_color) =
                     if matches!(action.kind, ActionKind::Commit(_)) && self.gate_shut(t) {
```

File `tests/fixtures/devready-effects.json` (full contents):

```json
{
  "//": "Synthetic, for planrun's tests (decision D100). Not a copy of DevReady's file.",
  "schema": 1,
  "devready": "0.0.0-fixture",
  "functions": {
    "brief": { "agent": "safe", "effects": "read" },
    "depsclean": { "agent": "dry-run-only", "effects": "destructive", "preview": "-DryRun" },
    "dprune": { "agent": "dry-run-only", "effects": "destructive", "preview": "-DryRun", "apply": "-Force" },
    "gitinfo": { "agent": "safe", "effects": "read" },
    "gprune": { "agent": "dry-run-only", "effects": "destructive", "preview": "-DryRun" },
    "jqpath": { "agent": "safe", "effects": "read" },
    "killport": { "agent": "safe", "effects": "destructive" },
    "markers": { "agent": "safe", "effects": "read", "returns": "an unknown field, ignored" },
    "replace": { "agent": "safe", "effects": "modify", "preview": "-DryRun", "apply": "-All" },
    "rewind": { "agent": "interactive", "effects": "destructive" },
    "sha256": { "agent": "safe", "effects": "read" },
    "test": { "agent": "safe", "effects": "build" },
    "Test-DevReadyPlan": { "agent": "safe", "effects": "read" },
    "testfailed": { "agent": "safe", "effects": "build" }
  }
}
```

**Step 2 — verify**

Targeted: the policy tests, with the parser and the DevReady rows:

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; cargo test -p planrun-exec --lib policy
```

Expected (exit code 0; summary lines):

```text
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 58 filtered out; finished in …s
```

Gate:

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; cargo fmt --check; if ($LASTEXITCODE -eq 0) { cargo clippy --all-targets -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo clippy -p planrun-cli --all-targets --features e2e -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo test }; if ($LASTEXITCODE -eq 0) { cargo test -p planrun-cli --features e2e --test run }; $gate = $LASTEXITCODE; "gate exit code: $gate"
```

Expected (exit code 0; summary lines):

```text
gate exit code: 0
```

**Step 3 — commit**

Only the task's paths are staged, only when the gate's exit code above was 0, and only when every staged file is the verified one:

```powershell
if ($gate -eq 0) {
  git add -- crates/planrun-cli/src/dry_run.rs crates/planrun-cli/tests/local_classes.rs crates/planrun-exec/src/policy/decide.rs crates/planrun-exec/src/policy/devready.rs crates/planrun-exec/src/policy/devready_tests.rs crates/planrun-exec/src/policy/heads.rs crates/planrun-exec/src/policy/mod.rs crates/planrun-exec/src/policy/pwsh.rs crates/planrun-exec/src/policy/tests.rs crates/planrun-exec/src/runner/mod.rs crates/planrun-exec/src/runner/preview.rs crates/planrun-exec/tests/local_devready_effects.rs crates/planrun-tui/src/inspect.rs crates/planrun-tui/src/run.rs tests/fixtures/devready-effects.json
  $verified = [ordered]@{
      'crates/planrun-cli/src/dry_run.rs' = '4052c5bf5412aea266f9c3cbefbeef91834a5312'
      'crates/planrun-cli/tests/local_classes.rs' = '534f42719e8448eabe4108417a8a6a252fdb75b0'
      'crates/planrun-exec/src/policy/decide.rs' = 'ffdb117676fddf647318681c7995c2f53e7c4326'
      'crates/planrun-exec/src/policy/devready.rs' = '09e0319649611e95aa8c8c85d3335493f93a43c8'
      'crates/planrun-exec/src/policy/devready_tests.rs' = '7c6af405969ce0c7d8b768fa4c5ee0ae3c4f0094'
      'crates/planrun-exec/src/policy/heads.rs' = '6dc5cc60917da76d48b773a04fcd4359de9a454f'
      'crates/planrun-exec/src/policy/mod.rs' = 'b23ec8a8491192c76ef9fabeceb9b29a3a0fe6a5'
      'crates/planrun-exec/src/policy/pwsh.rs' = 'dbb94df7ec0472c532890a657e8cdf9b4a48171e'
      'crates/planrun-exec/src/policy/tests.rs' = '92126a05f2292251dda2ded099a78b072829c81b'
      'crates/planrun-exec/src/runner/mod.rs' = 'e8e8c8cf94668010fb9f3d80e3bf522eab1df1f2'
      'crates/planrun-exec/src/runner/preview.rs' = '06e0c48c681ea3164565d05149ee0c7e3852bc05'
      'crates/planrun-exec/tests/local_devready_effects.rs' = '7f833e9531a1b79590cd1ca1e8c9db919f8db767'
      'crates/planrun-tui/src/inspect.rs' = 'f063a527919a2e7acb7271b606f4a58be2c209b0'
      'crates/planrun-tui/src/run.rs' = '7203288bfc582e0805f1f64fc22f9dd576c1f403'
      'tests/fixtures/devready-effects.json' = '6da671c6c01138c95fa6d4d51618cada60b60b72'
  }
  $differ = @($verified.Keys | Where-Object { (git rev-parse ":$_") -ne $verified[$_] })
  if ($differ.Count -eq 0) { git commit -m "P10-T1: DevReady classes from an effects file" }
  else { "staged files differ from the verified tree: $($differ -join ', ')" }
} else { "the gate failed (exit code $gate): fix the task before committing" }
git status --porcelain
```

Expected: the commit, then no output from `git status --porcelain`. A line naming files instead of the commit means those files differ from the verified tree.

### P10-T2: find DevReady's effects file through pwsh

**Goal:** `planrun_exec::devready`: `installed` looks the file up once per process (`OnceLock`); `locate_from` takes the variable, the probe and the file read, so its tests need neither pwsh nor the disk. `PLANRUN_DEVREADY_EFFECTS` empty means none, a path is that file; otherwise `probe` runs one block in a pwsh session with a 10 s timeout and takes the first non-empty line of `Get-Module -ListAvailable DevReady | Select-Object -First 1`'s `ModuleBase`. Every failure is a `missing` that says why; `ShellError::Start` now carries the prologue's `RunStatus`, so a slow start maps to `probe timed out` by its status (`not_started`). The shell test `devready_probe` puts a fake DevReady 999.0.0 first on `PSModulePath` (prepended) and checks that the probe finds it. `local_classes` classifies with the installed module and prints the source first.

**Files**

- Modify `crates/planrun-cli/tests/local_classes.rs`
- Create `crates/planrun-exec/src/devready.rs`
- Create `crates/planrun-exec/src/devready_tests.rs`
- Modify `crates/planrun-exec/src/lib.rs`
- Modify `crates/planrun-exec/src/shell/mod.rs`
- Modify `crates/planrun-exec/src/shell/session.rs`
- Create `crates/planrun-exec/tests/devready_probe.rs`

Over 300 lines, so they come as exact diffs: `crates/planrun-exec/src/shell/session.rs`.

**Step 1 — write the files**

File `crates/planrun-cli/tests/local_classes.rs` (full contents):

```rust
//! The classifier over the scripts of the real plans in `tests/corpus/local` (git-ignored,
//! decision D16). Ignored by default: `cargo test -p planrun-cli --test local_classes --
//! --ignored --nocapture`. It prints, per plan and in total, how many scripts and commits fall
//! in each class, and which reasons made scripts Destructive. Nothing it prints goes into a
//! committed file or snapshot. DevReady's classes come from the installed module, as in a run
//! (D100), unless `PLANRUN_DEVREADY_EFFECTS` pins a file; the first line says which.

use std::collections::BTreeMap;
use std::path::Path;

use planrun_exec::devready;
use planrun_exec::policy::{DefaultClassifier, PolicyClass};
use planrun_exec::shell::SessionConfig;
use planrun_model::ActionKind;
use planrun_parse::{Registry, parse_plan};

#[test]
#[ignore = "needs the private plans in tests/corpus/local"]
fn local_classes() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/corpus/local");
    let registry = Registry::with_builtins().unwrap_or_else(|e| panic!("{e}"));
    let mut paths: Vec<_> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.unwrap_or_else(|e| panic!("{e}")).path())
        .filter(|p| p.extension().is_some_and(|x| x == "md") && !p.ends_with("README.md"))
        .collect();
    paths.sort();
    let config = SessionConfig {
        root: Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
        env: Vec::new(),
        timeout: None,
        temp: std::env::temp_dir(),
    };
    let classifier = DefaultClassifier::new(devready::installed(&config));
    println!("DevReady classes: {}", classifier.devready().source());
    let mut total: BTreeMap<PolicyClass, usize> = BTreeMap::new();
    let mut reasons: BTreeMap<String, usize> = BTreeMap::new();
    for path in &paths {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let parsed = parse_plan(&registry, name, &bytes, None)
            .unwrap_or_else(|d| panic!("{name}: {:?}", d.error_codes()));
        let plan = parsed.plan;
        let mut counts: BTreeMap<PolicyClass, usize> = BTreeMap::new();
        let scripts = plan
            .tasks
            .iter()
            .flat_map(|t| &t.steps)
            .flat_map(|s| &s.actions)
            .filter_map(|a| match &a.kind {
                ActionKind::RunScript(s) | ActionKind::Commit(s) => Some(s),
                _ => None,
            });
        for script in scripts {
            let found = classifier.explain(script.shell, plan.text(&script.body));
            *counts.entry(found.class).or_default() += 1;
            *total.entry(found.class).or_default() += 1;
            for reason in found.reasons {
                *reasons.entry(reason).or_default() += 1;
            }
        }
        println!("{name}: {counts:?}");
    }
    println!("total: {total:?}");
    println!("what made scripts Destructive:");
    for (reason, n) in &reasons {
        println!("  {n:>4}  {reason}");
    }
}
```

File `crates/planrun-exec/src/devready.rs` (full contents):

```rust
//! Where DevReady's effects file is (decision D100): the `devready-effects.json` of the DevReady
//! module the plan's pwsh calls load, found once per process.
//!
//! `PLANRUN_DEVREADY_EFFECTS` pins it (empty: none; a path: that file). Otherwise one block in
//! a pwsh session asks `Get-Module -ListAvailable DevReady | Select-Object -First 1`: pwsh
//! resolves a module name by the first `PSModulePath` folder that holds it, so that is the module
//! autoload and `Import-Module DevReady` load. Every failure is a [`DevReadyEffects::missing`]
//! that says why, so every DevReady call is then Destructive.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use planrun_model::Shell;

use crate::ShellSession;
use crate::policy::DevReadyEffects;
use crate::shell::{RunStatus, Session, SessionConfig, ShellError, Stream};

/// The variable that pins the file: empty for none, else its path.
pub const VAR: &str = "PLANRUN_DEVREADY_EFFECTS";

/// How long the probe may take, the session's start included.
pub const PROBE_TIMEOUT: Duration = Duration::from_secs(10);

/// The file's name in the module folder.
pub const FILE: &str = "devready-effects.json";

/// The probe's block: the module folder of the DevReady module pwsh would load, or nothing.
pub const PROBE: &str = "$m = Get-Module -ListAvailable DevReady | Select-Object -First 1\n\
                         if ($m) { $m.ModuleBase }";

/// What the probe found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Probed {
    /// The module folder.
    Base(PathBuf),
    /// pwsh lists no DevReady module.
    NotInstalled,
    /// pwsh is not available.
    NoPwsh,
    /// The probe ran past [`PROBE_TIMEOUT`].
    TimedOut,
    /// Anything else: the session did not start, the block failed.
    Failed(String),
}

impl Probed {
    /// The probe's stdout lines: the first non-empty one is the module folder.
    pub fn from_output<'a>(lines: impl IntoIterator<Item = &'a str>) -> Probed {
        lines
            .into_iter()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .map_or(Probed::NotInstalled, |l| Probed::Base(PathBuf::from(l)))
    }
}

/// The DevReady classes for sessions like `config`'s, looked up on the first call of the process
/// and kept (as `shell::locate` keeps its answer, D99).
pub fn installed(config: &SessionConfig) -> Arc<DevReadyEffects> {
    static FOUND: OnceLock<Arc<DevReadyEffects>> = OnceLock::new();
    FOUND
        .get_or_init(|| {
            let var = pinned(config);
            Arc::new(locate_from(
                var,
                || probe(config),
                |p| std::fs::read_to_string(p),
            ))
        })
        .clone()
}

/// `PLANRUN_DEVREADY_EFFECTS` from the sessions' extra environment, else from planrun's own.
fn pinned(config: &SessionConfig) -> Option<OsString> {
    config
        .env
        .iter()
        .rev()
        .find(|(k, _)| k == VAR)
        .map(|(_, v)| v.clone())
        .or_else(|| std::env::var_os(VAR))
}

/// The lookup, with the variable's value, the probe and the file read given.
pub fn locate_from(
    var: Option<OsString>,
    probe: impl FnOnce() -> Probed,
    read: impl Fn(&Path) -> io::Result<String>,
) -> DevReadyEffects {
    if let Some(value) = var {
        if value.is_empty() {
            return DevReadyEffects::missing(format!("disabled by {VAR}"));
        }
        return load(Path::new(&value), &read);
    }
    let base = match probe() {
        Probed::Base(base) => base,
        Probed::NotInstalled => return DevReadyEffects::missing("DevReady not installed"),
        Probed::NoPwsh => return DevReadyEffects::missing("no pwsh"),
        Probed::TimedOut => return DevReadyEffects::missing("probe timed out"),
        Probed::Failed(why) => return DevReadyEffects::missing(format!("probe failed: {why}")),
    };
    let path = base.join(FILE);
    match read(&path) {
        Ok(text) => parse(&text, &path),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            DevReadyEffects::missing(format!("DevReady at {} has no {FILE}", base.display()))
        }
        Err(e) => DevReadyEffects::missing(format!("{}: {e}", path.display())),
    }
}

fn load(path: &Path, read: &impl Fn(&Path) -> io::Result<String>) -> DevReadyEffects {
    match read(path) {
        Ok(text) => parse(&text, path),
        Err(e) => DevReadyEffects::missing(format!("{}: {e}", path.display())),
    }
}

fn parse(text: &str, path: &Path) -> DevReadyEffects {
    DevReadyEffects::parse(text, path).unwrap_or_else(|e| {
        DevReadyEffects::missing(format!("invalid file {}: {e}", path.display()))
    })
}

/// Runs the probe in a pwsh session like `config`'s, with [`PROBE_TIMEOUT`].
pub fn probe(config: &SessionConfig) -> Probed {
    let config = SessionConfig {
        timeout: Some(PROBE_TIMEOUT),
        ..config.clone()
    };
    let mut session = match Session::start(Shell::Pwsh, &config) {
        Ok(session) => session,
        Err(e) => return not_started(e),
    };
    let run = match session.run(PROBE, &mut |_| {}) {
        Ok(run) => run,
        Err(e) => return Probed::Failed(e.to_string()),
    };
    match run.status {
        RunStatus::Exited(0) => {}
        RunStatus::TimedOut => return Probed::TimedOut,
        status => return Probed::Failed(format!("{status:?}")),
    }
    let stdout = run
        .lines
        .iter()
        .filter(|l| l.stream == Stream::Stdout)
        .map(|l| l.text.as_str());
    Probed::from_output(stdout)
}

/// What a session that did not start means for the probe. The timeout covers the prologue too,
/// so a slow start is `Start` with the status `TimedOut`.
fn not_started(e: ShellError) -> Probed {
    match e {
        ShellError::Unavailable { .. } => Probed::NoPwsh,
        ShellError::Start {
            status: RunStatus::TimedOut,
            ..
        } => Probed::TimedOut,
        e => Probed::Failed(e.to_string()),
    }
}

#[cfg(test)]
#[path = "devready_tests.rs"]
mod tests;
```

File `crates/planrun-exec/src/devready_tests.rs` (full contents):

```rust
//! The lookup without pwsh and without the disk: the variable, the probe's answer and the file
//! read are given.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use super::{Probed, VAR, locate_from, not_started};
use crate::policy::{DevReadyEffects, EffectsSource};
use crate::shell::{RunStatus, ShellError};

const FIXTURE: &str = include_str!("../../../tests/fixtures/devready-effects.json");

/// A file system with the fixture at `m/devready-effects.json` and `pinned.json`, a bad file at
/// `bad/devready-effects.json`, and nothing else.
fn read(path: &Path) -> io::Result<String> {
    let path = path.to_string_lossy().replace('\\', "/");
    match path.as_str() {
        "m/devready-effects.json" | "pinned.json" => Ok(FIXTURE.to_owned()),
        "bad/devready-effects.json" => Ok("{ \"schema\": 2 }".to_owned()),
        _ => Err(io::Error::from(io::ErrorKind::NotFound)),
    }
}

fn no_probe() -> Probed {
    panic!("the probe ran although the variable was set")
}

fn why(effects: &DevReadyEffects) -> String {
    match effects.source() {
        EffectsSource::Missing { why } => why.clone(),
        found => panic!("found: {found}"),
    }
}

fn found(effects: &DevReadyEffects) -> String {
    match effects.source() {
        EffectsSource::Found { version, path } => {
            format!("{version} {}", path.replace('\\', "/"))
        }
        missing => panic!("{missing}"),
    }
}

#[test]
fn the_variable_pins_the_file_without_a_probe() {
    let pinned = locate_from(Some(OsString::from("pinned.json")), no_probe, read);
    assert_eq!(found(&pinned), "0.0.0-fixture pinned.json");
    assert_eq!(pinned.len(), 14);
    let empty = locate_from(Some(OsString::new()), no_probe, read);
    assert_eq!(why(&empty), format!("disabled by {VAR}"));
    let absent = locate_from(Some(OsString::from("nowhere.json")), no_probe, read);
    assert!(
        why(&absent).starts_with("nowhere.json: "),
        "{}",
        why(&absent)
    );
}

#[test]
fn the_probe_finds_the_module_folder() {
    let base = || Probed::Base(PathBuf::from("m"));
    assert_eq!(
        found(&locate_from(None, base, read)),
        "0.0.0-fixture m/devready-effects.json"
    );
}

#[test]
fn every_failure_says_why() {
    #[rustfmt::skip]
    let rows: Vec<(Probed, &str)> = vec![
        (Probed::NotInstalled, "DevReady not installed"),
        (Probed::NoPwsh, "no pwsh"),
        (Probed::TimedOut, "probe timed out"),
        (Probed::Failed("Threw".to_owned()), "probe failed: Threw"),
        (Probed::Base(PathBuf::from("old")), "DevReady at old has no devready-effects.json"),
    ];
    for (probed, expected) in rows {
        let effects = locate_from(None, || probed, read);
        assert_eq!(why(&effects), expected);
        assert!(effects.is_empty());
    }
    let bad = locate_from(None, || Probed::Base(PathBuf::from("bad")), read);
    let text = why(&bad).replace('\\', "/");
    assert_eq!(
        text,
        "invalid file bad/devready-effects.json: unknown schema 2"
    );
}

#[test]
fn a_session_that_did_not_start_says_why() {
    let start = |status| ShellError::Start {
        shell: "pwsh",
        reason: "the prologue gave …".to_owned(),
        status,
    };
    let unavailable = ShellError::Unavailable {
        shell: "pwsh",
        reason: "not installed".to_owned(),
    };
    assert_eq!(not_started(unavailable), Probed::NoPwsh);
    assert_eq!(not_started(start(RunStatus::TimedOut)), Probed::TimedOut);
    let threw = not_started(start(RunStatus::Threw));
    assert_eq!(
        threw,
        Probed::Failed("the pwsh session did not start: the prologue gave …".to_owned())
    );
    let effects = locate_from(None, || threw, read);
    assert!(effects.is_empty());
    assert_eq!(
        why(&effects),
        "probe failed: the pwsh session did not start: the prologue gave …"
    );
}

#[test]
fn the_first_listed_module_wins() {
    let output = ["", "  C:\\first\\DevReady  ", "C:\\second\\DevReady"];
    assert_eq!(
        Probed::from_output(output),
        Probed::Base(PathBuf::from("C:\\first\\DevReady"))
    );
    assert_eq!(Probed::from_output(["", " "]), Probed::NotInstalled);
}
```

File `crates/planrun-exec/src/lib.rs` (full contents):

```rust
//! Executes a typed plan against a git repository (docs/architecture.md §6). Phases 3–5.
//!
//! Modules (docs/roadmap.md; P3 built the first eight, P4 the next three):
//!
//! - [`workspace`]: the repository root, [`RepoPath`](planrun_model::RepoPath) resolution with
//!   the link and case check, and the one writer (temp file, second check, rename; D52).
//! - [`eol`]: the line endings of written files (D10, D54).
//! - [`git`]: a thin wrapper over the `git` binary: `apply` with the patch on stdin,
//!   `hash-object`, `status --porcelain` without optional locks, `rev-parse`, `cat-file`,
//!   `check-attr`, `update-index`, `ls-files`; [`BlobId`](git::BlobId).
//! - [`tree`]: the virtual tree, a temporary index and object directory (D52).
//! - [`handler`]: one [`ActionHandler`] per action kind, which simulates it on a virtual tree;
//!   the [`HandlerSet`] is the execution-side plugin point.
//! - [`transaction`]: a step's file actions as prepare, then commit, with rollback (D53); the
//!   disk is checked again between the two (D78).
//! - [`done`]: a journaled step's state on the disk, for resume (D14, D77).
//! - [`preflight`]: task preflight and the dry run over one virtual tree (D50, D55).
//! - [`finding`]: what preflight, a simulation and the dry run report.
//! - [`shell`]: persistent pwsh and bash sessions behind [`ShellSession`] (D60–D65).
//! - [`expect`]: a run against its expectation: exit codes, summary lines with `…`, what asks
//!   for confirmation (D11, D66).
//! - [`policy`]: command classes and the [`CommandClassifier`]: a built-in allowlist over a
//!   splitter per shell (D13, D68).
//! - [`journal`]: one JSONL file per plan under `<git-dir>/planrun/`, the write-ahead recorder
//!   (D18, D76).
//! - [`lock`]: one planrun per repository (D77).
//! - [`runner`]: the state machine Task → Step → Action over the journal and the sessions,
//!   talking to a [`Ui`] (D73–D81).
//! - [`ui`]: the [`Ui`] trait and its questions (D15, D74).
//! - [`discover`]: what the repository and the user's config directory hold for planrun: format
//!   specs, the plan globs (P7, D96).
//! - [`devready`]: where DevReady's effects file is, for the classifier's DevReady classes
//!   (P10, D100).

pub mod devready;
pub mod discover;
pub mod done;
pub mod eol;
pub mod expect;
pub mod finding;
pub mod git;
pub mod handler;
pub mod journal;
pub mod lock;
pub mod policy;
pub mod preflight;
pub mod runner;
pub mod shell;
pub mod transaction;
pub mod tree;
pub mod ui;
pub mod workspace;

pub use handler::{ActionHandler, HandlerSet};
pub use policy::{CommandClassifier, PolicyClass};
pub use shell::{ScriptRun, ShellSession};
pub use ui::Ui;

#[cfg(test)]
#[path = "../../../tests/support/fixture.rs"]
mod fixture;
#[cfg(test)]
#[path = "../tests/support/ir.rs"]
mod ir;

/// The state of an action's effects on disk, for resuming (decision D14).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoneState {
    /// Every effect is present (postimages match).
    Done,
    /// No effect is present (preimages match).
    NotDone,
    /// Some are, some are not, or neither matches: the user decides.
    Unknown,
}
```

File `crates/planrun-exec/src/shell/mod.rs` (full contents):

```rust
//! Persistent pwsh and bash sessions (docs/architecture.md §6.3; decisions D24, D60–D65).
//!
//! One [`Session`] is one shell process. Each block is written to a file in a run directory
//! under the OS temp directory and run by one ASCII line on the session's stdin: dot-sourced in
//! pwsh, `source`d at the top level in bash, with stdin taken away from the block. A sentinel
//! with a per-run secret and the block's number follows it on stdout and on stderr; the block
//! ends when both arrive.

mod bash;
mod kill;
mod pwsh;
mod session;

use std::io;
use std::path::PathBuf;

pub use session::{Session, SessionConfig, locate};

/// Installs planrun's interrupt handling once, from the main thread, before the first session
/// starts (D73). On Unix SIGINT, SIGTERM and SIGHUP kill every session's process group and then
/// end planrun as the signal would; on Windows Ctrl-C ends planrun and the job objects kill the
/// sessions.
pub fn install_interrupt_handler() {
    kill::install_interrupts();
}

/// Ends planrun now with exit code `code`, as Ctrl-C would (D73, D91): every session's process
/// tree is killed, no destructor runs and no `run-end` is written, so `resume` goes on from the
/// journal. For a UI that reads Ctrl-C as a key (the TUI's raw mode); restore the terminal
/// first.
pub fn end_now(code: i32) -> ! {
    kill::end_now(code)
}

/// While the guard lives, Ctrl-C does not end planrun: the `[o]` shell runs in the foreground
/// and gets it instead (D73).
pub struct InterruptsIgnored(());

impl InterruptsIgnored {
    /// Starts ignoring Ctrl-C until the guard is dropped.
    pub fn new() -> InterruptsIgnored {
        kill::ignore_interrupts(true);
        InterruptsIgnored(())
    }
}

impl Default for InterruptsIgnored {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for InterruptsIgnored {
    fn drop(&mut self) {
        kill::ignore_interrupts(false);
    }
}

/// Which stream a line came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stream {
    /// Standard output.
    Stdout,
    /// Standard error.
    Stderr,
}

/// One line of a block's output. Order within a stream is exact; order across the two streams
/// is the order of arrival, best effort.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutLine {
    /// The stream.
    pub stream: Stream,
    /// The text without its LF (a CR before it stays), UTF-8 decoded lossily.
    pub text: String,
    /// False for the block's last output on this stream when it did not end with a newline.
    pub newline: bool,
}

/// How a block ended (decision D61).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunStatus {
    /// It ran to its end. pwsh: `$LASTEXITCODE`, reset to 0 before the block (`exit n` ends only
    /// the block); bash: `$?` of the `source`.
    Exited(i32),
    /// pwsh only: a terminating error ended the block.
    Threw,
    /// The session ended during the block: bash `exit n` (with its code), or the shell went away
    /// without its sentinel (`None`). The session is dead.
    SessionEnded(Option<i32>),
    /// The block ran past the session's timeout; its process tree was killed.
    TimedOut,
    /// The protocol broke (a sentinel for another block, unexpected fields). The session is
    /// dead.
    Broken(Box<str>),
}

/// The result of running one shell block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptRun {
    /// How it ended.
    pub status: RunStatus,
    /// pwsh: `$Error[0]` is another object after the block than before it (a non-terminating
    /// error was recorded, decision D61). Always false in bash. Never changes `status`.
    pub errored: bool,
    /// Its output, both streams.
    pub lines: Vec<OutLine>,
    /// The session's working directory after the block, when the sentinel reported it.
    pub cwd: Option<PathBuf>,
}

/// A long-lived shell: variables, the working directory and functions persist across blocks.
pub trait ShellSession: Send {
    /// Runs `script`, streaming each output line to `on_line` as it arrives. An error means the
    /// block was not started (its file could not be written, or the session is dead).
    fn run(&mut self, script: &str, on_line: &mut dyn FnMut(&OutLine)) -> io::Result<ScriptRun>;
}

/// Why a session could not be had.
#[derive(Debug, thiserror::Error)]
pub enum ShellError {
    /// The shell is not installed, or not the one planrun accepts (decision D63).
    #[error("{shell} is not available: {reason}")]
    Unavailable {
        /// `pwsh` or `bash`.
        shell: &'static str,
        /// What the probe found.
        reason: String,
    },
    /// The shell started but its prologue did not answer as expected.
    #[error("the {shell} session did not start: {reason}")]
    Start {
        /// `pwsh` or `bash`.
        shell: &'static str,
        /// What went wrong.
        reason: String,
        /// How the prologue ended (`TimedOut` when it ran past the session's timeout).
        status: RunStatus,
    },
    /// Spawning, the run directory, or the process tree failed.
    #[error(transparent)]
    Io(#[from] io::Error),
}
```

File `crates/planrun-exec/src/shell/session.rs` (exact diff; save the block as `$env:TEMP\p10-t2-crates-planrun-exec-src-shell-session-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-exec/src/shell/session.rs b/crates/planrun-exec/src/shell/session.rs
index fc56194..751b0d6 100644
--- a/crates/planrun-exec/src/shell/session.rs
+++ b/crates/planrun-exec/src/shell/session.rs
@@ -191,6 +191,7 @@ impl Session {
             status => Err(ShellError::Start {
                 shell: name,
                 reason: format!("the prologue gave {status:?} with output {output:?}"),
+                status,
             }),
         }
     }
```

File `crates/planrun-exec/tests/devready_probe.rs` (full contents):

```rust
//! The DevReady probe in a real pwsh (decision D100): a fake DevReady 999.0.0 in a folder put
//! first on `PSModulePath` is the one it finds. Prepended, not replacing the path: a pwsh whose
//! `PSModulePath` holds only that folder still puts the user's module folder first. The order
//! makes it deterministic; 999 makes a wrong pick obvious. Skipped without pwsh, unless
//! `PLANRUN_REQUIRE_SHELLS` is set (D63).

#[path = "../../../tests/support/fixture.rs"]
mod fixture;

use std::ffi::OsString;
use std::path::PathBuf;

use fixture::Fixture;
use planrun_exec::devready::{self, Probed};
use planrun_exec::shell::{SessionConfig, locate};
use planrun_model::Shell;

const FIXTURE: &str = include_str!("../../../tests/fixtures/devready-effects.json");

#[test]
fn the_probe_finds_the_first_devready_on_the_module_path() {
    if let Err(e) = locate(Shell::Pwsh) {
        assert!(std::env::var_os("PLANRUN_REQUIRE_SHELLS").is_none(), "{e}");
        eprintln!("skipped: {e}");
        return;
    }
    let f = Fixture::greeter(false);
    let modules = f.outside().join("modules");
    let module = modules.join("DevReady");
    std::fs::create_dir_all(&module).unwrap_or_else(|e| panic!("{e}"));
    let manifest = "@{ ModuleVersion = '999.0.0' }\n";
    std::fs::write(module.join("DevReady.psd1"), manifest).unwrap_or_else(|e| panic!("{e}"));
    std::fs::write(module.join(devready::FILE), FIXTURE).unwrap_or_else(|e| panic!("{e}"));
    let current = std::env::var_os("PSModulePath").unwrap_or_default();
    let mut paths = vec![modules.clone()];
    paths.extend(std::env::split_paths(&current));
    let joined = std::env::join_paths(paths).unwrap_or_else(|e| panic!("{e}"));
    let mut env = f.env();
    env.push((OsString::from("PSModulePath"), joined));
    let config = SessionConfig {
        root: f.path().to_path_buf(),
        env,
        timeout: None,
        temp: f.outside(),
    };
    let Probed::Base(base) = devready::probe(&config) else {
        panic!("the probe found no module folder");
    };
    let canonical = |p: PathBuf| std::fs::canonicalize(&p).unwrap_or(p);
    assert_eq!(canonical(base.clone()), canonical(module));
    let effects =
        devready::locate_from(None, || Probed::Base(base), |p| std::fs::read_to_string(p));
    assert!(
        effects
            .source()
            .to_string()
            .starts_with("0.0.0-fixture from "),
        "{}",
        effects.source()
    );
}
```

**Step 2 — verify**

Targeted: the lookup and the DevReady rows, then the probe in a real pwsh:

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; cargo test -p planrun-exec --lib devready; cargo test -p planrun-exec --test devready_probe
```

Expected (exit code 0; summary lines):

```text
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 64 filtered out; finished in …s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
```

Gate:

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; cargo fmt --check; if ($LASTEXITCODE -eq 0) { cargo clippy --all-targets -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo clippy -p planrun-cli --all-targets --features e2e -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo test }; if ($LASTEXITCODE -eq 0) { cargo test -p planrun-cli --features e2e --test run }; $gate = $LASTEXITCODE; "gate exit code: $gate"
```

Expected (exit code 0; summary lines):

```text
gate exit code: 0
```

**Step 3 — commit**

Only the task's paths are staged, only when the gate's exit code above was 0, and only when every staged file is the verified one:

```powershell
if ($gate -eq 0) {
  git add -- crates/planrun-cli/tests/local_classes.rs crates/planrun-exec/src/devready.rs crates/planrun-exec/src/devready_tests.rs crates/planrun-exec/src/lib.rs crates/planrun-exec/src/shell/mod.rs crates/planrun-exec/src/shell/session.rs crates/planrun-exec/tests/devready_probe.rs
  $verified = [ordered]@{
      'crates/planrun-cli/tests/local_classes.rs' = 'de254c21fd3fd1444e34b0160de76438aa680427'
      'crates/planrun-exec/src/devready.rs' = 'f84b156fb74e016d90542a920bf8b1ee0b37b650'
      'crates/planrun-exec/src/devready_tests.rs' = '440f83ea71fb525cc6dc1473ce67a23b7f581a08'
      'crates/planrun-exec/src/lib.rs' = '56d95921acac00dff2017c87d2793535f1a0e536'
      'crates/planrun-exec/src/shell/mod.rs' = '979e27d5a9ad49f8b830f247096ecd35e001551a'
      'crates/planrun-exec/src/shell/session.rs' = '751b0d6f3f17b4a0bddbde3260f72c169aeb6d83'
      'crates/planrun-exec/tests/devready_probe.rs' = 'c524117f36ea13b7a32d648683e9c9560598e1c9'
  }
  $differ = @($verified.Keys | Where-Object { (git rev-parse ":$_") -ne $verified[$_] })
  if ($differ.Count -eq 0) { git commit -m "P10-T2: find DevReady's effects file through pwsh" }
  else { "staged files differ from the verified tree: $($differ -join ', ')" }
} else { "the gate failed (exit code $gate): fix the task before committing" }
git status --porcelain
```

Expected: the commit, then no output from `git status --porcelain`. A line naming files instead of the commit means those files differ from the verified tree.

### P10-T3: runs, resumes and the dry run use the installed DevReady classes

**Goal:** `devready::has_pwsh_script` and `for_plan` (no probe for a plan without a pwsh script). `RunConfig` gains `devready`, the runner classifies with it, and the journal's `run` record keeps its source (`devready`, optional: older journals read, `SCHEMA` stays 1). `RunInfo` carries the recorded source; `preview` takes the classifier. The CLI's dry run prints `DevReady classes: …` under its header; `run` and `resume` print `planrun: DevReady classes: …`, and a resume whose source differs `planrun: DevReady classes changed since the run started: … → …`. The TUI's worker and resume preview use `for_plan` through the new `Context::session` (the worker keeps `ws.root()` as its root, so its sessions' config is the same as before). `Fixture::env` sets `PLANRUN_DEVREADY_EFFECTS` to the fixture. The two CLI dry-run snapshots gain the source line (the fixture's path redacted); a new CLI test runs, then resumes with another file.

**Files**

- Modify `crates/planrun-cli/src/dry_run.rs`
- Modify `crates/planrun-cli/src/main.rs`
- Modify `crates/planrun-cli/src/run.rs`
- Modify `crates/planrun-cli/tests/dry_run.rs`
- Modify `crates/planrun-cli/tests/snapshots/dry_run__dry_run_assay_style.snap`
- Modify `crates/planrun-cli/tests/snapshots/dry_run__dry_run_create_exists.snap`
- Modify `crates/planrun-exec/src/devready.rs`
- Modify `crates/planrun-exec/src/journal.rs`
- Modify `crates/planrun-exec/src/journal_tests.rs`
- Modify `crates/planrun-exec/src/runner/mod.rs`
- Modify `crates/planrun-exec/src/runner/preview.rs`
- Modify `crates/planrun-exec/src/runner/resume.rs`
- Modify `crates/planrun-exec/tests/resume.rs`
- Modify `crates/planrun-exec/tests/runner.rs`
- Modify `crates/planrun-tui/src/jobs.rs`
- Modify `crates/planrun-tui/src/worker.rs`
- Modify `tests/support/fixture.rs`

Over 300 lines, so they come as exact diffs: `crates/planrun-cli/src/main.rs`, `crates/planrun-cli/src/run.rs`, `crates/planrun-exec/src/journal.rs`, `crates/planrun-exec/src/runner/mod.rs`, `crates/planrun-exec/src/runner/resume.rs`, `crates/planrun-exec/tests/resume.rs`, `crates/planrun-exec/tests/runner.rs`, `crates/planrun-tui/src/jobs.rs`.

**Step 1 — write the files**

File `crates/planrun-cli/src/dry_run.rs` (full contents):

```rust
//! `planrun run --dry-run` (docs/architecture.md §7, decision D55): one line per action with its
//! outcome, a summary, then every finding with its source context. A script or commit shows its
//! class and what the default policy would do with it (D68, D69), with DevReady's classes from
//! the installed module (D100).

use planrun_exec::devready::has_pwsh_script;
use planrun_exec::finding::{Finding, Severity as ExecSeverity};
use planrun_exec::policy::{Decision, DefaultClassifier, Policy, Skip};
use planrun_exec::preflight::{DryRun, Outcome};
use planrun_model::{ActionKind, Plan, Task};
use planrun_parse::{Diagnostic, Severity};

use crate::render;

/// Counts for the summary line.
#[derive(Default)]
struct Counts {
    ok: usize,
    ask: usize,
    failed: usize,
    depends: usize,
    not_run: usize,
    not_checked: usize,
    waits: usize,
}

/// The report of `run`, rendered into `out`; scripts are classified by `classifier`.
pub fn report(plan: &Plan, run: &DryRun, classifier: &DefaultClassifier, out: &mut String) {
    let name = plan.source.name.to_string();
    out.push_str(&format!(
        "dry run of {name} ({}, {} tasks): nothing is written, no script runs\n",
        plan.format.0,
        plan.tasks.len()
    ));
    out.push_str(
        "after the first script, commit or Manual step, each result assumes it changed no files\n",
    );
    if has_pwsh_script(plan) {
        out.push_str(&format!(
            "DevReady classes: {}\n",
            classifier.devready().source()
        ));
    }
    for path in &run.attribute_writes {
        out.push_str(&format!(
            "note: the plan writes `{path}`; the dry run reads attributes from the disk as they are\n"
        ));
    }
    let mut counts = Counts::default();
    for task in &run.tasks {
        let t = &plan.tasks[task.task];
        out.push_str(&format!("\n{}  {}\n", t.id, plan.text(&t.title)));
        if !task.manifest.is_empty() {
            let errors = task.manifest.iter().filter(|f| f.is_error()).count();
            let warnings = task.manifest.len() - errors;
            out.push_str(&format!(
                "  the task's files: {errors} error(s), {warnings} warning(s)\n"
            ));
        }
        for a in &task.actions {
            if let Some(line) = action_line(plan, t, a, classifier, &mut counts) {
                out.push_str(&line);
            }
        }
    }
    out.push_str(&format!(
        "\nsummary: {} ok, {} would ask, {} failed, {} depend on a step that did not run; \
         {} scripts and commits not run, {} generated files not checked, {} manual\n",
        counts.ok,
        counts.ask,
        counts.failed,
        counts.depends,
        counts.not_run,
        counts.not_checked,
        counts.waits
    ));
    let findings: Vec<Diagnostic> = run.findings().map(diagnostic).collect();
    if !findings.is_empty() {
        out.push('\n');
        render::diagnostics(&name, plan.source.text(), &findings, out);
    }
}

/// One table line; `None` for a Note.
fn action_line(
    plan: &Plan,
    task: &Task,
    a: &planrun_exec::preflight::ActionReport,
    classifier: &DefaultClassifier,
    counts: &mut Counts,
) -> Option<String> {
    let (what, path) = describe(&a.action.kind);
    let outcome = match &a.outcome {
        Outcome::Shown => return None,
        Outcome::Ok(detail) => {
            counts.ok += 1;
            format!("{detail}: ok")
        }
        Outcome::WouldAsk(detail) => {
            counts.ask += 1;
            format!("{detail}: would ask (not in the task's files, D50)")
        }
        Outcome::Failed(f) => {
            counts.failed += 1;
            format!("FAILED {}", f.code)
        }
        Outcome::Depends(f) => {
            counts.depends += 1;
            format!("unverified {} (depends on a step that did not run)", f.code)
        }
        Outcome::NotRun => {
            counts.not_run += 1;
            let decision = Policy::default().decide(task, &a.action, &plan.source, classifier);
            format!("not run; {}", decided(decision))
        }
        Outcome::NotChecked => {
            counts.not_checked += 1;
            "not checked (its script did not run)".to_owned()
        }
        Outcome::Waits => {
            counts.waits += 1;
            "waits for you".to_owned()
        }
    };
    let line = plan.source.line_col(a.action.span.start).line;
    Some(format!(
        "  L{line:<5} {what:<9} {path:<24} {outcome}\n",
        path = path.unwrap_or_default()
    ))
}

/// What the default policy (no `--auto`) would do with a script or commit.
fn decided(decision: Decision) -> String {
    match decision {
        Decision::Ask(class) => format!("would ask ({class:?})"),
        Decision::TypedYes => "typed yes (Destructive)".to_owned(),
        Decision::Skip(Skip::ExpectedFailure) => "skipped: expected failure".to_owned(),
        other => format!("{other:?}"),
    }
}

fn describe(kind: &ActionKind) -> (&'static str, Option<String>) {
    match kind {
        ActionKind::WriteFile { path, .. } => ("write", Some(path.to_string())),
        ActionKind::ApplyPatch { path, .. } => ("patch", Some(path.to_string())),
        ActionKind::ReplaceExact { path, .. } => ("replace", Some(path.to_string())),
        ActionKind::Delete { path, .. } => ("delete", Some(path.to_string())),
        ActionKind::Generated { path } => ("generated", Some(path.to_string())),
        ActionKind::RunScript(_) => ("script", None),
        ActionKind::Commit(_) => ("commit", None),
        ActionKind::Manual { .. } => ("manual", None),
        ActionKind::Note { .. } => ("note", None),
    }
}

/// A finding as a diagnostic, so it renders like the parser's.
fn diagnostic(f: &Finding) -> Diagnostic {
    Diagnostic {
        severity: match f.severity {
            ExecSeverity::Error => Severity::Error,
            ExecSeverity::Warning => Severity::Warning,
        },
        code: f.code,
        span: f.span,
        message: f.message.clone(),
        related: Vec::new(),
    }
}
```

File `crates/planrun-cli/src/main.rs` (exact diff; save the block as `$env:TEMP\p10-t3-crates-planrun-cli-src-main-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-cli/src/main.rs b/crates/planrun-cli/src/main.rs
index 955b31d..3f4fb5b 100644
--- a/crates/planrun-cli/src/main.rs
+++ b/crates/planrun-cli/src/main.rs
@@ -16,8 +16,11 @@ use std::path::{Path, PathBuf};
 use std::process::ExitCode;
 
 use clap::{Parser, Subcommand};
+use planrun_exec::devready;
 use planrun_exec::discover::{self, Discovery};
+use planrun_exec::policy::DefaultClassifier;
 use planrun_exec::preflight;
+use planrun_exec::shell::SessionConfig;
 use planrun_exec::workspace::Workspace;
 use planrun_parse::{Diagnostics, Parsed, Registry, parse_plan, source};
 
@@ -409,15 +412,28 @@ fn run_dry(path: &Path, format: Option<&str>, out: &mut String) -> u8 {
             return USAGE;
         }
     };
-    let report = Workspace::open(&here, Vec::new()).and_then(|ws| preflight::dry_run(&ws, plan));
-    let report = match report {
+    let ws = match Workspace::open(&here, Vec::new()) {
+        Ok(ws) => ws,
+        Err(e) => {
+            out.push_str(&format!("planrun: {e}\n"));
+            return USAGE;
+        }
+    };
+    let report = match preflight::dry_run(&ws, plan) {
         Ok(report) => report,
         Err(e) => {
             out.push_str(&format!("planrun: {e}\n"));
             return USAGE;
         }
     };
-    dry_run::report(plan, &report, out);
+    let session = SessionConfig {
+        root: ws.root().to_path_buf(),
+        env: Vec::new(),
+        timeout: None,
+        temp: std::env::temp_dir(),
+    };
+    let classifier = DefaultClassifier::new(devready::for_plan(plan, &session));
+    dry_run::report(plan, &report, &classifier, out);
     if report.has_errors() {
         let errors = report.findings().filter(|f| f.is_error()).count();
         out.push_str(&format!(
```

File `crates/planrun-cli/src/run.rs` (exact diff; save the block as `$env:TEMP\p10-t3-crates-planrun-cli-src-run-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-cli/src/run.rs b/crates/planrun-cli/src/run.rs
index 5110820..bb28c40 100644
--- a/crates/planrun-cli/src/run.rs
+++ b/crates/planrun-cli/src/run.rs
@@ -2,10 +2,12 @@
 //! the lock, the journal of this plan, the policy, and the runner with the line prompts.
 
 use std::path::{Path, PathBuf};
+use std::sync::Arc;
 
+use planrun_exec::devready;
 use planrun_exec::journal::{self, End, Journal, Line, Record};
 use planrun_exec::lock::{self, LockError};
-use planrun_exec::policy::{Policy, PolicyClass};
+use planrun_exec::policy::{DevReadyEffects, Policy, PolicyClass};
 use planrun_exec::runner::resume::{Analysis, analyse};
 use planrun_exec::runner::{Finished, RunConfig, Runner};
 use planrun_exec::shell::{SessionConfig, install_interrupt_handler};
@@ -144,6 +146,16 @@ fn session(ctx: &Context) -> SessionConfig {
     }
 }
 
+/// DevReady's classes for `plan` (D100); their source is printed when the plan has a pwsh
+/// script.
+fn devready_for(plan: &Plan, session: &SessionConfig) -> Arc<DevReadyEffects> {
+    let found = devready::for_plan(plan, session);
+    if devready::has_pwsh_script(plan) {
+        println!("planrun: DevReady classes: {}", found.source());
+    }
+    found
+}
+
 fn open_journal(ctx: &Context, out: &mut String) -> Result<Journal, u8> {
     let mut journal = Journal::open(&ctx.journal).map_err(|e| {
         out.push_str(&format!("planrun: {}: {e}\n", ctx.journal.display()));
@@ -235,13 +247,16 @@ pub fn run(plan_file: &Path, plan: &Plan, opts: &Options, out: &mut String) -> u
         Err(code) => return code,
     };
     install_interrupt_handler();
+    let session = session(&ctx);
+    let devready = devready_for(plan, &session);
     let mut ui = LineUi::new(plan, ctx.ws.root().to_path_buf());
     let config = RunConfig {
         plan_path: ctx.plan_path.clone(),
         policy,
         from,
         to,
-        session: session(&ctx),
+        session,
+        devready,
     };
     let result = Runner::new(plan, &ctx.ws, &mut journal, &mut ui, config).run();
     finished(&name, result, out)
@@ -290,13 +305,25 @@ pub fn resume(plan_file: &Path, plan: &Plan, opts: &Options, out: &mut String) -
         Err(code) => return code,
     };
     install_interrupt_handler();
+    let session = session(&ctx);
+    let devready = devready_for(plan, &session);
+    if let Some(recorded) = &analysis.run.devready
+        && recorded != devready.source()
+        && devready::has_pwsh_script(plan)
+    {
+        println!(
+            "planrun: DevReady classes changed since the run started: {recorded} → {}",
+            devready.source()
+        );
+    }
     let mut ui = LineUi::new(plan, ctx.ws.root().to_path_buf());
     let config = RunConfig {
         plan_path: ctx.plan_path.clone(),
         policy,
         from,
         to,
-        session: session(&ctx),
+        session,
+        devready,
     };
     let result = Runner::new(plan, &ctx.ws, &mut journal, &mut ui, config).resume(&analysis);
     finished(&name, result, out)
```

File `crates/planrun-cli/tests/dry_run.rs` (full contents):

````rust
//! `planrun run --dry-run` on a temporary copy of the greeter fixture, and the roadmap's P3
//! acceptance cases on parsed plans: the dry run of `assay-style.md` passes and writes nothing;
//! a changed `src/lib.rs` fails preflight with the blob mismatch; a Create onto an existing file
//! fails before anything is written. The CLI has only `--dry-run` in P3, so the last two call
//! planrun-exec's preflight and prepare directly.

#[path = "../../../tests/support/fixture.rs"]
mod fixture;

use std::path::Path;
use std::process::Command;

use fixture::Fixture;
use planrun_exec::HandlerSet;
use planrun_exec::handler::file_path;
use planrun_exec::preflight::{Outcome, dry_run, preflight};
use planrun_exec::transaction::prepare;
use planrun_exec::workspace::Workspace;
use planrun_model::{Action, Plan};
use planrun_parse::{Registry, parse_plan};

const PLAN: &str = "assay-style.md";

fn plan_text() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/corpus/synthetic")
        .join(PLAN);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn parse(name: &str, text: &str, format: Option<&str>) -> Plan {
    let registry = Registry::with_builtins().unwrap_or_else(|e| panic!("{e}"));
    parse_plan(&registry, name, text.as_bytes(), format)
        .unwrap_or_else(|d| panic!("{:?}", d.error_codes()))
        .plan
}

fn open(f: &Fixture) -> Workspace {
    Workspace::open(f.path(), f.env()).unwrap_or_else(|e| panic!("{e}"))
}

/// Runs `planrun run --dry-run` in the copy on a copy of the plan next to it (outside the
/// repository), so the plan's name in the output is the same on every machine.
fn planrun_dry_run(f: &Fixture) -> (i32, String) {
    let plan = f.outside().join(PLAN);
    std::fs::write(&plan, plan_text()).unwrap_or_else(|e| panic!("{e}"));
    let output = Command::new(env!("CARGO_BIN_EXE_planrun"))
        .args(["run", "--dry-run", "../outside/assay-style.md"])
        .current_dir(f.path())
        .envs(f.env())
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    let effects = fixture::devready_effects().display().to_string();
    let text = text.replace(&effects, "<devready-effects.json>");
    (output.status.code().unwrap_or(-1), text)
}

#[test]
fn the_dry_run_of_the_assay_plan_passes() {
    let f = Fixture::greeter(false);
    let (code, out) = planrun_dry_run(&f);
    assert_eq!(code, 0, "{out}");
    insta::assert_snapshot!("dry_run_assay_style", out);
}

#[test]
fn the_dry_run_writes_nothing_with_autocrlf() {
    let f = Fixture::greeter(true);
    f.outside();
    let before = f.snapshot();
    let (code, out) = planrun_dry_run(&f);
    assert_eq!(code, 0, "{out}");
    let after = f.snapshot();
    let changed: Vec<&String> = before
        .keys()
        .chain(after.keys())
        .filter(|k| before.get(*k) != after.get(*k))
        .collect();
    assert!(changed.is_empty(), "the dry run changed {changed:?}");
}

#[test]
fn a_dry_run_that_fails_renders_the_finding_and_exits_1() {
    let f = Fixture::greeter(false);
    f.write("src/greet.rs", b"//! already here\n");
    f.git(&["add", "src/greet.rs"]);
    f.git(&["commit", "-q", "-m", "greet exists"]);
    let (code, out) = planrun_dry_run(&f);
    assert_eq!(code, 1, "{out}");
    insta::assert_snapshot!("dry_run_create_exists", out);
}

#[test]
fn a_changed_lib_rs_fails_preflight_with_the_blob_mismatch() {
    let f = Fixture::greeter(false);
    f.write("src/lib.rs", b"//! changed\n");
    f.git(&["commit", "-q", "-am", "changed"]);
    let plan = parse(PLAN, &plan_text(), None);
    let found = preflight(&open(&f), &plan, &plan.tasks[0]).unwrap_or_else(|e| panic!("{e}"));
    let codes: Vec<_> = found.iter().map(|f| f.code).collect();
    assert_eq!(codes, ["blob-mismatch"]);
}

#[test]
fn a_create_onto_an_existing_file_fails_before_anything_is_written() {
    let f = Fixture::greeter(false);
    f.write("src/greet.rs", b"//! already here\n");
    let before = f.snapshot();
    let plan = parse(PLAN, &plan_text(), None);
    let step: Vec<&Action> = plan.tasks[0]
        .steps
        .iter()
        .map(|s| {
            s.actions
                .iter()
                .filter(|a| file_path(&a.kind).is_some())
                .collect::<Vec<_>>()
        })
        .find(|actions| !actions.is_empty())
        .unwrap_or_default();
    assert_eq!(
        step.len(),
        2,
        "step 1 writes src/greet.rs and patches src/lib.rs"
    );
    let ws = open(&f);
    let err = prepare(&ws, &plan.source, &HandlerSet::files(), &step).err();
    assert_eq!(err.map(|f| f.code), Some("create-exists"));
    assert_eq!(f.snapshot(), before, "the tree or .git changed");
}

const DEVREADY: &str = "### Task 1: tools

**Files:** modify `tools/a.ps1` and `b.ps1`

**1a.** `b.ps1` (replaces the whole file):

```powershell
'b'
```
";

#[test]
fn an_overwrite_of_a_bare_entry_is_ambiguous_in_the_devready_format() {
    let f = Fixture::greeter(false);
    f.write("b.ps1", b"'old'\n");
    f.git(&["add", "b.ps1"]);
    f.git(&["commit", "-q", "-m", "a root b.ps1"]);
    let plan = parse("devready.md", DEVREADY, Some("devready"));
    let report = dry_run(&open(&f), &plan).unwrap_or_else(|e| panic!("{e}"));
    let outcomes: Vec<_> = report.tasks[0]
        .actions
        .iter()
        .filter_map(|a| match &a.outcome {
            Outcome::Failed(f) => Some(f.code),
            Outcome::Shown => None,
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(outcomes, ["path-ambiguous"]);
}

#[test]
fn a_real_run_without_a_terminal_stops_at_its_first_question() {
    let f = Fixture::greeter(false);
    let plan = f.outside().join(PLAN);
    std::fs::write(&plan, plan_text()).unwrap_or_else(|e| panic!("{e}"));
    let output = Command::new(env!("CARGO_BIN_EXE_planrun"))
        .args(["run", "../outside/assay-style.md"])
        .current_dir(f.path())
        .envs(f.env())
        .env("CARGO_TARGET_DIR", f.outside().join("target"))
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    let text = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{text}");
    assert!(text.contains("stdin"), "{text}");
    let journal = f.path().join(".git/planrun/assay-style.jsonl");
    let journal = std::fs::read_to_string(&journal).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        journal
            .lines()
            .last()
            .is_some_and(|l| l.contains("\"run-end\"")),
        "{journal}"
    );
    let missing = Command::new(env!("CARGO_BIN_EXE_planrun"))
        .args(["run", "../outside/none.md"])
        .current_dir(f.path())
        .envs(f.env())
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(missing.status.code(), Some(2));
}

/// The run names its DevReady classes and journals them (D100); a resume with other classes
/// says so.
#[test]
fn a_resume_says_when_the_devready_classes_changed() {
    let f = Fixture::greeter(false);
    let plan = f.outside().join(PLAN);
    std::fs::write(&plan, plan_text()).unwrap_or_else(|e| panic!("{e}"));
    let planrun = |verb: &str, effects: &std::path::Path| {
        let output = Command::new(env!("CARGO_BIN_EXE_planrun"))
            .args([verb, "../outside/assay-style.md"])
            .current_dir(f.path())
            .envs(f.env())
            .env("PLANRUN_DEVREADY_EFFECTS", effects)
            .env("CARGO_TARGET_DIR", f.outside().join("target"))
            .output()
            .unwrap_or_else(|e| panic!("{e}"));
        String::from_utf8_lossy(&output.stdout).into_owned()
    };
    let first = fixture::devready_effects();
    let out = planrun("run", &first);
    let line = format!(
        "planrun: DevReady classes: 0.0.0-fixture from {}\n",
        first.display()
    );
    assert!(out.contains(&line), "{out}");
    let journal = f.path().join(".git/planrun/assay-style.jsonl");
    let journal = std::fs::read_to_string(&journal).unwrap_or_else(|e| panic!("{e}"));
    let run = journal.lines().next().unwrap_or_default();
    assert!(
        run.contains("\"devready\":{\"found\":{\"version\":\"0.0.0-fixture\""),
        "{run}"
    );
    let text = std::fs::read_to_string(&first).unwrap_or_else(|e| panic!("{e}"));
    let second = f.outside().join("other-effects.json");
    let other = text.replace("0.0.0-fixture", "0.0.1-other");
    std::fs::write(&second, other).unwrap_or_else(|e| panic!("{e}"));
    let out = planrun("resume", &second);
    let changed = format!(
        "planrun: DevReady classes changed since the run started: 0.0.0-fixture from {} → \
         0.0.1-other from {}\n",
        first.display(),
        second.display()
    );
    assert!(out.contains(&changed), "{out}");
}
````

File `crates/planrun-cli/tests/snapshots/dry_run__dry_run_assay_style.snap` (full contents):

```text
---
source: crates/planrun-cli/tests/dry_run.rs
expression: out
---
dry run of ../outside/assay-style.md (assay, 2 tasks): nothing is written, no script runs
after the first script, commit or Manual step, each result assumes it changed no files
DevReady classes: 0.0.0-fixture from <devready-effects.json>

P1-T1  the greet module
  L35    write     src/greet.rs             create: ok
  L54    patch     src/lib.rs               aa80cf1 → 97bd92a: ok
  L83    script                             not run; would ask (Build)
  L95    script                             not run; would ask (Build)
  L110   commit                             not run; would ask (Modify)

P1-T2  re-export greeting, remove the legacy module
  L130   generated docs/modules.txt         not checked (its script did not run)
  L134   patch     src/lib.rs               97bd92a → 6b269fc: ok
  L159   delete    src/old.rs               delete: ok
  L161   generated docs/modules.txt         not checked (its script did not run)
  L167   script                             not run; would ask (Modify)
  L181   script                             not run; would ask (Build)
  L196   commit                             not run; would ask (Modify)

summary: 4 ok, 0 would ask, 0 failed, 0 depend on a step that did not run; 6 scripts and commits not run, 2 generated files not checked, 0 manual
planrun: ../outside/assay-style.md: dry run ok
```

File `crates/planrun-cli/tests/snapshots/dry_run__dry_run_create_exists.snap` (full contents):

```text
---
source: crates/planrun-cli/tests/dry_run.rs
expression: out
---
dry run of ../outside/assay-style.md (assay, 2 tasks): nothing is written, no script runs
after the first script, commit or Manual step, each result assumes it changed no files
DevReady classes: 0.0.0-fixture from <devready-effects.json>

P1-T1  the greet module
  the task's files: 1 error(s), 0 warning(s)
  L35    write     src/greet.rs             FAILED create-exists
  L54    patch     src/lib.rs               aa80cf1 → 97bd92a: ok
  L83    script                             not run; would ask (Build)
  L95    script                             not run; would ask (Build)
  L110   commit                             not run; would ask (Modify)

P1-T2  re-export greeting, remove the legacy module
  L130   generated docs/modules.txt         not checked (its script did not run)
  L134   patch     src/lib.rs               97bd92a → 6b269fc: ok
  L159   delete    src/old.rs               delete: ok
  L161   generated docs/modules.txt         not checked (its script did not run)
  L167   script                             not run; would ask (Modify)
  L181   script                             not run; would ask (Build)
  L196   commit                             not run; would ask (Modify)

summary: 3 ok, 0 would ask, 1 failed, 0 depend on a step that did not run; 6 scripts and commits not run, 2 generated files not checked, 0 manual

error[create-exists]: `src/greet.rs` already exists; the task's files say it is created
  --> ../outside/assay-style.md:30:1
   |
30 | - Create `src/greet.rs`
   | ^^^^^^^^^^^^^^^^^^^^^^^

error[create-exists]: `src/greet.rs` already exists; the plan creates it
  --> ../outside/assay-style.md:35:1
   |
35 | / File `src/greet.rs` (full contents):
36 | |
37 | | ```rust
38 | | //! Greetings (P1-T1).
...  |
52 | | ```
   | |___^

planrun: ../outside/assay-style.md: the dry run found 2 error(s)
```

File `crates/planrun-exec/src/devready.rs` (full contents):

```rust
//! Where DevReady's effects file is (decision D100): the `devready-effects.json` of the DevReady
//! module the plan's pwsh calls load, found once per process.
//!
//! `PLANRUN_DEVREADY_EFFECTS` pins it (empty: none; a path: that file). Otherwise one block in
//! a pwsh session asks `Get-Module -ListAvailable DevReady | Select-Object -First 1`: pwsh
//! resolves a module name by the first `PSModulePath` folder that holds it, so that is the module
//! autoload and `Import-Module DevReady` load. Every failure is a [`DevReadyEffects::missing`]
//! that says why, so every DevReady call is then Destructive.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use planrun_model::{ActionKind, Plan, Shell};

use crate::ShellSession;
use crate::policy::DevReadyEffects;
use crate::shell::{RunStatus, Session, SessionConfig, ShellError, Stream};

/// The variable that pins the file: empty for none, else its path.
pub const VAR: &str = "PLANRUN_DEVREADY_EFFECTS";

/// How long the probe may take, the session's start included.
pub const PROBE_TIMEOUT: Duration = Duration::from_secs(10);

/// The file's name in the module folder.
pub const FILE: &str = "devready-effects.json";

/// The probe's block: the module folder of the DevReady module pwsh would load, or nothing.
pub const PROBE: &str = "$m = Get-Module -ListAvailable DevReady | Select-Object -First 1\n\
                         if ($m) { $m.ModuleBase }";

/// What the probe found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Probed {
    /// The module folder.
    Base(PathBuf),
    /// pwsh lists no DevReady module.
    NotInstalled,
    /// pwsh is not available.
    NoPwsh,
    /// The probe ran past [`PROBE_TIMEOUT`].
    TimedOut,
    /// Anything else: the session did not start, the block failed.
    Failed(String),
}

impl Probed {
    /// The probe's stdout lines: the first non-empty one is the module folder.
    pub fn from_output<'a>(lines: impl IntoIterator<Item = &'a str>) -> Probed {
        lines
            .into_iter()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .map_or(Probed::NotInstalled, |l| Probed::Base(PathBuf::from(l)))
    }
}

/// Whether `plan` has a pwsh script or commit: only then are DevReady's classes looked up and
/// shown.
pub fn has_pwsh_script(plan: &Plan) -> bool {
    plan.tasks
        .iter()
        .flat_map(|t| &t.steps)
        .flat_map(|s| &s.actions)
        .any(|a| match &a.kind {
            ActionKind::RunScript(s) | ActionKind::Commit(s) => s.shell == Shell::Pwsh,
            _ => false,
        })
}

/// The DevReady classes `plan` needs: [`installed`] when it has a pwsh script, else none (no
/// probe).
pub fn for_plan(plan: &Plan, config: &SessionConfig) -> Arc<DevReadyEffects> {
    if !has_pwsh_script(plan) {
        return Arc::new(DevReadyEffects::missing("no pwsh scripts"));
    }
    installed(config)
}

/// The DevReady classes for sessions like `config`'s, looked up on the first call of the process
/// and kept (as `shell::locate` keeps its answer, D99).
pub fn installed(config: &SessionConfig) -> Arc<DevReadyEffects> {
    static FOUND: OnceLock<Arc<DevReadyEffects>> = OnceLock::new();
    FOUND
        .get_or_init(|| {
            let var = pinned(config);
            Arc::new(locate_from(
                var,
                || probe(config),
                |p| std::fs::read_to_string(p),
            ))
        })
        .clone()
}

/// `PLANRUN_DEVREADY_EFFECTS` from the sessions' extra environment, else from planrun's own.
fn pinned(config: &SessionConfig) -> Option<OsString> {
    config
        .env
        .iter()
        .rev()
        .find(|(k, _)| k == VAR)
        .map(|(_, v)| v.clone())
        .or_else(|| std::env::var_os(VAR))
}

/// The lookup, with the variable's value, the probe and the file read given.
pub fn locate_from(
    var: Option<OsString>,
    probe: impl FnOnce() -> Probed,
    read: impl Fn(&Path) -> io::Result<String>,
) -> DevReadyEffects {
    if let Some(value) = var {
        if value.is_empty() {
            return DevReadyEffects::missing(format!("disabled by {VAR}"));
        }
        return load(Path::new(&value), &read);
    }
    let base = match probe() {
        Probed::Base(base) => base,
        Probed::NotInstalled => return DevReadyEffects::missing("DevReady not installed"),
        Probed::NoPwsh => return DevReadyEffects::missing("no pwsh"),
        Probed::TimedOut => return DevReadyEffects::missing("probe timed out"),
        Probed::Failed(why) => return DevReadyEffects::missing(format!("probe failed: {why}")),
    };
    let path = base.join(FILE);
    match read(&path) {
        Ok(text) => parse(&text, &path),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            DevReadyEffects::missing(format!("DevReady at {} has no {FILE}", base.display()))
        }
        Err(e) => DevReadyEffects::missing(format!("{}: {e}", path.display())),
    }
}

fn load(path: &Path, read: &impl Fn(&Path) -> io::Result<String>) -> DevReadyEffects {
    match read(path) {
        Ok(text) => parse(&text, path),
        Err(e) => DevReadyEffects::missing(format!("{}: {e}", path.display())),
    }
}

fn parse(text: &str, path: &Path) -> DevReadyEffects {
    DevReadyEffects::parse(text, path).unwrap_or_else(|e| {
        DevReadyEffects::missing(format!("invalid file {}: {e}", path.display()))
    })
}

/// Runs the probe in a pwsh session like `config`'s, with [`PROBE_TIMEOUT`].
pub fn probe(config: &SessionConfig) -> Probed {
    let config = SessionConfig {
        timeout: Some(PROBE_TIMEOUT),
        ..config.clone()
    };
    let mut session = match Session::start(Shell::Pwsh, &config) {
        Ok(session) => session,
        Err(e) => return not_started(e),
    };
    let run = match session.run(PROBE, &mut |_| {}) {
        Ok(run) => run,
        Err(e) => return Probed::Failed(e.to_string()),
    };
    match run.status {
        RunStatus::Exited(0) => {}
        RunStatus::TimedOut => return Probed::TimedOut,
        status => return Probed::Failed(format!("{status:?}")),
    }
    let stdout = run
        .lines
        .iter()
        .filter(|l| l.stream == Stream::Stdout)
        .map(|l| l.text.as_str());
    Probed::from_output(stdout)
}

/// What a session that did not start means for the probe. The timeout covers the prologue too,
/// so a slow start is `Start` with the status `TimedOut`.
fn not_started(e: ShellError) -> Probed {
    match e {
        ShellError::Unavailable { .. } => Probed::NoPwsh,
        ShellError::Start {
            status: RunStatus::TimedOut,
            ..
        } => Probed::TimedOut,
        e => Probed::Failed(e.to_string()),
    }
}

#[cfg(test)]
#[path = "devready_tests.rs"]
mod tests;
```

File `crates/planrun-exec/src/journal.rs` (exact diff; save the block as `$env:TEMP\p10-t3-crates-planrun-exec-src-journal-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-exec/src/journal.rs b/crates/planrun-exec/src/journal.rs
index ccd9b54..5a52f5e 100644
--- a/crates/planrun-exec/src/journal.rs
+++ b/crates/planrun-exec/src/journal.rs
@@ -20,6 +20,7 @@ use serde::{Deserialize, Serialize};
 
 use crate::git::BlobId;
 pub use crate::git::Head;
+use crate::policy::EffectsSource;
 use crate::transaction::{PreparedStep, StepRecord, WriteAhead};
 
 /// The schema version every line carries.
@@ -111,6 +112,10 @@ pub enum Record {
         resume: bool,
         /// planrun's version.
         planrun: String,
+        /// Where the DevReady classes came from (D100); absent when the plan has no pwsh
+        /// script, and in journals written before P10.
+        #[serde(default, skip_serializing_if = "Option::is_none")]
+        devready: Option<EffectsSource>,
     },
     /// A task starts.
     TaskStart {
```

File `crates/planrun-exec/src/journal_tests.rs` (full contents):

```rust
//! The journal's writer and reader (D76): one line per record, a torn tail dropped and cut off
//! before the next append, a bad line in the middle an error.

use super::*;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "planrun-journal-{}-{name}-{}",
        std::process::id(),
        now_ms()
    ));
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    dir
}

fn head() -> Head {
    Head {
        commit: Some("0123456789abcdef0123456789abcdef01234567".to_owned()),
        reference: Some("refs/heads/main".to_owned()),
    }
}

fn task_start(task: &str) -> Record {
    Record::TaskStart {
        task: task.to_owned(),
        head: head(),
    }
}

fn records(path: &Path) -> Vec<Record> {
    read(path)
        .unwrap_or_else(|e| panic!("{e}"))
        .into_iter()
        .map(|l| l.record)
        .collect()
}

#[test]
fn records_round_trip_one_per_line_with_the_schema_version() {
    let dir = temp_dir("round");
    let path = path_for(&dir, "plan");
    let mut j = Journal::open(&path).unwrap_or_else(|e| panic!("{e}"));
    let at = At {
        task: "P1-T1".to_owned(),
        step: 0,
        action: 1,
    };
    let all = [
        task_start("P1-T1"),
        Record::ActionStart {
            at: at.clone(),
            kind: "commit".to_owned(),
            decision: "Auto".to_owned(),
            head: head(),
            expect: vec![PathBlob {
                path: RepoPath::new("src/a.rs").unwrap_or_else(|e| panic!("{e}")),
                blob: None,
            }],
        },
        Record::RunEnd {
            end: End::Stopped,
            reason: Some("quit".to_owned()),
        },
    ];
    for r in all.clone() {
        j.append(r).unwrap_or_else(|e| panic!("{e}"));
    }
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(text.lines().count(), 3);
    assert!(text.lines().all(|l| l.starts_with("{\"v\":1,")), "{text}");
    assert!(text.contains("\"t\":\"action-start\""), "{text}");
    assert_eq!(records(&path), all);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_torn_last_line_is_dropped_and_cut_before_the_next_append() {
    let dir = temp_dir("torn");
    let path = path_for(&dir, "plan");
    let mut j = Journal::open(&path).unwrap_or_else(|e| panic!("{e}"));
    j.append(task_start("P1-T1"))
        .unwrap_or_else(|e| panic!("{e}"));
    drop(j);
    let whole = serde_json::to_string(&Line {
        v: SCHEMA,
        ms: 1,
        record: task_start("P1-T2"),
    })
    .unwrap_or_else(|e| panic!("{e}"));
    let mut file = OpenOptions::new()
        .append(true)
        .open(&path)
        .unwrap_or_else(|e| panic!("{e}"));
    file.write_all(whole.as_bytes())
        .unwrap_or_else(|e| panic!("{e}"));
    drop(file);
    assert_eq!(
        records(&path),
        [task_start("P1-T1")],
        "a parseable tail without \\n"
    );
    let mut j = Journal::open(&path).unwrap_or_else(|e| panic!("{e}"));
    j.append(task_start("P1-T3"))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(records(&path), [task_start("P1-T1"), task_start("P1-T3")]);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_bad_line_in_the_middle_is_an_error_and_a_missing_file_is_empty() {
    let dir = temp_dir("bad");
    let path = path_for(&dir, "plan");
    assert!(read(&path).unwrap_or_else(|e| panic!("{e}")).is_empty());
    let mut j = Journal::open(&path).unwrap_or_else(|e| panic!("{e}"));
    j.append(task_start("P1-T1"))
        .unwrap_or_else(|e| panic!("{e}"));
    drop(j);
    let mut text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{e}"));
    text.push_str("{\"v\":1,\"ms\":1,\"t\":\"no-such\"}\n");
    text.push_str(&fs::read_to_string(&path).unwrap_or_else(|e| panic!("{e}")));
    fs::write(&path, &text).unwrap_or_else(|e| panic!("{e}"));
    match read(&path) {
        Err(JournalError::Corrupt { line: 2, .. }) => {}
        other => panic!("{other:?}"),
    }
    fs::write(&path, text.replace("\"v\":1", "\"v\":9")).unwrap_or_else(|e| panic!("{e}"));
    assert!(matches!(
        read(&path),
        Err(JournalError::Corrupt { line: 1, .. })
    ));
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn the_observer_sees_appends_and_writes() {
    let dir = temp_dir("observer");
    let mut j = Journal::open(&path_for(&dir, "plan")).unwrap_or_else(|e| panic!("{e}"));
    let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let log = seen.clone();
    j.observe(Box::new(move |seam| {
        log.borrow_mut().push(match seam {
            Seam::Appended(r) => format!("{r:?}")
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_owned(),
            Seam::Wrote(n) => format!("wrote {n}"),
        });
    }));
    j.append(task_start("P1-T1"))
        .unwrap_or_else(|e| panic!("{e}"));
    let at = At {
        task: "P1-T1".to_owned(),
        step: 0,
        action: 0,
    };
    j.ahead(&at).after_write(2);
    assert_eq!(*seen.borrow(), ["TaskStart", "wrote 2"]);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn every_observer_sees_every_seam_in_the_order_they_were_added() {
    let dir = temp_dir("observers");
    let mut j = Journal::open(&path_for(&dir, "plan")).unwrap_or_else(|e| panic!("{e}"));
    let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    for name in ["first", "second"] {
        let log = seen.clone();
        j.observe(Box::new(move |seam| {
            let what = match seam {
                Seam::Appended(_) => "appended".to_owned(),
                Seam::Wrote(n) => format!("wrote {n}"),
            };
            log.borrow_mut().push(format!("{name}: {what}"));
        }));
    }
    j.append(task_start("P1-T1"))
        .unwrap_or_else(|e| panic!("{e}"));
    let at = At {
        task: "P1-T1".to_owned(),
        step: 0,
        action: 0,
    };
    j.ahead(&at).after_write(1);
    assert_eq!(
        *seen.borrow(),
        [
            "first: appended",
            "second: appended",
            "first: wrote 1",
            "second: wrote 1"
        ]
    );
    let _ = fs::remove_dir_all(dir);
}

fn run_record(devready: Option<EffectsSource>) -> Record {
    Record::Run {
        plan: "p.md".to_owned(),
        fingerprint: "f".to_owned(),
        format: "assay".to_owned(),
        root: "/r".to_owned(),
        head: head(),
        auto: Vec::new(),
        run_expected_failures: false,
        from: None,
        to: None,
        resume: false,
        planrun: "0.0.0".to_owned(),
        devready,
    }
}

/// D100: the run record's DevReady source is optional, so journals written before P10 read.
#[test]
fn the_run_records_devready_source_is_optional() {
    let without = serde_json::to_string(&run_record(None)).unwrap_or_else(|e| panic!("{e}"));
    assert!(!without.contains("devready"), "{without}");
    let back: Record = serde_json::from_str(&without).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(back, run_record(None));
    let found = EffectsSource::Found {
        version: "1.20.1".to_owned(),
        path: "C:/m/devready-effects.json".to_owned(),
    };
    let with =
        serde_json::to_string(&run_record(Some(found.clone()))).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        with.contains(
            r#""devready":{"found":{"version":"1.20.1","path":"C:/m/devready-effects.json"}}"#
        ),
        "{with}"
    );
    let back: Record = serde_json::from_str(&with).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(back, run_record(Some(found)));
}
```

File `crates/planrun-exec/src/runner/mod.rs` (exact diff; save the block as `$env:TEMP\p10-t3-crates-planrun-exec-src-runner-mod-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-exec/src/runner/mod.rs b/crates/planrun-exec/src/runner/mod.rs
index e8e8c8c..a936a9c 100644
--- a/crates/planrun-exec/src/runner/mod.rs
+++ b/crates/planrun-exec/src/runner/mod.rs
@@ -16,13 +16,15 @@ mod task;
 
 use std::io;
 use std::path::PathBuf;
+use std::sync::Arc;
 
 use planrun_model::{Action, ActionKind, Plan, Task};
 
+use crate::devready::has_pwsh_script;
 use crate::git::{GitError, Head};
 use crate::handler::{HandlerSet, file_path};
 use crate::journal::{At, End, Journal, Record};
-use crate::policy::{DefaultClassifier, Policy, PolicyClass};
+use crate::policy::{DefaultClassifier, DevReadyEffects, Policy, PolicyClass};
 use crate::shell::{SessionConfig, ShellError};
 use crate::ui::{Choice, Position, Question, QuestionKind, Reply, Ui};
 use crate::workspace::{Workspace, WorkspaceError};
@@ -42,6 +44,8 @@ pub struct RunConfig {
     pub to: Option<usize>,
     /// How sessions start (root, environment, timeout, temp directory).
     pub session: SessionConfig,
+    /// DevReady's classes (D100), from [`crate::devready::for_plan`].
+    pub devready: Arc<DevReadyEffects>,
 }
 
 /// How a run ended.
@@ -107,13 +111,14 @@ impl<'r> Runner<'r> {
         config: RunConfig,
     ) -> Runner<'r> {
         let sessions = Sessions::new(config.session.clone());
+        let devready = config.devready.clone();
         Runner {
             plan,
             ws,
             journal,
             ui,
             config,
-            classifier: DefaultClassifier::default(),
+            classifier: DefaultClassifier::new(devready),
             handlers: HandlerSet::files(),
             sessions,
             notice: None,
@@ -175,6 +180,7 @@ impl<'r> Runner<'r> {
                 .map(|i| self.plan.tasks[i].id.raw.to_string()),
             resume,
             planrun: env!("CARGO_PKG_VERSION").to_owned(),
+            devready: has_pwsh_script(self.plan).then(|| self.config.devready.source().clone()),
         };
         self.append(record)
     }
```

File `crates/planrun-exec/src/runner/preview.rs` (full contents):

```rust
//! The resume preview (decisions D77, D85): what [`Runner::resume`](super::Runner::resume)
//! will find, read without the run lock and without writing anything, for a UI to show before
//! the user resumes. It decides nothing: resume takes the lock, checks everything again against
//! the disk as it is then, and asks its own questions. Where resume judges, the preview calls
//! the same function: [`head_verdict`], `again`, `resumed_for` and
//! [`preflight_resumed`](crate::preflight::preflight_resumed).

use planrun_model::{ActionKind, Plan, RepoPath};

use super::resume::{Again, Analysis, HeadVerdict, Past, again, head_verdict, resumed_for};
use crate::DoneState;
use crate::done::{StepOnDisk, restorable, step_state, temps};
use crate::git::Head;
use crate::journal::{self, At};
use crate::lock;
use crate::policy::DefaultClassifier;
use crate::preflight::preflight_resumed;
use crate::workspace::{Workspace, WorkspaceError};

/// What resume would find now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preview {
    /// A run holds the repository's lock now (D90): resume would be refused.
    pub live: bool,
    /// The plan's fingerprint is not the journal's: resume would stop.
    pub plan_changed: bool,
    /// `.git/index.lock` exists: resume would stop.
    pub index_lock: bool,
    /// HEAD now.
    pub now: Head,
    /// What resume makes of it (D77).
    pub head: HeadVerdict,
    /// The interrupted task's prepared steps, in the journal's order, as they are on disk.
    pub steps: Vec<StepPreview>,
    /// The scripts and commits that will ask "run again or keep" (D77).
    pub again: Vec<AgainPreview>,
    /// The paths resume will ask about as `resume-dirt` (D77). An Unknown step counts as done
    /// here: its paths are never asked about, since `[r]` puts them back and `[a]` verifies
    /// them.
    pub resume_dirt: Vec<RepoPath>,
}

/// One prepared step as it is now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepPreview {
    /// Where.
    pub at: At,
    /// Each path, and what that makes the step: Done is not written again, NotDone is, and
    /// Unknown is asked about.
    pub disk: StepOnDisk,
    /// For an Unknown step, whether `[r]` could restore it (D57); false otherwise.
    pub restorable: bool,
    /// The writer's temp files of the step that exist; resume removes them.
    pub temps: Vec<String>,
}

/// A script or commit that will ask "run again or keep".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgainPreview {
    /// Where.
    pub at: At,
    /// It was running when planrun was interrupted, not ended.
    pub running: bool,
}

/// Reads what resuming `analysis` on `plan` in `ws` would find, classifying scripts as the
/// resume will (`classifier`): git and the disk are read, nothing is written, and no lock is
/// taken.
pub fn preview(
    ws: &Workspace,
    plan: &Plan,
    analysis: &Analysis,
    classifier: &DefaultClassifier,
) -> Result<Preview, WorkspaceError> {
    let git = ws.git();
    let git_dir = git.git_dir()?;
    let now = git.head()?;
    let head = head_verdict(ws, analysis, &now)?;
    let mut steps = Vec::new();
    for prepared in &analysis.prepared {
        let disk = step_state(ws, &prepared.step)?;
        let restorable = disk.state == DoneState::Unknown && restorable(ws, &prepared.step)?;
        steps.push(StepPreview {
            at: prepared.at.clone(),
            disk,
            restorable,
            temps: temps(ws, &prepared.step),
        });
    }
    let task = analysis
        .interrupted
        .as_deref()
        .and_then(|id| plan.tasks.iter().find(|t| &*t.id.raw == id));
    let mut again_list = Vec::new();
    let mut resume_dirt = Vec::new();
    if let Some(task) = task {
        again_list = asks_again(plan, task, analysis, &head, classifier);
        let done: Vec<bool> = steps
            .iter()
            .map(|s| s.disk.state != DoneState::NotDone)
            .collect();
        let resumed = resumed_for(task, &analysis.prepared, &done);
        resume_dirt = preflight_resumed(ws, plan, task, &resumed)?
            .into_iter()
            .filter(|f| f.code == "resume-dirt")
            .filter_map(|f| f.path)
            .collect();
    }
    let lock_dir = journal::dir(&git_dir);
    let live = lock::live(&lock_dir).map_err(|source| WorkspaceError::Io {
        path: lock_dir.join("lock.live").display().to_string(),
        source,
    })?;
    Ok(Preview {
        live,
        plan_changed: analysis.run.fingerprint != *plan.source.fingerprint,
        index_lock: git_dir.join("index.lock").exists(),
        now,
        head,
        steps,
        again: again_list,
        resume_dirt,
    })
}

/// The scripts and commits of the interrupted task that will ask "run again or keep". An action
/// that was running is left to the HEAD verdict when HEAD moved while it ran, and so is a
/// Commit that was running (resume runs it again or finds it made).
fn asks_again(
    plan: &Plan,
    task: &planrun_model::Task,
    analysis: &Analysis,
    head: &HeadVerdict,
    classifier: &DefaultClassifier,
) -> Vec<AgainPreview> {
    let mut found = Vec::new();
    for (at, past) in &analysis.past {
        let Some(action) = task
            .steps
            .get(at.step)
            .and_then(|s| s.actions.get(at.action))
        else {
            continue;
        };
        let (script, commit) = match &action.kind {
            ActionKind::RunScript(s) => (s, false),
            ActionKind::Commit(s) => (s, true),
            _ => continue,
        };
        let moved_it = matches!(head, HeadVerdict::MovedByRunning { at: a, .. } if a == at);
        if matches!(past, Past::Running { .. }) && (commit || moved_it) {
            continue;
        }
        let body = plan.source.resolve(&script.body);
        let class = classifier.explain(script.shell, body).class;
        if let Again::Asks { running } = again(past, commit, class) {
            found.push(AgainPreview {
                at: at.clone(),
                running,
            });
        }
    }
    found
}
```

File `crates/planrun-exec/src/runner/resume.rs` (exact diff; save the block as `$env:TEMP\p10-t3-crates-planrun-exec-src-runner-resume-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-exec/src/runner/resume.rs b/crates/planrun-exec/src/runner/resume.rs
index 393af50..972fd7e 100644
--- a/crates/planrun-exec/src/runner/resume.rs
+++ b/crates/planrun-exec/src/runner/resume.rs
@@ -22,7 +22,7 @@ use crate::DoneState;
 use crate::done::{Seen, remove_temps, restorable, restore_step, step_state};
 use crate::git::{GitError, Head};
 use crate::journal::{At, End, Line, Outcome, PathBlob, Record};
-use crate::policy::PolicyClass;
+use crate::policy::{EffectsSource, PolicyClass};
 use crate::preflight::Resumed;
 use crate::transaction::StepRecord;
 use crate::ui::{Choice, Question, QuestionKind, YES_OR_QUIT};
@@ -43,6 +43,8 @@ pub struct RunInfo {
     pub from: Option<String>,
     /// `--to`.
     pub to: Option<String>,
+    /// Where the DevReady classes came from, when the run recorded it (D100).
+    pub devready: Option<EffectsSource>,
 }
 
 /// What became of an action, as journaled.
@@ -248,6 +250,7 @@ pub fn analyse(lines: &[Line]) -> Option<Analysis> {
             from,
             to,
             resume,
+            devready,
             ..
         } = record
             && !resume
@@ -260,6 +263,7 @@ pub fn analyse(lines: &[Line]) -> Option<Analysis> {
                     run_expected_failures: *run_expected_failures,
                     from: from.clone(),
                     to: to.clone(),
+                    devready: devready.clone(),
                 },
                 done: Vec::new(),
                 interrupted: None,
```

File `crates/planrun-exec/tests/resume.rs` (exact diff; save the block as `$env:TEMP\p10-t3-crates-planrun-exec-tests-resume-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-exec/tests/resume.rs b/crates/planrun-exec/tests/resume.rs
index ca5f8c4..ad1e895 100644
--- a/crates/planrun-exec/tests/resume.rs
+++ b/crates/planrun-exec/tests/resume.rs
@@ -17,7 +17,7 @@ use planrun_exec::DoneState;
 use planrun_exec::done::Seen;
 use planrun_exec::journal::{self, End, Journal, Observer, Record, Seam};
 use planrun_exec::lock;
-use planrun_exec::policy::{Policy, PolicyClass};
+use planrun_exec::policy::{DefaultClassifier, Policy, PolicyClass};
 use planrun_exec::runner::preview::{Preview, preview};
 use planrun_exec::runner::resume::{HeadVerdict, analyse};
 use planrun_exec::runner::{Finished, RunConfig, Runner};
@@ -76,6 +76,7 @@ fn config(f: &Fixture, auto: &[PolicyClass]) -> RunConfig {
             timeout: Some(Duration::from_secs(60)),
             temp: f.outside(),
         },
+        devready: Default::default(),
     }
 }
 
@@ -354,7 +355,8 @@ fn preview_of(f: &Fixture, plan: &Plan) -> (Preview, planrun_exec::runner::resum
     let ws = Workspace::open(f.path(), f.env()).unwrap_or_else(|e| panic!("{e}"));
     let lines = journal::read(&f.outside().join("journal.jsonl")).unwrap_or_else(|e| panic!("{e}"));
     let analysis = analyse(&lines).unwrap_or_else(|| panic!("nothing to resume"));
-    let seen = preview(&ws, plan, &analysis).unwrap_or_else(|e| panic!("{e}"));
+    let seen = preview(&ws, plan, &analysis, &DefaultClassifier::default())
+        .unwrap_or_else(|e| panic!("{e}"));
     (seen, analysis)
 }
 
```

File `crates/planrun-exec/tests/runner.rs` (exact diff; save the block as `$env:TEMP\p10-t3-crates-planrun-exec-tests-runner-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-exec/tests/runner.rs b/crates/planrun-exec/tests/runner.rs
index 6056d87..5f798fe 100644
--- a/crates/planrun-exec/tests/runner.rs
+++ b/crates/planrun-exec/tests/runner.rs
@@ -97,6 +97,7 @@ fn run(
             timeout: Some(Duration::from_secs(60)),
             temp: f.outside(),
         },
+        devready: Default::default(),
     };
     let finished = Runner::new(plan, &ws, &mut journal, &mut ui, config)
         .run()
```

File `crates/planrun-tui/src/jobs.rs` (exact diff; save the block as `$env:TEMP\p10-t3-crates-planrun-tui-src-jobs-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/jobs.rs b/crates/planrun-tui/src/jobs.rs
index e991667..5b04f0f 100644
--- a/crates/planrun-tui/src/jobs.rs
+++ b/crates/planrun-tui/src/jobs.rs
@@ -8,11 +8,14 @@ use std::path::{Path, PathBuf};
 use std::sync::Arc;
 use std::time::UNIX_EPOCH;
 
+use planrun_exec::devready;
 use planrun_exec::discover::Discovery;
 use planrun_exec::journal::{self, End, Line, Record};
 use planrun_exec::lock;
+use planrun_exec::policy::DefaultClassifier;
 use planrun_exec::preflight::{self, DryRun};
 use planrun_exec::runner::resume::analyse;
+use planrun_exec::shell::SessionConfig;
 use planrun_exec::workspace::Workspace;
 use planrun_parse::{Parsed, Registry, Severity, parse_plan, source};
 
@@ -45,6 +48,16 @@ impl Context {
         journal::dir(&self.git_dir)
     }
 
+    /// How a session of a run starts here: at the root, with [`Context::env`], no timeout.
+    pub fn session(&self) -> SessionConfig {
+        SessionConfig {
+            root: self.root.clone(),
+            env: self.env.clone(),
+            timeout: None,
+            temp: std::env::temp_dir(),
+        }
+    }
+
     /// The built-in formats with the discovered ones layered on top (D95).
     pub fn registry(&self) -> Result<Registry, String> {
         let layers = self
@@ -413,7 +426,8 @@ fn preview(
     let lines = journal::read(journal_path).map_err(|e| e.to_string())?;
     let analysis = analyse(&lines).ok_or_else(|| "the journal has no run".to_owned())?;
     let ws = Workspace::open(&ctx.root, ctx.env.clone()).map_err(|e| e.to_string())?;
-    let preview = planrun_exec::runner::preview::preview(&ws, &parsed.plan, &analysis)
+    let classifier = DefaultClassifier::new(devready::for_plan(&parsed.plan, &ctx.session()));
+    let preview = planrun_exec::runner::preview::preview(&ws, &parsed.plan, &analysis, &classifier)
         .map_err(|e| e.to_string())?;
     let untracked = git_out(ctx, &["ls-files", "--others", "--exclude-standard"])
         .lines()
```

File `crates/planrun-tui/src/worker.rs` (full contents):

```rust
//! The runner on its worker thread (decision D90). The runner stays synchronous: it reaches the
//! terminal only through the [`Ui`] here, whose `ask`, `shell`, `view` and `diff` are blocking
//! round trips to the render thread; `status` and `output` are sent and not waited on. The live
//! view comes from the journal: an observer, built on this thread (it is not `Send`), forwards
//! every record over the same channel.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};

use planrun_exec::devready;
use planrun_exec::journal::{self, Journal, Observer, Record, Seam};
use planrun_exec::lock;
use planrun_exec::policy::{Policy, PolicyClass};
use planrun_exec::runner::resume::analyse;
use planrun_exec::runner::{Finished, RunConfig, Runner};
use planrun_exec::shell::{OutLine, SessionConfig};
use planrun_exec::ui::{Position, Question, Reply, Ui};
use planrun_exec::workspace::Workspace;
use planrun_parse::Parsed;

use crate::app::Msg;
use crate::jobs::Context;

/// Builds an extra journal observer on the worker thread (the tests' crash seam, D93).
pub type ObserverFactory = Box<dyn FnOnce() -> Observer + Send>;

/// What to run.
pub struct RunRequest {
    /// The plan file.
    pub path: PathBuf,
    /// Its parsed plan.
    pub parsed: Arc<Parsed>,
    /// `--auto`.
    pub auto: Vec<PolicyClass>,
    /// `--run-expected-failures`.
    pub expected: bool,
    /// The first task, by position.
    pub from: Option<usize>,
    /// Resume the journal's unfinished run instead of starting one.
    pub resume: bool,
    /// More journal observers, after the TUI's own.
    pub observers: Vec<ObserverFactory>,
}

/// What the worker tells the render thread.
pub enum RunMsg {
    /// The run took the lock and opened its journal.
    Started,
    /// A journal record was appended.
    Record(Record),
    /// A step's commit wrote its n-th path.
    Wrote(usize),
    /// `Ui::status`.
    Status(String),
    /// `Ui::output`.
    Output(OutLine),
    /// `Ui::ask`: answer on the sender.
    Ask(Question, Sender<Reply>),
    /// `Ui::view`: show the action; reply when shown.
    View(Position, Sender<()>),
    /// `Ui::diff`: show the working tree's diff; reply when shown.
    Diff(Sender<()>),
    /// `Ui::shell`: run the `[o]` shell; reply when it exited.
    Shell(Sender<()>),
    /// The run ended, or could not start.
    Ended(Result<Finished, String>),
}

/// The [`Ui`] on the worker thread.
struct ChannelUi {
    tx: Sender<Msg>,
}

impl ChannelUi {
    fn send(&self, msg: RunMsg) {
        let _ = self.tx.send(Msg::Run(msg));
    }

    fn round_trip(&self, msg: impl FnOnce(Sender<()>) -> RunMsg) {
        let (tx, rx) = channel();
        self.send(msg(tx));
        let _ = rx.recv();
    }
}

impl Ui for ChannelUi {
    fn status(&mut self, line: &str) {
        self.send(RunMsg::Status(line.to_owned()));
    }

    fn output(&mut self, line: &OutLine) {
        self.send(RunMsg::Output(line.clone()));
    }

    fn ask(&mut self, question: &Question) -> Reply {
        let (tx, rx) = channel();
        self.send(RunMsg::Ask(question.clone(), tx));
        rx.recv()
            .unwrap_or_else(|_| Reply::Stop("the TUI closed before an answer".to_owned()))
    }

    fn view(&mut self, at: Position) {
        self.round_trip(|tx| RunMsg::View(at, tx));
    }

    fn diff(&mut self) {
        self.round_trip(RunMsg::Diff);
    }

    fn shell(&mut self) {
        self.round_trip(RunMsg::Shell);
    }
}

/// Starts `request` on a thread of its own; everything it has to say arrives as
/// [`Msg::Run`].
pub fn start(request: RunRequest, ctx: Arc<Context>, tx: Sender<Msg>) {
    std::thread::spawn(move || {
        let done = tx.clone();
        let result = catch_unwind(AssertUnwindSafe(|| run(request, &ctx, tx)));
        let ended = match result {
            Ok(ended) => ended,
            Err(payload) => Err(format!(
                "the run's thread panicked: {}",
                crate::jobs::panic_message(payload.as_ref())
            )),
        };
        let _ = done.send(Msg::Run(RunMsg::Ended(ended)));
    });
}

fn run(request: RunRequest, ctx: &Context, tx: Sender<Msg>) -> Result<Finished, String> {
    let ws = Workspace::open(&ctx.root, ctx.env.clone()).map_err(|e| e.to_string())?;
    let _lock = lock::acquire(&ctx.journal_dir()).map_err(|e| e.to_string())?;
    let stem = request
        .path
        .file_stem()
        .map_or_else(|| "plan".to_owned(), |s| s.to_string_lossy().into_owned());
    let path = journal::path_for(&ctx.git_dir, &stem);
    let plan_path = ctx.plan_path(&request.path);
    let lines = journal::read(&path).map_err(|e| e.to_string())?;
    if let Some(other) = lines.iter().find_map(|l| match &l.record {
        Record::Run { plan, .. } if *plan != plan_path => Some(plan.clone()),
        _ => None,
    }) {
        return Err(format!(
            "the journal {} belongs to the plan {other}: two plans share a file name",
            path.display()
        ));
    }
    let analysis = analyse(&lines).filter(|a| a.resumable());
    if analysis.is_some() && !request.resume {
        return Err("the plan has an unfinished run: resume it from History (F4)".to_owned());
    }
    if analysis.is_none() && request.resume {
        return Err("there is no unfinished run to resume".to_owned());
    }
    let mut journal = Journal::open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    journal.observe(forward(tx.clone()));
    for factory in request.observers {
        journal.observe(factory());
    }
    let policy = Policy::new(&request.auto, request.expected).map_err(|e| e.to_string())?;
    let session = SessionConfig {
        root: ws.root().to_path_buf(),
        ..ctx.session()
    };
    let devready = devready::for_plan(&request.parsed.plan, &session);
    let config = RunConfig {
        plan_path,
        policy,
        from: request.from,
        to: None,
        session,
        devready,
    };
    let _ = tx.send(Msg::Run(RunMsg::Started));
    let mut ui = ChannelUi { tx };
    let plan = &request.parsed.plan;
    let mut runner = Runner::new(plan, &ws, &mut journal, &mut ui, config);
    let finished = match &analysis {
        Some(analysis) => runner.resume(analysis),
        None => runner.run(),
    };
    finished.map_err(|e| e.to_string())
}

/// The TUI's observer: every record and write, forwarded.
fn forward(tx: Sender<Msg>) -> Observer {
    Box::new(move |seam| {
        let msg = match seam {
            Seam::Appended(record) => RunMsg::Record(record.clone()),
            Seam::Wrote(n) => RunMsg::Wrote(n),
        };
        let _ = tx.send(Msg::Run(msg));
    })
}
```

File `tests/support/fixture.rs` (full contents):

```rust
//! A temporary copy of `tests/fixtures/greeter` as a git repository of its own, for the tests of
//! planrun-exec and planrun-cli (included with `#[path]`; D2 keeps the workspace at four
//! crates). Never inside this repository: the copy lives under the OS temp directory, and every
//! git call gets an environment that keeps the user's configuration out (no system config, an
//! empty global config, a ceiling above the copy), a cache directory of its own for the shells
//! (`XDG_CACHE_HOME`), and the synthetic DevReady effects file (`PLANRUN_DEVREADY_EFFECTS`,
//! D100), so no test reads the machine's DevReady module.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// The synthetic DevReady effects file every fixture's planrun reads (D100), as the path the
/// output shows.
pub fn devready_effects() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/devready-effects.json")
}

/// A fixture copy: `<temp>/planrun-test-<pid>-<nanos>-<n>/repo`, with the empty global config
/// next to it. Removed on drop.
pub struct Fixture {
    base: PathBuf,
    repo: PathBuf,
}

impl Fixture {
    /// The greeter fixture, committed once, with `core.autocrlf` set as given. With `true`, the
    /// working tree is checked out again so that its text files have CRLF line endings.
    pub fn greeter(autocrlf: bool) -> Fixture {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let base =
            std::env::temp_dir().join(format!("planrun-test-{}-{nanos}-{n}", std::process::id()));
        let repo = base.join("repo");
        std::fs::create_dir_all(&repo).unwrap_or_else(|e| panic!("{}: {e}", repo.display()));
        std::fs::write(base.join("gitconfig"), "").unwrap_or_else(|e| panic!("{e}"));
        let fixture = Fixture { base, repo };
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/greeter");
        copy_dir(&source, &fixture.repo);
        fixture.git(&["init", "-q", "-b", "main"]);
        let top = fixture.git(&["rev-parse", "--show-toplevel"]);
        assert_eq!(
            canonical(Path::new(top.trim())),
            canonical(&fixture.repo),
            "git init did not make the copy a repository of its own"
        );
        fixture.git(&[
            "config",
            "core.autocrlf",
            if autocrlf { "true" } else { "false" },
        ]);
        // No background `git maintenance run --auto` after a commit (detached since git 2.47):
        // its `.git/objects/maintenance.lock` would show in `snapshot`. `gc.auto` for older git.
        fixture.git(&["config", "maintenance.auto", "false"]);
        fixture.git(&["config", "gc.auto", "0"]);
        fixture.git(&["add", "-A"]);
        fixture.git(&["commit", "-q", "-m", "fixture"]);
        if autocrlf {
            fixture.checkout_again();
        }
        fixture
    }

    /// The repository root.
    pub fn path(&self) -> &Path {
        &self.repo
    }

    /// A directory next to the copy, outside the repository (removed with it): where a test's
    /// links point.
    pub fn outside(&self) -> PathBuf {
        let dir = self.base.join("outside");
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
        dir
    }

    /// The environment every git call of a test gets.
    pub fn env(&self) -> Vec<(OsString, OsString)> {
        let var = |k: &str, v: &str| (OsString::from(k), OsString::from(v));
        vec![
            var("GIT_CONFIG_NOSYSTEM", "1"),
            (
                OsString::from("GIT_CONFIG_GLOBAL"),
                self.base.join("gitconfig").into_os_string(),
            ),
            (
                OsString::from("GIT_CEILING_DIRECTORIES"),
                self.base.clone().into_os_string(),
            ),
            // pwsh's startup profile on Unix: shared, concurrent sessions corrupt it.
            (
                OsString::from("XDG_CACHE_HOME"),
                self.base.join("cache").into_os_string(),
            ),
            (
                OsString::from("PLANRUN_DEVREADY_EFFECTS"),
                devready_effects().into_os_string(),
            ),
            var("GIT_AUTHOR_NAME", "planrun test"),
            var("GIT_AUTHOR_EMAIL", "test@planrun.invalid"),
            var("GIT_COMMITTER_NAME", "planrun test"),
            var("GIT_COMMITTER_EMAIL", "test@planrun.invalid"),
        ]
    }

    /// Runs git in the copy with [`Fixture::env`]; panics when it fails. Returns stdout.
    pub fn git(&self, args: &[&str]) -> String {
        let out = Command::new("git")
            .args(args)
            .current_dir(&self.repo)
            .envs(self.env())
            .output()
            .unwrap_or_else(|e| panic!("git {args:?}: {e}"));
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    /// Writes `bytes` to `rel` (forward slashes) in the copy, creating directories.
    pub fn write(&self, rel: &str, bytes: &[u8]) {
        let path = self.repo.join(rel);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).unwrap_or_else(|e| panic!("{e}"));
        }
        std::fs::write(&path, bytes).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    }

    /// The bytes of `rel`, or `None` when it does not exist.
    pub fn read(&self, rel: &str) -> Option<Vec<u8>> {
        std::fs::read(self.repo.join(rel)).ok()
    }

    /// Every file under the copy, `.git` included: relative path → contents.
    pub fn snapshot(&self) -> BTreeMap<String, Vec<u8>> {
        let mut files = BTreeMap::new();
        collect(&self.repo, &self.repo, &mut files);
        files
    }

    /// `git status --porcelain` without refreshing the index.
    pub fn status(&self) -> String {
        self.git(&["--no-optional-locks", "status", "--porcelain"])
    }

    /// Deletes the tracked files and checks them out again, so that `core.autocrlf` applies.
    fn checkout_again(&self) {
        let listed = self.git(&["ls-files", "-z"]);
        for file in listed.split('\0').filter(|f| !f.is_empty()) {
            let path = self.repo.join(file);
            std::fs::remove_file(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        }
        self.git(&["checkout", "--", "."]);
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        clear_read_only(&self.base);
        if let Err(e) = std::fs::remove_dir_all(&self.base) {
            eprintln!(
                "could not remove the fixture copy {}: {e}",
                self.base.display()
            );
        }
    }
}

/// The path canonicalized, or as given when that fails.
pub fn canonical(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

/// Copies the fixture as git stores it: its files are text with LF line endings in this
/// repository, so CRLF from a checkout with `core.autocrlf=true` is turned back into LF, and the
/// copy's blob ids are the ones the plans name (`aa80cf1`). A `target/` from building the
/// fixture is skipped.
fn copy_dir(from: &Path, to: &Path) {
    let entries = std::fs::read_dir(from).unwrap_or_else(|e| panic!("{}: {e}", from.display()));
    for entry in entries {
        let entry = entry.unwrap_or_else(|e| panic!("{e}"));
        let target = to.join(entry.file_name());
        let kind = entry.file_type().unwrap_or_else(|e| panic!("{e}"));
        if kind.is_dir() && entry.file_name() == "target" {
            continue;
        }
        if kind.is_dir() {
            std::fs::create_dir_all(&target).unwrap_or_else(|e| panic!("{e}"));
            copy_dir(&entry.path(), &target);
            continue;
        }
        let bytes = std::fs::read(entry.path()).unwrap_or_else(|e| panic!("{e}"));
        let text = String::from_utf8(bytes).unwrap_or_else(|e| panic!("the fixture is text: {e}"));
        std::fs::write(&target, text.replace("\r\n", "\n")).unwrap_or_else(|e| panic!("{e}"));
    }
}

fn collect(root: &Path, dir: &Path, files: &mut BTreeMap<String, Vec<u8>>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(root, &path, files);
            continue;
        }
        let rel = path.strip_prefix(root).unwrap_or(&path);
        let key = rel.to_string_lossy().replace('\\', "/");
        files.insert(key, std::fs::read(&path).unwrap_or_default());
    }
}

/// git writes its object files read-only; Windows refuses to delete those.
fn clear_read_only(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            clear_read_only(&path);
            continue;
        }
        let Ok(meta) = std::fs::metadata(&path) else {
            continue;
        };
        let mut permissions = meta.permissions();
        if permissions.readonly() {
            #[allow(clippy::permissions_set_readonly_false)]
            permissions.set_readonly(false);
            let _ = std::fs::set_permissions(&path, permissions);
        }
    }
}
```

**Step 2 — verify**

Targeted: the CLI dry-run and run tests, then the journal tests:

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; cargo test -p planrun-cli --test dry_run; cargo test -p planrun-exec --lib journal
```

Expected (exit code 0; summary lines):

```text
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 73 filtered out; finished in …s
```

Gate:

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; cargo fmt --check; if ($LASTEXITCODE -eq 0) { cargo clippy --all-targets -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo clippy -p planrun-cli --all-targets --features e2e -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo test }; if ($LASTEXITCODE -eq 0) { cargo test -p planrun-cli --features e2e --test run }; $gate = $LASTEXITCODE; "gate exit code: $gate"
```

Expected (exit code 0; summary lines):

```text
gate exit code: 0
```

**Step 3 — commit**

Only the task's paths are staged, only when the gate's exit code above was 0, and only when every staged file is the verified one:

```powershell
if ($gate -eq 0) {
  git add -- crates/planrun-cli/src/dry_run.rs crates/planrun-cli/src/main.rs crates/planrun-cli/src/run.rs crates/planrun-cli/tests/dry_run.rs crates/planrun-cli/tests/snapshots/dry_run__dry_run_assay_style.snap crates/planrun-cli/tests/snapshots/dry_run__dry_run_create_exists.snap crates/planrun-exec/src/devready.rs crates/planrun-exec/src/journal.rs crates/planrun-exec/src/journal_tests.rs crates/planrun-exec/src/runner/mod.rs crates/planrun-exec/src/runner/preview.rs crates/planrun-exec/src/runner/resume.rs crates/planrun-exec/tests/resume.rs crates/planrun-exec/tests/runner.rs crates/planrun-tui/src/jobs.rs crates/planrun-tui/src/worker.rs tests/support/fixture.rs
  $verified = [ordered]@{
      'crates/planrun-cli/src/dry_run.rs' = '2b3d705be2d517e24bf88cb936b70000157a62f3'
      'crates/planrun-cli/src/main.rs' = '3f4fb5ba16f9c11454a5c687d6aa413b5f24b758'
      'crates/planrun-cli/src/run.rs' = 'bb28c40fb80e792eb33d031272ca3e94b14db5d1'
      'crates/planrun-cli/tests/dry_run.rs' = '3c001f42fd9f246b400b11467e64723ad6b561cc'
      'crates/planrun-cli/tests/snapshots/dry_run__dry_run_assay_style.snap' = 'cedef77d932a1b0e58187334e82ef7a4c02af6da'
      'crates/planrun-cli/tests/snapshots/dry_run__dry_run_create_exists.snap' = '32687d903975336eecad59f6875334a7233b467d'
      'crates/planrun-exec/src/devready.rs' = '7f32465ee61afa7162b6954a7c438a33de0441b6'
      'crates/planrun-exec/src/journal.rs' = '5a52f5ef8136e4f4bfc4738c97af78121c27afb2'
      'crates/planrun-exec/src/journal_tests.rs' = '4dd4579f67a8c0f809e8f20beef848a6058588c8'
      'crates/planrun-exec/src/runner/mod.rs' = 'a936a9c278bf92339ce7517bf86dc88857459b63'
      'crates/planrun-exec/src/runner/preview.rs' = 'cd308c73c5a0de7deedf85184dc522dc26860cc2'
      'crates/planrun-exec/src/runner/resume.rs' = '972fd7ed0d793003fe74bdf4a11c51d48c122d78'
      'crates/planrun-exec/tests/resume.rs' = 'ad1e89574c1f746b282ff4ca09fe80917928204e'
      'crates/planrun-exec/tests/runner.rs' = '5f798fe4b239088d60831be974e3d01b1f8ac2b7'
      'crates/planrun-tui/src/jobs.rs' = '5b04f0f7fb6f8fbcfeb1f937a106bb3e89151512'
      'crates/planrun-tui/src/worker.rs' = '937063d53763e65100721295b9bf2804d9a173af'
      'tests/support/fixture.rs' = '18702bafa1e2ccf251ad022efaeb8df408684d01'
  }
  $differ = @($verified.Keys | Where-Object { (git rev-parse ":$_") -ne $verified[$_] })
  if ($differ.Count -eq 0) { git commit -m "P10-T3: runs, resumes and the dry run use the installed DevReady classes" }
  else { "staged files differ from the verified tree: $($differ -join ', ')" }
} else { "the gate failed (exit code $gate): fix the task before committing" }
git status --porcelain
```

Expected: the commit, then no output from `git status --porcelain`. A line naming files instead of the commit means those files differ from the verified tree.

### P10-T4: the TUI shows and uses the installed DevReady classes

**Goal:** The dry-run job looks the table up beside the dry run (`Done::DryRun.devready`), and Inspect classifies with it (`Inspect.classifier`); until it arrives, ACTION says `class pending` for a pwsh script (`Inspect.classes_pending`). `Run::new` takes Inspect's classifier, and `RunMsg::Started` carries the run's own table, so the Run view's pending tags use it; the worker sends the console `DevReady classes: <version>` and, on a resume with another source, the change. DRY RUN ends with the same line (`DryLine::Note`); the TUI shows the version, not the path (`inspect::devready_source`). The Inspect snapshot's row 30 gains `DevReady classes: 0.0.0-fixture`; the TUI run test checks the console line.

**Files**

- Modify `crates/planrun-tui/src/app.rs`
- Modify `crates/planrun-tui/src/app_tests.rs`
- Modify `crates/planrun-tui/src/inspect.rs`
- Modify `crates/planrun-tui/src/inspect/draw.rs`
- Modify `crates/planrun-tui/src/jobs.rs`
- Modify `crates/planrun-tui/src/run.rs`
- Modify `crates/planrun-tui/src/run_tests.rs`
- Modify `crates/planrun-tui/src/worker.rs`
- Modify `crates/planrun-tui/tests/run.rs`
- Modify `crates/planrun-tui/tests/snapshots/inspect__inspect_shows_the_selected_patch_its_verdict_and_the_dry_run.snap`

Over 300 lines, so they come as exact diffs: `crates/planrun-tui/src/app.rs`, `crates/planrun-tui/src/inspect.rs`, `crates/planrun-tui/src/inspect/draw.rs`, `crates/planrun-tui/src/jobs.rs`, `crates/planrun-tui/src/run.rs`.

**Step 1 — write the files**

File `crates/planrun-tui/src/app.rs` (exact diff; save the block as `$env:TEMP\p10-t4-crates-planrun-tui-src-app-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/app.rs b/crates/planrun-tui/src/app.rs
index e84ca42..e49cff4 100644
--- a/crates/planrun-tui/src/app.rs
+++ b/crates/planrun-tui/src/app.rs
@@ -9,6 +9,8 @@ use ratatui::buffer::Buffer;
 use ratatui::layout::Rect;
 use ratatui::style::Style;
 
+use planrun_exec::policy::DefaultClassifier;
+
 use crate::chrome::{self, MIN, Nav};
 use crate::draw::fill;
 use crate::glyph::{Glyph, Glyphs};
@@ -246,6 +248,7 @@ impl App {
                 path,
                 fingerprint,
                 result,
+                devready,
             } => {
                 let Some(inspect) = self.inspect.as_mut() else {
                     return Vec::new();
@@ -255,6 +258,8 @@ impl App {
                         Ok(dry) => Bg::Current(dry),
                         Err(e) => Bg::Failed(e),
                     };
+                    inspect.classifier = DefaultClassifier::new(devready);
+                    inspect.classes_pending = false;
                 }
                 Vec::new()
             }
@@ -303,7 +308,7 @@ impl App {
             return Vec::new();
         };
         match msg {
-            RunMsg::Started => run.started(),
+            RunMsg::Started(devready) => run.started(devready),
             RunMsg::Record(record) => {
                 if let Follow::Changes(task, paths) = run.record(now, &record) {
                     return vec![Effect::Job(Job::Changes { task, paths })];
@@ -483,6 +488,7 @@ impl App {
             assumed.clone(),
             true,
             self.now(),
+            DefaultClassifier::default(),
         ));
         self.view = View::Plan;
         vec![Effect::Run(RunRequest {
@@ -767,12 +773,14 @@ impl App {
         let path = inspect.path.clone();
         let parsed = inspect.parsed.clone();
         let assumed = inspect.assumed.clone();
+        let classifier = inspect.classifier.clone();
         self.run = Some(Run::new(
             path.clone(),
             parsed.clone(),
             assumed.clone(),
             false,
             self.now(),
+            classifier,
         ));
         self.view = View::Plan;
         vec![Effect::Run(RunRequest {
```

File `crates/planrun-tui/src/app_tests.rs` (full contents):

```rust
//! The app's own tests: what a terminal below the minimum shows.

use std::sync::mpsc::channel;

use planrun_exec::discover::Discovery;
use planrun_exec::ui::{Choice, Question, QuestionKind};
use planrun_parse::{Registry, parse_plan};

use super::*;
use crate::grid::grid;
use crate::jobs::Listing;

const PLAN: &str = include_str!("../../../tests/corpus/synthetic/assay-style.md");

fn app() -> App {
    let ctx = Context {
        root: PathBuf::from("."),
        git_dir: PathBuf::from(".git"),
        repo: "greeter".to_owned(),
        target: "greeter".to_owned(),
        listing: Listing::Dir(PathBuf::from("plans")),
        plans_label: "plans".to_owned(),
        version: "0.1.0".to_owned(),
        env: Vec::new(),
        discovery: Discovery::default(),
    };
    App::new(ctx, Glyphs::unicode(), Arc::new(|| 0), None)
}

#[test]
fn below_the_minimum_an_open_dock_is_drawn_alone_and_answers() {
    let registry = Registry::with_builtins().unwrap_or_else(|e| panic!("{e}"));
    let parsed = parse_plan(&registry, "assay-style.md", PLAN.as_bytes(), None)
        .unwrap_or_else(|e| panic!("{e:?}"));
    let mut app = app();
    let mut run = Run::new(
        PathBuf::from("assay-style.md"),
        Arc::new(parsed),
        Assumed::default(),
        false,
        0,
        DefaultClassifier::default(),
    );
    let (tx, rx) = channel();
    run.ask(
        Question {
            kind: QuestionKind::Manual,
            at: None,
            text: vec!["check it by hand".to_owned()],
            choices: vec![Choice::Continue, Choice::Quit],
            typed: None,
        },
        tx,
    );
    app.run = Some(run);
    app.view = View::Plan;
    let mut buf = Buffer::empty(Rect::new(0, 0, 80, 24));
    app.draw(&mut buf);
    let text = grid(&buf);
    assert!(text.contains("MANUAL"), "{text}");
    assert!(!text.contains("terminal too small"), "{text}");
    app.key(Key::Enter);
    assert_eq!(
        rx.recv().ok(),
        Some(planrun_exec::ui::Reply::Choice(Choice::Continue))
    );
    let mut buf = Buffer::empty(Rect::new(0, 0, 80, 24));
    app.draw(&mut buf);
    assert!(grid(&buf).contains("terminal too small"));
}
```

File `crates/planrun-tui/src/inspect.rs` (exact diff; save the block as `$env:TEMP\p10-t4-crates-planrun-tui-src-inspect-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/inspect.rs b/crates/planrun-tui/src/inspect.rs
index f063a52..9a9d773 100644
--- a/crates/planrun-tui/src/inspect.rs
+++ b/crates/planrun-tui/src/inspect.rs
@@ -12,9 +12,9 @@ use ratatui::layout::Rect;
 use ratatui::style::Style;
 
 use planrun_exec::finding::{Finding, Severity};
-use planrun_exec::policy::{Decision, DefaultClassifier, Policy, PolicyClass};
+use planrun_exec::policy::{Decision, DefaultClassifier, EffectsSource, Policy, PolicyClass};
 use planrun_exec::preflight::{ActionReport, DryRun, Outcome};
-use planrun_model::{Action, ActionKind, PathOrigin, Plan};
+use planrun_model::{Action, ActionKind, PathOrigin, Plan, Shell};
 use planrun_parse::Parsed;
 
 use crate::diff::{self, FileDiff};
@@ -139,6 +139,10 @@ pub struct Inspect {
     pub dry_top: usize,
     /// The policy picker is open.
     pub picking: bool,
+    /// Classifies the plan's scripts: no DevReady classes until the dry run brings them (D100).
+    pub classifier: DefaultClassifier,
+    /// The dry run has not brought DevReady's classes yet: ACTION says so for a pwsh script.
+    pub classes_pending: bool,
 }
 
 impl Inspect {
@@ -154,6 +158,8 @@ impl Inspect {
             action_top: 0,
             dry_top: 0,
             picking: false,
+            classifier: DefaultClassifier::default(),
+            classes_pending: true,
         }
     }
 
@@ -250,7 +256,7 @@ impl Inspect {
             task,
             &task.steps[s].actions[a],
             &plan.source,
-            &DefaultClassifier::default(),
+            &self.classifier,
         )
     }
 
@@ -463,10 +469,20 @@ fn kind_name(action: &Action) -> &'static str {
     }
 }
 
-fn class_line(plan: &Plan, task: &planrun_model::Task, action: &Action) -> (String, Token) {
+fn class_line(
+    plan: &Plan,
+    task: &planrun_model::Task,
+    action: &Action,
+    classifier: &DefaultClassifier,
+    pending: bool,
+) -> (String, Token) {
     match &action.kind {
+        ActionKind::RunScript(s) | ActionKind::Commit(s) if pending && s.shell == Shell::Pwsh => (
+            "class pending: DevReady's classes are being looked up".into(),
+            Token::Fg3,
+        ),
         ActionKind::RunScript(s) | ActionKind::Commit(s) => {
-            let c = DefaultClassifier::default().explain(s.shell, plan.text(&s.body));
+            let c = classifier.explain(s.shell, plan.text(&s.body));
             let color = if c.class == PolicyClass::Destructive {
                 Token::Err
             } else {
@@ -564,3 +580,12 @@ fn crumb_label(plan: &Plan, action: &Action) -> String {
         _ => crate::text::fit(&label, 24, "…"),
     }
 }
+
+/// Where DevReady's classes came from, as the TUI shows it: the version, or why there are none
+/// (the CLI also names the file; D100).
+pub fn devready_source(source: &EffectsSource) -> String {
+    match source {
+        EffectsSource::Found { version, .. } => version.clone(),
+        missing => missing.to_string(),
+    }
+}
```

File `crates/planrun-tui/src/inspect/draw.rs` (exact diff; save the block as `$env:TEMP\p10-t4-crates-planrun-tui-src-inspect-draw-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/inspect/draw.rs b/crates/planrun-tui/src/inspect/draw.rs
index db9d712..0bc61fc 100644
--- a/crates/planrun-tui/src/inspect/draw.rs
+++ b/crates/planrun-tui/src/inspect/draw.rs
@@ -1,6 +1,8 @@
 //! Drawing the plan view in Inspect mode: the navigator, ACTION and DRY RUN, and the policy
 //! picker (docs/tui-design.md §6.B). The state it draws lives in the parent module.
 
+use planrun_exec::devready::has_pwsh_script;
+
 use super::*;
 use crate::draw::{Surface, plan_regions};
 
@@ -108,7 +110,8 @@ impl Inspect {
         };
         let decision = self.decision(t, s, a);
         let x = label(buf, y, "class");
-        let (class_text, class_color) = class_line(plan, task, action);
+        let (class_text, class_color) =
+            class_line(plan, task, action, &self.classifier, self.classes_pending);
         Pen::new(buf, x, y, right, g).text(&class_text, fg(class_color));
         y += 1;
         let x = label(buf, y, "policy");
@@ -290,6 +293,9 @@ impl Inspect {
                     pen.cell(&row.what, 34, fg(Token::Fg)).gap(1);
                     pen.text(&row.why, fg(row.why_color));
                 }
+                DryLine::Note(text) => {
+                    Pen::new(buf, inner.x + 1, y, inner.right(), g).text(text, fg(Token::Fg3));
+                }
                 DryLine::Summary(summary) => {
                     let mut pen = Pen::new(buf, inner.x + 1, y, inner.right(), g);
                     for (i, (s, color)) in summary.parts(g).iter().enumerate() {
@@ -404,6 +410,10 @@ impl Inspect {
         if !summary.parts(g).is_empty() {
             lines.push(DryLine::Summary(summary));
         }
+        if has_pwsh_script(plan) {
+            let source = devready_source(self.classifier.devready().source());
+            lines.push(DryLine::Note(format!("DevReady classes: {source}")));
+        }
         lines
     }
 
@@ -476,6 +486,8 @@ enum DryLine {
     Row(DryRow),
     /// The one line for the rest.
     Summary(Summary),
+    /// A plain line after it: where the DevReady classes came from.
+    Note(String),
 }
 
 /// What the summary line counts.
@@ -562,7 +574,7 @@ fn band_counts(lines: &[DryLine], g: Glyphs) -> Vec<(String, Token)> {
             DryLine::Section(title) => group = title,
             DryLine::Row(_) if group == "ERRORS" => errors += 1,
             DryLine::Row(_) if group == "WARNINGS" => warnings += 1,
-            DryLine::Row(_) => {}
+            DryLine::Row(_) | DryLine::Note(_) => {}
             DryLine::Summary(summary) => clean = summary.clean,
         }
     }
```

File `crates/planrun-tui/src/jobs.rs` (exact diff; save the block as `$env:TEMP\p10-t4-crates-planrun-tui-src-jobs-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/jobs.rs b/crates/planrun-tui/src/jobs.rs
index 5b04f0f..ee41a0a 100644
--- a/crates/planrun-tui/src/jobs.rs
+++ b/crates/planrun-tui/src/jobs.rs
@@ -12,7 +12,7 @@ use planrun_exec::devready;
 use planrun_exec::discover::Discovery;
 use planrun_exec::journal::{self, End, Line, Record};
 use planrun_exec::lock;
-use planrun_exec::policy::DefaultClassifier;
+use planrun_exec::policy::{DefaultClassifier, DevReadyEffects};
 use planrun_exec::preflight::{self, DryRun};
 use planrun_exec::runner::resume::analyse;
 use planrun_exec::shell::SessionConfig;
@@ -304,6 +304,8 @@ pub enum Done {
         fingerprint: String,
         /// The report, or why it could not run.
         result: Result<DryRun, String>,
+        /// DevReady's classes for the plan (D100), looked up with the dry run.
+        devready: Arc<DevReadyEffects>,
     },
 }
 
@@ -360,6 +362,7 @@ impl Job {
                     path,
                     fingerprint,
                     result: Err(e),
+                    devready: Arc::default(),
                 })
             }
         }
@@ -396,10 +399,12 @@ impl Job {
                 let result = Workspace::open(&ctx.root, ctx.env.clone())
                     .and_then(|ws| preflight::dry_run(&ws, plan))
                     .map_err(|e| e.to_string());
+                let devready = devready::for_plan(plan, &ctx.session());
                 Done::DryRun {
                     path,
                     fingerprint: plan.source.fingerprint.to_string(),
                     result,
+                    devready,
                 }
             }
         }
```

File `crates/planrun-tui/src/run.rs` (exact diff; save the block as `$env:TEMP\p10-t4-crates-planrun-tui-src-run-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/run.rs b/crates/planrun-tui/src/run.rs
index 7203288..6d18734 100644
--- a/crates/planrun-tui/src/run.rs
+++ b/crates/planrun-tui/src/run.rs
@@ -15,6 +15,7 @@ use ratatui::layout::Rect;
 use ratatui::style::Style;
 
 use planrun_exec::journal::{At, Outcome, Record};
+use planrun_exec::policy::{DefaultClassifier, DevReadyEffects};
 use planrun_exec::runner::Finished;
 use planrun_exec::shell::{OutLine, Stream};
 use planrun_exec::ui::{Question, Reply};
@@ -167,6 +168,8 @@ pub struct Run {
     pub frame: u8,
     /// The clock at the last tick, for the running action's elapsed time.
     pub now: u64,
+    /// Classifies the pending actions: the run's own DevReady classes once it started (D100).
+    pub classifier: DefaultClassifier,
 }
 
 /// What the upper right panel shows while a run is on.
@@ -189,13 +192,15 @@ pub enum Follow {
 }
 
 impl Run {
-    /// A run of `parsed` with `assumed`, starting at `now`.
+    /// A run of `parsed` with `assumed`, starting at `now`; its pending actions are classified
+    /// by `classifier` (Inspect's) until the run's own DevReady classes arrive.
     pub fn new(
         path: PathBuf,
         parsed: Arc<Parsed>,
         assumed: Assumed,
         resume: bool,
         now: u64,
+        classifier: DefaultClassifier,
     ) -> Run {
         Run {
             path,
@@ -224,6 +229,7 @@ impl Run {
             ending: false,
             frame: 0,
             now,
+            classifier,
         }
     }
 
@@ -274,9 +280,10 @@ impl Run {
         });
     }
 
-    /// The run started.
-    pub fn started(&mut self) {
+    /// The run started, classifying with `devready`.
+    pub fn started(&mut self, devready: Arc<DevReadyEffects>) {
         self.phase = Phase::Executing;
+        self.classifier = DefaultClassifier::new(devready);
     }
 
     /// The run ended.
@@ -750,12 +757,10 @@ impl Run {
                 }
             }
             None => {
-                let decision = self.assumed.policy().decide(
-                    task,
-                    action,
-                    &plan.source,
-                    &planrun_exec::policy::DefaultClassifier::default(),
-                );
+                let decision =
+                    self.assumed
+                        .policy()
+                        .decide(task, action, &plan.source, &self.classifier);
                 let (tag, tag_color) =
                     if matches!(action.kind, ActionKind::Commit(_)) && self.gate_shut(t) {
                         ("gate shut".to_owned(), Token::Warn)
```

File `crates/planrun-tui/src/run_tests.rs` (full contents):

```rust
//! The run view's own tests: the navigator's tags and the console (D98).

use planrun_parse::{Registry, parse_plan};

use super::*;

const PLAN: &str = include_str!("../../../tests/corpus/synthetic/assay-style.md");

fn run() -> Run {
    let registry = Registry::with_builtins().unwrap_or_else(|e| panic!("{e}"));
    let parsed = parse_plan(&registry, "assay-style.md", PLAN.as_bytes(), None)
        .unwrap_or_else(|e| panic!("{e:?}"));
    Run::new(
        PathBuf::from("assay-style.md"),
        Arc::new(parsed),
        Assumed::default(),
        false,
        0,
        DefaultClassifier::default(),
    )
}

#[test]
fn the_running_action_shows_its_elapsed_time_and_a_passed_one_no_tag() {
    let mut run = run();
    run.acts.insert((0, 1, 0), Act::Running(1_000));
    run.now = 3_500;
    assert_eq!(run.mark(Node::Action(0, 1, 0)).tag, "2.5s");
    run.acts.insert(
        (0, 1, 0),
        Act::Ended {
            outcome: Outcome::Passed,
            took: 2_500,
        },
    );
    assert_eq!(run.mark(Node::Action(0, 1, 0)).tag, "");
}

#[test]
fn an_accepted_mismatch_shows_the_commit_s_gate_shut() {
    let mut run = run();
    let commit = |t: usize| {
        let task = &run.plan().tasks[t];
        task.steps
            .iter()
            .enumerate()
            .find_map(|(s, step)| {
                step.actions
                    .iter()
                    .position(|a| matches!(a.kind, ActionKind::Commit(_)))
                    .map(|a| Node::Action(t, s, a))
            })
            .unwrap_or_else(|| panic!("task {t} has no commit"))
    };
    let (first, second) = (commit(0), commit(1));
    assert_eq!(run.mark(first).tag, "");
    run.acts.insert(
        (0, 1, 0),
        Act::Ended {
            outcome: Outcome::Accepted,
            took: 10,
        },
    );
    let mark = run.mark(first);
    assert_eq!(
        (mark.tag.as_str(), mark.tag_color),
        ("gate shut", Token::Warn)
    );
    assert_eq!(run.mark(second).tag, "", "another task's gate");
}

#[test]
fn t_shows_and_hides_the_console_s_times() {
    let mut run = run();
    run.status(65_000, "preflight: clean");
    let screen = |run: &Run| {
        let area = Rect::new(0, 0, 120, 34);
        let mut buf = Buffer::empty(area);
        run.draw(&mut buf, area, Glyphs::unicode());
        crate::grid::grid(&buf)
    };
    assert!(!screen(&run).contains("01:05"));
    assert!(run.key(Key::Char('t')));
    assert!(screen(&run).contains("01:05  · preflight: clean"));
    assert!(run.key(Key::Char('t')));
    assert!(!screen(&run).contains("01:05"));
}

#[test]
fn a_task_s_separator_ends_with_its_hash_or_stopped() {
    let mut run = run();
    run.current = Some(0);
    assert!(task_end(&run, 0).is_empty(), "a running task");
    run.tasks_done.insert(0, Some("abcdef1234".to_owned()));
    let done: Vec<String> = task_end(&run, 0).into_iter().map(|(s, _)| s).collect();
    assert_eq!(done, ["✓", "abcdef1"]);
    run.current = Some(1);
    run.phase = Phase::Ended(Err("planrun stopped".to_owned()));
    assert_eq!(task_end(&run, 1), [("✕ stopped".to_owned(), Token::Err)]);
}
```

File `crates/planrun-tui/src/worker.rs` (full contents):

```rust
//! The runner on its worker thread (decision D90). The runner stays synchronous: it reaches the
//! terminal only through the [`Ui`] here, whose `ask`, `shell`, `view` and `diff` are blocking
//! round trips to the render thread; `status` and `output` are sent and not waited on. The live
//! view comes from the journal: an observer, built on this thread (it is not `Send`), forwards
//! every record over the same channel.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};

use planrun_exec::devready;
use planrun_exec::journal::{self, Journal, Observer, Record, Seam};
use planrun_exec::lock;
use planrun_exec::policy::{DevReadyEffects, Policy, PolicyClass};
use planrun_exec::runner::resume::{Analysis, analyse};
use planrun_exec::runner::{Finished, RunConfig, Runner};
use planrun_exec::shell::{OutLine, SessionConfig};
use planrun_exec::ui::{Position, Question, Reply, Ui};
use planrun_exec::workspace::Workspace;
use planrun_parse::Parsed;

use crate::app::Msg;
use crate::inspect::devready_source;
use crate::jobs::Context;

/// Builds an extra journal observer on the worker thread (the tests' crash seam, D93).
pub type ObserverFactory = Box<dyn FnOnce() -> Observer + Send>;

/// What to run.
pub struct RunRequest {
    /// The plan file.
    pub path: PathBuf,
    /// Its parsed plan.
    pub parsed: Arc<Parsed>,
    /// `--auto`.
    pub auto: Vec<PolicyClass>,
    /// `--run-expected-failures`.
    pub expected: bool,
    /// The first task, by position.
    pub from: Option<usize>,
    /// Resume the journal's unfinished run instead of starting one.
    pub resume: bool,
    /// More journal observers, after the TUI's own.
    pub observers: Vec<ObserverFactory>,
}

/// What the worker tells the render thread.
pub enum RunMsg {
    /// The run took the lock and opened its journal; it classifies with these DevReady classes
    /// (D100).
    Started(Arc<DevReadyEffects>),
    /// A journal record was appended.
    Record(Record),
    /// A step's commit wrote its n-th path.
    Wrote(usize),
    /// `Ui::status`.
    Status(String),
    /// `Ui::output`.
    Output(OutLine),
    /// `Ui::ask`: answer on the sender.
    Ask(Question, Sender<Reply>),
    /// `Ui::view`: show the action; reply when shown.
    View(Position, Sender<()>),
    /// `Ui::diff`: show the working tree's diff; reply when shown.
    Diff(Sender<()>),
    /// `Ui::shell`: run the `[o]` shell; reply when it exited.
    Shell(Sender<()>),
    /// The run ended, or could not start.
    Ended(Result<Finished, String>),
}

/// The [`Ui`] on the worker thread.
struct ChannelUi {
    tx: Sender<Msg>,
}

impl ChannelUi {
    fn send(&self, msg: RunMsg) {
        let _ = self.tx.send(Msg::Run(msg));
    }

    fn round_trip(&self, msg: impl FnOnce(Sender<()>) -> RunMsg) {
        let (tx, rx) = channel();
        self.send(msg(tx));
        let _ = rx.recv();
    }
}

impl Ui for ChannelUi {
    fn status(&mut self, line: &str) {
        self.send(RunMsg::Status(line.to_owned()));
    }

    fn output(&mut self, line: &OutLine) {
        self.send(RunMsg::Output(line.clone()));
    }

    fn ask(&mut self, question: &Question) -> Reply {
        let (tx, rx) = channel();
        self.send(RunMsg::Ask(question.clone(), tx));
        rx.recv()
            .unwrap_or_else(|_| Reply::Stop("the TUI closed before an answer".to_owned()))
    }

    fn view(&mut self, at: Position) {
        self.round_trip(|tx| RunMsg::View(at, tx));
    }

    fn diff(&mut self) {
        self.round_trip(RunMsg::Diff);
    }

    fn shell(&mut self) {
        self.round_trip(RunMsg::Shell);
    }
}

/// Starts `request` on a thread of its own; everything it has to say arrives as
/// [`Msg::Run`].
pub fn start(request: RunRequest, ctx: Arc<Context>, tx: Sender<Msg>) {
    std::thread::spawn(move || {
        let done = tx.clone();
        let result = catch_unwind(AssertUnwindSafe(|| run(request, &ctx, tx)));
        let ended = match result {
            Ok(ended) => ended,
            Err(payload) => Err(format!(
                "the run's thread panicked: {}",
                crate::jobs::panic_message(payload.as_ref())
            )),
        };
        let _ = done.send(Msg::Run(RunMsg::Ended(ended)));
    });
}

fn run(request: RunRequest, ctx: &Context, tx: Sender<Msg>) -> Result<Finished, String> {
    let ws = Workspace::open(&ctx.root, ctx.env.clone()).map_err(|e| e.to_string())?;
    let _lock = lock::acquire(&ctx.journal_dir()).map_err(|e| e.to_string())?;
    let stem = request
        .path
        .file_stem()
        .map_or_else(|| "plan".to_owned(), |s| s.to_string_lossy().into_owned());
    let path = journal::path_for(&ctx.git_dir, &stem);
    let plan_path = ctx.plan_path(&request.path);
    let lines = journal::read(&path).map_err(|e| e.to_string())?;
    if let Some(other) = lines.iter().find_map(|l| match &l.record {
        Record::Run { plan, .. } if *plan != plan_path => Some(plan.clone()),
        _ => None,
    }) {
        return Err(format!(
            "the journal {} belongs to the plan {other}: two plans share a file name",
            path.display()
        ));
    }
    let analysis = analyse(&lines).filter(|a| a.resumable());
    if analysis.is_some() && !request.resume {
        return Err("the plan has an unfinished run: resume it from History (F4)".to_owned());
    }
    if analysis.is_none() && request.resume {
        return Err("there is no unfinished run to resume".to_owned());
    }
    let mut journal = Journal::open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    journal.observe(forward(tx.clone()));
    for factory in request.observers {
        journal.observe(factory());
    }
    let policy = Policy::new(&request.auto, request.expected).map_err(|e| e.to_string())?;
    let session = SessionConfig {
        root: ws.root().to_path_buf(),
        ..ctx.session()
    };
    let devready = devready::for_plan(&request.parsed.plan, &session);
    let notes = devready_notes(&request.parsed.plan, &devready, analysis.as_ref());
    let config = RunConfig {
        plan_path,
        policy,
        from: request.from,
        to: None,
        session,
        devready,
    };
    let _ = tx.send(Msg::Run(RunMsg::Started(config.devready.clone())));
    for note in notes {
        let _ = tx.send(Msg::Run(RunMsg::Status(note)));
    }
    let mut ui = ChannelUi { tx };
    let plan = &request.parsed.plan;
    let mut runner = Runner::new(plan, &ws, &mut journal, &mut ui, config);
    let finished = match &analysis {
        Some(analysis) => runner.resume(analysis),
        None => runner.run(),
    };
    finished.map_err(|e| e.to_string())
}

/// The console's lines about DevReady's classes (D100): where they came from, and whether a
/// resumed run started with others. None when the plan has no pwsh script.
fn devready_notes(
    plan: &planrun_model::Plan,
    devready: &DevReadyEffects,
    analysis: Option<&Analysis>,
) -> Vec<String> {
    if !devready::has_pwsh_script(plan) {
        return Vec::new();
    }
    let now = devready.source();
    let mut notes = vec![format!("DevReady classes: {}", devready_source(now))];
    if let Some(was) = analysis.and_then(|a| a.run.devready.as_ref())
        && was != now
    {
        notes.push(format!(
            "DevReady classes changed since the run started: {} → {}",
            devready_source(was),
            devready_source(now)
        ));
    }
    notes
}

/// The TUI's observer: every record and write, forwarded.
fn forward(tx: Sender<Msg>) -> Observer {
    Box::new(move |seam| {
        let msg = match seam {
            Seam::Appended(record) => RunMsg::Record(record.clone()),
            Seam::Wrote(n) => RunMsg::Wrote(n),
        };
        let _ = tx.send(Msg::Run(msg));
    })
}
```

File `crates/planrun-tui/tests/run.rs` (full contents):

```rust
//! A run in the TUI (decisions D90, D93): the synthetic assay plan is inspected, run with the
//! policy Inspect assumes, answered in the dock, and committed, on a copy of the greeter fixture,
//! with the real runner on its worker thread.

mod support;

use std::time::Duration;

use planrun_exec::shell::{ShellError, locate};
use planrun_exec::ui::{Choice, Reply};
use planrun_model::Shell;
use planrun_tui::driver::Core;
use planrun_tui::jobs::Bg;
use planrun_tui::keys::Key;
use planrun_tui::run::Phase;
use ratatui::backend::TestBackend;
use support::{Setup, screen, setup};

/// Whether pwsh is there; without it the test is skipped unless shells are required (D63).
pub fn pwsh() -> bool {
    match locate(Shell::Pwsh) {
        Ok(_) => true,
        Err(e @ ShellError::Unavailable { .. })
            if std::env::var_os("PLANRUN_REQUIRE_SHELLS").is_none() =>
        {
            eprintln!("skipped: {e}");
            false
        }
        Err(e) => panic!("{e}"),
    }
}

/// Opens the assay plan, assumes `--auto read,build,modify` and presses `R`.
fn started(setup: &Setup) -> Core<TestBackend> {
    let mut core = setup.core();
    core.key(Key::Enter);
    let inspected = core.wait(Duration::from_secs(60), |app| {
        app.inspect()
            .is_some_and(|i| matches!(i.dry, Bg::Current(_)))
    });
    assert!(inspected, "the dry run did not finish");
    for key in [
        Key::Char('a'),
        Key::Char('r'),
        Key::Char('b'),
        Key::Char('m'),
        Key::Enter,
        Key::Char('R'),
    ] {
        core.key(key);
    }
    core
}

/// Waits for the next question or the end; `None` at the end.
fn next_question(core: &mut Core<TestBackend>) -> Option<String> {
    let came = core.wait(Duration::from_secs(300), |app| {
        app.run()
            .is_some_and(|r| r.dock.is_some() || matches!(r.phase, Phase::Ended(_)))
    });
    assert!(came, "the run neither asked nor ended in time");
    let run = core.app().run()?;
    run.dock.as_ref().map(|d| d.question.kind.name().to_owned())
}

/// Answers the open question as the plans' replays do: a typed question `yes`, a confirmation
/// `y`, anything else enter.
fn answer(core: &mut Core<TestBackend>) {
    let Some(dock) = core.app().run().and_then(|r| r.dock.as_ref()) else {
        return;
    };
    let keys: Vec<Key> = match dock.question.typed {
        Some(_) => "yes".chars().map(Key::Char).chain([Key::Enter]).collect(),
        None if dock.question.choices.contains(&Choice::Yes) => vec![Key::Char('y')],
        None => vec![Key::Enter],
    };
    for key in keys {
        core.key(key);
    }
}

#[test]
fn the_assay_plan_runs_to_two_commits_through_the_dock() {
    if !pwsh() {
        return;
    }
    let setup = setup(&["assay-style.md"]);
    let mut core = started(&setup);
    let mut asked = Vec::new();
    while let Some(kind) = next_question(&mut core) {
        if asked.is_empty() {
            let text = screen(&mut core);
            assert!(text.contains("waiting for you"), "{text}");
            assert!(text.contains("CHANGES"), "{text}");
        }
        asked.push(kind);
        assert!(asked.len() < 20, "too many questions: {asked:?}");
        answer(&mut core);
    }
    assert_eq!(
        asked,
        ["confirm", "confirm"],
        "the commits' prose confirmations"
    );
    let run = core.app().run().unwrap_or_else(|| panic!("no run"));
    match &run.phase {
        Phase::Ended(Ok(f)) => assert_eq!(f.reason, None, "{f:?}"),
        other => panic!("{other:?}"),
    }
    assert_eq!(run.tasks_done.len(), 2);
    let devready = run
        .console
        .iter()
        .any(|l| l.text == "DevReady classes: 0.0.0-fixture");
    assert!(
        devready,
        "the console does not name the DevReady classes (D100)"
    );
    let log = setup.fixture.git(&["log", "--format=%s"]);
    assert_eq!(log.lines().count(), 3, "{log}");
    assert_eq!(
        setup.fixture.status(),
        "",
        "the tree is clean after the run"
    );
    let text = screen(&mut core);
    assert!(text.contains("done"), "{text}");
}

#[test]
fn a_typed_question_refuses_a_word_it_does_not_take() {
    let (tx, rx) = std::sync::mpsc::channel();
    let question = planrun_exec::ui::Question {
        kind: planrun_exec::ui::QuestionKind::Gate {
            reasons: vec!["a skip by you".to_owned()],
        },
        at: None,
        text: Vec::new(),
        choices: Vec::new(),
        typed: Some(planrun_exec::ui::YES_OR_QUIT),
    };
    let mut dock = planrun_tui::dock::Dock::new(question, tx);
    for c in "y".chars() {
        assert_eq!(dock.key(Key::Char(c)), None);
    }
    assert_eq!(dock.key(Key::Enter), None, "a single key never answers");
    assert_eq!(dock.refused.as_deref(), Some("y"));
    for c in "yes".chars() {
        dock.key(Key::Char(c));
    }
    let reply = dock.key(Key::Enter).unwrap_or_else(|| panic!("no reply"));
    assert_eq!(reply, Reply::Typed("yes".to_owned()));
    dock.answer(reply);
    assert_eq!(rx.recv().ok(), Some(Reply::Typed("yes".to_owned())));
}
```

File `crates/planrun-tui/tests/snapshots/inspect__inspect_shows_the_selected_patch_its_verdict_and_the_dry_run.snap` (full contents):

```text
---
source: crates/planrun-tui/tests/inspect.rs
expression: screen(&mut core)
---
 0  PLANRUN   Plans  Plan  History   greeter › assay-style.md › P1-T1 › ± src/l…  INSPECT   policy default  dry run ✓ 4 ok
   0-0 fg/bg1, 1-7 fg/bg1 b, 8-9 fg/bg1, 10-16 fg3/bg1, 17-22 act/bg2 b, 23-31 fg3/bg1, 32-33 fg/bg1, 34-40 fg2/bg1, 41-43 fg3/bg1, 44-57 fg2/bg1, 58-60 fg3/bg1, 61-65 fg2/bg1, 66-68 fg3/bg1, 69-76 fg/bg1 b, 77-77 fg/bg1, 78-86 meta/bg1 b, 87-95 fg3/bg1, 96-102 fg/bg1 b, 103-112 fg3/bg1, 113-114 ok/bg1, 115-118 fg2/bg1, 119-119 fg/bg1
 1 ▎ PLAN  2 tasks                        ACTION  2 of 2 in step 1                                       assay-style.md:54
   0-0 act/sideband, 1-1 fg/sideband, 2-5 act/sideband b, 6-7 fg/sideband, 8-14 fg3/sideband, 15-35 fg/sideband, 36-36 fg/gut, 37-38 fg/bg1, 39-44 fg2/bg1 b, 45-46 fg/bg1, 47-62 fg3/bg1, 63-101 fg/bg1, 102-118 fg3/bg1, 119-119 fg/bg1
 2 
   0-35 fg/side, 36-36 fg/gut
 3  ✓ ▾ P1-T1 the greet module            ± APPLY PATCH  src/lib.rs
   0-0 fg/side, 1-1 ok/side b, 2-2 fg/side, 3-3 fg3/side b, 4-4 fg/side, 5-9 meta/side b, 10-10 fg/side, 11-26 fg/side b, 27-35 fg/side, 36-36 fg/gut, 39-39 fg2/bg0 b, 41-51 fg/bg0 b, 54-63 fg/bg0 b
 4  ✓   1 write the files
   0-0 fg/side, 1-1 ok/side b, 2-4 fg/side, 5-5 fg2/side, 6-6 fg/side, 7-21 fg2/side, 22-35 fg/side, 36-36 fg/gut
 5  ✓     + src/greet.rs                  class    Modify · in task scope (manifest: modify src/lib.rs)
   0-0 fg/side, 1-1 ok/side b, 2-6 fg/side, 7-7 fg3/side, 8-8 fg/side, 9-20 fg3/side, 21-35 fg/side, 36-36 fg/gut, 39-43 fg3/bg0, 48-99 fg2/bg0
 6 ▌✓     ± src/lib.rs                    policy   runs without asking: a file action inside the task's scope
   0-0 act/bg2, 1-1 ok/bg2 b, 2-6 fg/bg2, 7-7 fg/bg2 b, 8-8 fg/bg2, 9-18 fg/bg2 b, 19-35 fg/bg2, 36-36 fg/gut, 39-44 fg3/bg0, 48-105 fg2/bg0
 7  ·   2 verify                          dry run  ✓ aa80cf1 → 97bd92a · simulates cleanly
   0-0 fg/side, 1-1 fg3/side b, 2-4 fg/side, 5-5 fg2/side, 6-6 fg/side, 7-12 fg2/side, 13-35 fg/side, 36-36 fg/gut, 39-45 fg3/bg0, 48-48 ok/bg0, 50-86 fg2/bg0
 8  ·     $ cargo test greet       ask
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg3/side, 8-8 fg/side, 9-24 fg3/side, 25-31 fg/side, 32-34 fg2/side, 35-35 fg/side, 36-36 fg/gut
 9  ·     $ cargo test; $gate = $… ask    src/lib.rs  +2 −1     PLANNED                                          unified
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg3/side, 8-8 fg/side, 9-30 fg3/side, 31-31 fg/side, 32-34 fg2/side, 35-35 fg/side, 36-36 fg/gut, 38-38 fg/bg1, 39-48 fg/bg1 b, 49-50 fg/bg1, 51-55 fg2/bg1, 56-59 fg/bg1, 60-68 fg2/bg2 b, 69-109 fg/bg1, 110-116 fg3/bg1, 117-118 fg/bg1
10  ·   3 commit                                    @@ -1,8 +1,9 @@
   0-0 fg/side, 1-1 fg3/side b, 2-4 fg/side, 5-5 fg2/side, 6-6 fg/side, 7-12 fg2/side, 13-35 fg/side, 36-36 fg/gut, 49-63 fg3/bg0
11  ·     ⊙ commit                           1    1   //! A tiny fixture crate for the planrun corpus.
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg3/side, 8-8 fg/side, 9-14 fg3/side, 15-35 fg/side, 36-36 fg/gut, 39-42 fg3/bg0, 44-47 fg3/bg0, 49-49 fg3/bg0, 51-98 fg2/bg0
12                                           2    2
   0-35 fg/side, 36-36 fg/gut, 39-42 fg3/bg0, 44-47 fg3/bg0, 49-49 fg3/bg0
13  ✓ ▾ P1-T2 re-export greeting, re…             3 + pub mod greet;
   0-0 fg/side, 1-1 ok/side b, 2-2 fg/side, 3-3 fg3/side b, 4-4 fg/side, 5-9 meta/side b, 10-10 fg/side, 11-33 fg/side b, 34-35 fg/side, 36-36 fg/gut, 38-38 fg/addbg, 39-42 fg3/addbg, 43-43 fg/addbg, 44-47 fg3/addbg, 48-48 fg/addbg, 49-49 ok/addbg b, 50-118 fg/addbg
14  ·   ·                                    3    4   pub mod old;
   0-0 fg/side, 1-1 fg3/side b, 2-4 fg/side, 5-5 fg2/side, 6-35 fg/side, 36-36 fg/gut, 39-42 fg3/bg0, 44-47 fg3/bg0, 49-49 fg3/bg0, 51-62 fg2/bg0
15  ·     ∗ docs/modules.txt                 4    5
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg3/side, 8-8 fg/side, 9-24 fg3/side, 25-35 fg/side, 36-36 fg/gut, 39-42 fg3/bg0, 44-47 fg3/bg0, 49-49 fg3/bg0
16  ✓   1 write the files                    5    6   /// The greeting for `name`.
   0-0 fg/side, 1-1 ok/side b, 2-4 fg/side, 5-5 fg2/side, 6-6 fg/side, 7-21 fg2/side, 22-35 fg/side, 36-36 fg/gut, 39-42 fg3/bg0, 44-47 fg3/bg0, 49-49 fg3/bg0, 51-78 fg2/bg0
17  ✓     ± src/lib.rs                       6    7   pub fn greeting(name: &str) -> String {
   0-0 fg/side, 1-1 ok/side b, 2-6 fg/side, 7-7 fg3/side, 8-8 fg/side, 9-18 fg3/side, 19-35 fg/side, 36-36 fg/gut, 39-42 fg3/bg0, 44-47 fg3/bg0, 49-49 fg3/bg0, 51-89 fg2/bg0
18  ✓     − src/old.rs                       7      -     old::legacy_greeting(name)
   0-0 fg/side, 1-1 ok/side b, 2-6 fg/side, 7-7 fg3/side, 8-8 fg/side, 9-18 fg3/side, 19-35 fg/side, 36-36 fg/gut, 38-38 fg/delbg, 39-42 fg3/delbg, 43-43 fg/delbg, 44-47 fg3/delbg, 48-48 fg/delbg, 49-49 err/delbg b, 50-118 fg/delbg
19  ·     ∗ docs/modules.txt
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg3/side, 8-8 fg/side, 9-24 fg3/side, 25-35 fg/side, 36-119 fg/gut
20  ·   2 verify                          DRY RUN  advisory · preflight decides at run time                            ✓ 4
   0-0 fg/side, 1-1 fg3/side b, 2-4 fg/side, 5-5 fg2/side, 6-6 fg/side, 7-12 fg2/side, 13-35 fg/side, 36-36 fg/gut, 37-38 fg/wellband, 39-45 fg2/wellband b, 46-47 fg/wellband, 48-87 fg3/wellband, 88-115 fg/wellband, 116-118 ok/wellband, 119-119 fg/wellband
21  ·     $ New-Item -ItemType Di… ask
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg3/side, 8-8 fg/side, 9-30 fg3/side, 31-31 fg/side, 32-34 fg2/side, 35-35 fg/side, 36-36 fg/gut, 37-119 fg/well
22  ·     $ cargo test; $gate = $… ask   NEEDS YOU ───────────────────────────────────────────────────────────────────────
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg3/side, 8-8 fg/side, 9-30 fg3/side, 31-31 fg/side, 32-34 fg2/side, 35-35 fg/side, 36-36 fg/gut, 37-37 fg/well, 38-46 fg3/well b, 47-47 fg/well, 48-118 rule/well, 119-119 fg/well
23  ·   3 commit                          ◆ P1-T1  $ cargo test greet                 would ask (Build)
   0-0 fg/side, 1-1 fg3/side b, 2-4 fg/side, 5-5 fg2/side, 6-6 fg/side, 7-12 fg2/side, 13-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 warn/well b, 40-40 fg/well, 41-45 meta/well, 46-82 fg/well, 83-99 fg2/well, 100-119 fg/well
24  ·     ⊙ commit                        ◆ P1-T1  $ cargo test; $gate = $LASTEXITCO… would ask (Build)
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg3/side, 8-8 fg/side, 9-14 fg3/side, 15-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 warn/well b, 40-40 fg/well, 41-45 meta/well, 46-82 fg/well, 83-99 fg2/well, 100-119 fg/well
25                                        ◆ P1-T1  ⊙ commit                           would ask (Modify)
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 warn/well b, 40-40 fg/well, 41-45 meta/well, 46-82 fg/well, 83-100 fg2/well, 101-119 fg/well
26                                        ◆ P1-T2  $ New-Item -ItemType Directory -F… would ask (Modify)
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 warn/well b, 40-40 fg/well, 41-45 meta/well, 46-82 fg/well, 83-100 fg2/well, 101-119 fg/well
27                                        ◆ P1-T2  $ cargo test; $gate = $LASTEXITCO… would ask (Build)
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 warn/well b, 40-40 fg/well, 41-45 meta/well, 46-82 fg/well, 83-99 fg2/well, 100-119 fg/well
28                                        ◆ P1-T2  ⊙ commit                           would ask (Modify)
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 warn/well b, 40-40 fg/well, 41-45 meta/well, 46-82 fg/well, 83-100 fg2/well, 101-119 fg/well
29                                        ✓ 4 simulate cleanly · 2 not simulated · no dirt in the plan's paths
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-58 ok/well, 59-79 fg3/well, 80-106 fg2/well, 107-119 fg/well
30                                        DevReady classes: 0.0.0-fixture
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-69 fg3/well, 70-119 fg/well
31 
   0-35 fg/side, 36-36 fg/gut, 37-119 fg/well
32 
   0-35 fg/side, 36-36 fg/gut, 37-119 fg/well
33 
   0-35 fg/side, 36-36 fg/gut, 37-119 fg/well
34 
   0-35 fg/side, 36-36 fg/gut, 37-119 fg/well
35  R run with this policy   shift+R from this task   a policy…   enter fold   tab panel   ? all keys        planrun 0.1.0
   0-0 fg/bg1, 1-1 fg/bg1 b, 2-2 fg/bg1, 3-22 fg3/bg1, 23-25 fg/bg1, 26-32 fg/bg1 b, 33-33 fg/bg1, 34-47 fg3/bg1, 48-50 fg/bg1, 51-51 fg/bg1 b, 52-52 fg/bg1, 53-59 fg3/bg1, 60-62 fg/bg1, 63-67 fg/bg1 b, 68-68 fg/bg1, 69-72 fg3/bg1, 73-75 fg/bg1, 76-78 fg/bg1 b, 79-79 fg/bg1, 80-84 fg3/bg1, 85-87 fg/bg1, 88-88 fg/bg1 b, 89-89 fg/bg1, 90-97 fg3/bg1, 98-105 fg/bg1, 106-118 fg3/bg1, 119-119 fg/bg1
```

**Step 2 — verify**

Targeted: the TUI's Inspect and run tests:

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; cargo test -p planrun-tui --test inspect --test run
```

Expected (exit code 0; summary lines):

```text
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
```

Gate:

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; cargo fmt --check; if ($LASTEXITCODE -eq 0) { cargo clippy --all-targets -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo clippy -p planrun-cli --all-targets --features e2e -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo test }; if ($LASTEXITCODE -eq 0) { cargo test -p planrun-cli --features e2e --test run }; $gate = $LASTEXITCODE; "gate exit code: $gate"
```

Expected (exit code 0; summary lines):

```text
gate exit code: 0
```

**Step 3 — commit**

Only the task's paths are staged, only when the gate's exit code above was 0, and only when every staged file is the verified one:

```powershell
if ($gate -eq 0) {
  git add -- crates/planrun-tui/src/app.rs crates/planrun-tui/src/app_tests.rs crates/planrun-tui/src/inspect.rs crates/planrun-tui/src/inspect/draw.rs crates/planrun-tui/src/jobs.rs crates/planrun-tui/src/run.rs crates/planrun-tui/src/run_tests.rs crates/planrun-tui/src/worker.rs crates/planrun-tui/tests/run.rs crates/planrun-tui/tests/snapshots/inspect__inspect_shows_the_selected_patch_its_verdict_and_the_dry_run.snap
  $verified = [ordered]@{
      'crates/planrun-tui/src/app.rs' = 'e49cff4d773666968b07e2a1e9adfba459b7e63e'
      'crates/planrun-tui/src/app_tests.rs' = '4fb2fbfdf3d4e1e11314d05e20641bbd168957f9'
      'crates/planrun-tui/src/inspect.rs' = '9a9d77362d4518a698c1c6c3160d1c9d524e0b53'
      'crates/planrun-tui/src/inspect/draw.rs' = '0bc61fc5b62bb802d4df5d6c2fd145fea51ed425'
      'crates/planrun-tui/src/jobs.rs' = 'ee41a0aa076d50433d52a212b450ac5274bf0fad'
      'crates/planrun-tui/src/run.rs' = '6d187340850a36dadc329d6212e2c0ec061ca572'
      'crates/planrun-tui/src/run_tests.rs' = 'a77d3d20e418baad0880ff90215371d1609da374'
      'crates/planrun-tui/src/worker.rs' = '36370918b04199d65deb01678ca6e1e55812d9d3'
      'crates/planrun-tui/tests/run.rs' = '89594c00aaf12387d9662f02b4e012773ba57a3e'
      'crates/planrun-tui/tests/snapshots/inspect__inspect_shows_the_selected_patch_its_verdict_and_the_dry_run.snap' = '19ae71437416a431ba3791260fcdb44a7282fcea'
  }
  $differ = @($verified.Keys | Where-Object { (git rev-parse ":$_") -ne $verified[$_] })
  if ($differ.Count -eq 0) { git commit -m "P10-T4: the TUI shows and uses the installed DevReady classes" }
  else { "staged files differ from the verified tree: $($differ -join ', ')" }
} else { "the gate failed (exit code $gate): fix the task before committing" }
git status --porcelain
```

Expected: the commit, then no output from `git status --porcelain`. A line naming files instead of the commit means those files differ from the verified tree.

### P10-T5: D100 and the docs

**Goal:** D100 in `docs/decisions.md` (the spec's text, with stated decisions 1, 2, 4 and 15 folded in: the file cannot loosen any command planrun names) and D68's amendment line; architecture §6.5 gains the paragraph on DevReady's classes and its table the new Read and Build entries; CLAUDE.md's layout names `policy/devready` and `devready`, and its commands the local test. The verify step checks that no live file still names the old table (D68 and the plans and handovers keep it as history).

**Files**

- Modify `CLAUDE.md`
- Modify `docs/architecture.md`
- Modify `docs/decisions.md`

Over 300 lines, so they come as exact diffs: `docs/architecture.md`, `docs/decisions.md`.

**Step 1 — write the files**

File `CLAUDE.md` (full contents):

````markdown
# planrun

A Rust CLI that executes structured Markdown implementation plans against a git repository, task by
task, step by step: exactly what the plan says, nothing more. It is not an agent. Read
`docs/architecture.md` before changing code; `docs/decisions.md` holds the rules below with their
reasons (cited as `D<n>`).

## Priorities (D1, D25)

Correctness > maintainability/extensibility > execution speed > low memory > predictability.
When two of these conflict, the earlier one wins. Speed means no wasted process starts or repeated
reads; don't optimize I/O speculatively (cargo/npm dominate wall time).

## Layout

```
crates/planrun-model   the IR: Plan, Task, Step, Action, Span/TextRef, RepoPath, PathOrigin,
                       ManifestPath/PathPattern,
                       AbbrevBlobId
crates/planrun-parse   Markdown → IR: source, document, format, spec, registry, outline,
                       manifest, recognizer, recognize, kinds/ (one file per recognizer kind),
                       patch, check, diagnostic
crates/planrun-exec    IR → effects: git, workspace, eol, tree, handler, transaction,
                       preflight, finding (P3); shell/ (sessions, kill.rs: the only unsafe
                       code), expect, policy/ (classifier, decisions; devready: DevReady's
                       classes, P10) (P4); journal, lock,
                       done, ui, runner/ (tasks, scripts, sessions, gate, resume) (P5);
                       lock.live, runner/preview (P6b); discover (P7: format specs, plan
                       globs, plan names); devready (P10: the probe for DevReady's
                       effects file)
crates/planrun-cli     the `planrun` binary: check, show (view, render), run (dry_run, run,
                       ui: line prompts), resume, status, update (P6a, D83), tui, list (P7);
                       the `e2e` test feature (e2e.rs)
crates/planrun-tui     the TUI (P6c, docs/tui-design.md): app, driver, terminal, jobs,
                       worker (the runner's thread and its Ui); views plans, inspect, run,
                       dock, history, preview, palette, help; theme, glyph, draw, chrome,
                       tree, diff, grid (snapshots); README.md: the manual check list
formats/*.toml         built-in plan formats (embedded): assay, superpowers, before-after; the
                       file name is the format id
docs/                  architecture, plan-grammar, extending, decisions, roadmap,
                       tui-design, plans/, handovers/ (one per finished phase)
tests/corpus/          synthetic/ (one plan per format), invalid/ (one error each), local/ (private)
tests/fixtures/greeter the repo the synthetic assay plan applies to
tests/support          fixture.rs: a temporary git copy of the greeter fixture, included
                       with #[path] by the exec and cli tests
scripts/               install.ps1, install.sh (release or --from-source, D83); unplus.ps1
.github/workflows/     ci.yml (the gate on Windows and Linux), release.yml (on a v*.*.* tag)
```

## Hard rules

1. **planrun-parse never executes and never touches the repository. planrun-exec never depends on
   planrun-parse** (D2). Don't add a dependency that crosses these lines.
2. **No partial plans** (D3). Any error means no `Plan`, nothing runs.
3. **Nothing is dropped.** Every block of a task becomes an action, `Note` or `Manual` (D21). Once
   a recognizer's distinctive lead matched, a broken idiom is a `Malformed` error, never a
   fallback.
4. **The action set is closed** (D4). New plan wording maps onto existing actions. Adding an
   `ActionKind` follows docs/extending.md §4, all in one change, and only with Rens' agreement.
5. **New plan styles are data first** (D8): a TOML spec, then a recognizer kind, then a hand-written
   `Format`, in that order of preference (docs/extending.md).
6. **Paths in actions are `RepoPath`** (D7). Nothing outside the repository is written except
   `.git/planrun/` and the OS temp directory. The working tree gets only what the plan writes.
7. **Patches go through `git apply`** with exact context (D20). No fuzz, no `similar`-based
   patching.
8. **Prose never passes a script on its own** (D11); expected failures are skipped by default (D12).
9. **No new dependency without a line in docs/decisions.md D9.**
10. **Real plans stay in `tests/corpus/local/`** (git-ignored, D16). Never copy their content into
    committed files, tests, snapshots, docs or commit messages. Synthetic plans only.

## Commands

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo test -- --ignored local_corpus      # parses the private real plans, when present
cargo test -p planrun-cli --test local_classes -- --ignored --nocapture   # their script classes
cargo test -p planrun-exec --test local_devready_effects -- --ignored --nocapture   # ../DevReady's file
cargo clippy -p planrun-cli --all-targets --features e2e -- -D warnings
cargo test -p planrun-cli --features e2e --test run   # the end-to-end runs (D82)
cargo run -p planrun-cli -- check tests/corpus/synthetic/assay-style.md
```

The gate for every task is fmt, clippy (warnings are errors) and test, each also with the `e2e`
feature of planrun-cli (D82).

## Code conventions

- Library code: no `unwrap`/`expect` (clippy warns; the gate fails). Tests may use
  `unwrap_or_else(|e| panic!("{e}"))`.
- Every public item has a doc comment (`missing_docs` warns).
- Diagnostics have a stable kebab-case `code`; tests pin codes, snapshots pin messages.
- Text from the plan is a `TextRef`, never a copied `String`, except `TextRef::Owned` where the
  source isn't contiguous.
- Prefer enums over strings, traits for extension points, composition over deep generic layering.
- Keep functions flat: guard clauses and early returns, at most three levels of nesting.
- Recognizers are pure; parameters are validated when a spec loads, not when a plan is parsed.

## Tests

- Unit tests sit next to the code (`mod tests`), or in `<module>_tests.rs` once a file passes
  ~400 lines.
- `insta` snapshots for IR and CLI output. A changed snapshot is a review item: explain it in the
  commit, never re-pin by reflex.
- Adding a check rule adds a file to `tests/corpus/invalid/`. Adding a format adds a plan to
  `tests/corpus/synthetic/` with its snapshot.
- Execution tests run on a temporary copy of `tests/fixtures/greeter` (`git init` in the copy),
  never on this repository: `tests/support/fixture.rs` makes one under the OS temp directory,
  with an environment that keeps the user's git configuration out. A test keeps its state in
  its fixture (git config, the shells' `XDG_CACHE_HOME`), never in the runner's home or in
  state shared with parallel tests (D99): Linux CI runs them concurrently and fast. Exec tests
  build the IR by hand (`crates/planrun-exec/tests/support/ir.rs`, D2); tests that need a
  parsed plan live in planrun-cli.
- Shell tests (`crates/planrun-exec/tests/shell.rs`) skip a missing shell with a message;
  `PLANRUN_REQUIRE_SHELLS=1` makes it a failure, and every plan's verification sets it (D63).
- Runner tests (`crates/planrun-exec/tests/runner.rs`, `resume.rs`) drive the runner with a
  scripted `Ui` and crash it from the journal's observer; the binary's end-to-end runs are
  `crates/planrun-cli/tests/run.rs`, behind the `e2e` feature (D82).
- Table tests (classifier, matcher) keep their rows on one line each under `#[rustfmt::skip]`.

## Docs stay in step

- A changed decision: a new `D<n>` in docs/decisions.md that supersedes the old one.
- A changed spec schema: `spec.rs`, docs/extending.md §2 and `formats/*.toml` together (the
  `spec_files` test checks the files).
- A new recognizer kind: docs/extending.md §3.
- A new format: docs/plan-grammar.md.

## Working with Rens

- Workflow: brainstorm → design spec → implementation plan (`docs/plans/`, assay format, see
  `docs/plans/README.md`) → execution. Propose before making non-trivial edits; stop after writing
  a plan.
- Direct, technically precise; no flattery. Put review text and anything meant to be pasted in
  code blocks.
- Rens works on Windows with PowerShell 7. Commands in plans are PowerShell 7.
- Rulings relayed from a review seat (another Claude session with less context) are checked
  against the code and the plans before acting. Where one rests on a wrong premise, keep the
  correct position and state the evidence (file, task, what the plan says) in the plan's
  stated decisions or the reply, so a further review can settle it.
- One commit per task, message `P<N>-T<n>: <title>`. Don't push.
- When a phase is done, write a handover for the next session:
  `docs/handovers/YYYY-MM-DD-p<N>-to-p<N+1>.md` (state, what the phase built, open items, notes
  for the next phase, how plans are verified). A new session starts from the latest one.
  
````

File `docs/architecture.md` (exact diff; save the block as `$env:TEMP\p10-t5-docs-architecture-md.patch`, outside the repository, then apply it):

```diff
diff --git a/docs/architecture.md b/docs/architecture.md
index 8fd96ab..e5b4787 100644
--- a/docs/architecture.md
+++ b/docs/architecture.md
@@ -368,10 +368,20 @@ per shell that recurses into subexpressions, script blocks, command substitution
 expanding here-strings and heredocs. What it cannot take apart with confidence, and every
 command its tables do not know, is **Destructive**.
 
+DevReady's functions are not in those tables (D100): `devready::for_plan` reads
+`devready-effects.json` from the DevReady module pwsh would load (one probe per process, only
+for a plan with a pwsh script; `PLANRUN_DEVREADY_EFFECTS` pins a file, or none when empty), and
+`DefaultClassifier::new` carries it. A call's class follows DevReady's six rules: its preview
+switch makes it Read, its apply switch its `effects` class, neither of them Destructive (it
+would prompt). The file is consulted last, after every command planrun names (the tables
+above and the Destructive-on-purpose list), so it only classes names planrun does not know.
+Without a usable file every DevReady call is unknown. The dry run, `run`, `resume` and the TUI
+name the source; the journal's `run` record keeps it.
+
 | Class | Examples |
 |---|---|
-| Read | `git status`, `diff`, `log`, `show`, `branch` (listing), `rev-parse`; `rg`; `Get-Content`, `Get-ChildItem`, `Select-String`, `Test-Path`, `Sort-Object`, `ConvertFrom-Json`, `Set-Location`; bash `cat`, `ls`, `head`, `grep`, `echo`, `test`; `replace … -DryRun`; DevReady functions whose agent mode is `safe` |
-| Build | `cargo build`/`test`/`check`/`clippy`/`fmt --check`/`doc`; `dotnet build`/`test`/`restore`; `npm ci`/`test`/`run`; `go build`/`test`/`vet`; DevReady `test` |
+| Read | `git status`, `diff`, `log`, `show`, `branch` (listing), `rev-parse`; `rg`; `Get-Content`, `Get-ChildItem`, `Select-String`, `Test-Path`, `Sort-Object`, `ConvertFrom-Json`, `Set-Location`; bash `cat`, `ls`, `head`, `grep`, `echo`, `test`; `replace … -DryRun`; DevReady functions whose effects are `read`, and any with its preview switch |
+| Build | `cargo build`/`test`/`check`/`clippy`/`fmt --check`/`doc`; `dotnet build`/`test`/`restore`; `npm ci`/`test`/`run`; `go build`/`test`/`vet`; DevReady `test`, `testfailed` |
 | Modify | `git add`, `commit`, `apply`, `rm`, `mv`, `switch`, `checkout -b`, `stash`, `reset` (soft, mixed); `cargo fmt`, `fix`, `add`; `npm install`; `dotnet format`; `go mod tidy`; `New-Item`, `Set-Content`, `Add-Content`, `Copy-Item`, `Move-Item`, `Remove-Item` (no `-Recurse`); `mkdir`, `cp`, `mv`, `rm` (no `-r`), `sed -i`; `replace … -All`; a redirection to a relative path |
 | Destructive | `Remove-Item -Recurse`, `rm -r`; `git push`, `fetch`, `pull`, `reset --hard`, `clean`, `restore`, `checkout <name>` or `--`, `switch -f`, `branch -D`, `stash drop`; `git -c` with any key but `color.*`, `advice.*`, `core.quotepath`, `user.name`, `user.email`; `cargo run`/`install`, `dotnet run`, `npx`; `iex`, `Start-Process`, `Invoke-WebRequest`, `curl`; `pwsh -File`, `bash -c`, `cmd /c`, `source`, `eval`; a static or instance .NET call outside a short pure list; a redirection outside the repository; anything unknown |
 
```

File `docs/decisions.md` (exact diff; save the block as `$env:TEMP\p10-t5-docs-decisions-md.patch`, outside the repository, then apply it):

```diff
diff --git a/docs/decisions.md b/docs/decisions.md
index 8aaa9b8..ed16066 100644
--- a/docs/decisions.md
+++ b/docs/decisions.md
@@ -877,7 +877,8 @@ per format. The tables are Rust constants in `crates/planrun-exec/src/policy/hea
 - The local plans' scripts are classified by an ignored test in planrun-cli
   (`local_classes`), whose output stays in the terminal (D16).
 
-Amended by D72 (sed; xtask and repository scripts stay Destructive).
+Amended by D72 (sed; xtask and repository scripts stay Destructive) and D100 (DevReady
+classes from the installed module).
 
 ## D69 `--auto`, and what P4 decides for P5
 
@@ -1560,3 +1561,53 @@ Amends D63.
   sets `XDG_CACHE_HOME` to a directory of the copy, so each test's sessions have their own
   pwsh cache. The Linux CI failures of the run lock (a forked child sharing an `flock`), the
   snapshots (background `git maintenance`) and pwsh were all state shared outside a fixture.
+
+## D100 DevReady classes come from the installed module
+
+Amends D68 (the DevReady bullet) and spec §10 of DevReady's effects contract. planrun keeps no
+DevReady table: it reads `devready-effects.json` from the DevReady module the plan's calls load,
+so a DevReady release needs no step in planrun.
+
+- **Lookup, once per process, only when the plan has a pwsh script.** `PLANRUN_DEVREADY_EFFECTS`
+  set: empty means none, a path is that file. Otherwise one block in a pwsh session (the program
+  `shell::locate` found, `-NoProfile`, a 10 s timeout with the D64 tree kill) prints the
+  `ModuleBase` of `Get-Module -ListAvailable DevReady | Select-Object -First 1`. pwsh resolves a
+  module name by the first `PSModulePath` folder that holds it, not by the highest version
+  (tested in pwsh 7 and 5.1), so this is the module that autoload and `Import-Module DevReady`
+  load. pwsh adds the user's module folder itself, redirected Documents included, so planrun
+  needs no known-folder call (D64 stays the only unsafe code). That module's file is used, or
+  nothing is: another copy's file would describe a module that does not run.
+- **None found** (no pwsh, the probe timed out, no module, no file, unknown `schema`, invalid
+  file): no DevReady entries, so every DevReady call is an unknown command, Destructive. The
+  reason, an invalid file's path and error included, is the source line's `none (…)`. No
+  embedded fallback: without the module the calls cannot run.
+- **Resolution:** DevReady's six rules (its docs/design/effects.md). Switches match only as a bare
+  literal token equal to the full name, ignoring case; unlike pwsh parameters elsewhere (D68),
+  a prefix, `:value`, variable or splat does not match, so every mismatch errs towards
+  Destructive. Unknown fields in a schema-1 file are ignored.
+- **The built-in tables come first.** The file is consulted after the cmdlet, alias and tool
+  tables and after `PWSH_DESTRUCTIVE`, which names the pwsh commands that are Destructive on
+  purpose (`Invoke-Expression`, `Start-Process`, `Invoke-WebRequest`, `Invoke-RestMethod`,
+  `Invoke-Command`, `Add-Type`, `New-Object`, `Import-Module`, `curl`, `wget`, `npx`, `pwsh`,
+  `powershell`, `bash`, `cmd`, `wsl`). So it cannot loosen any command planrun names; it can only
+  class names planrun does not know. Names in the file are unique, an exact duplicate included.
+- **Visible:** the dry run, `run` and `resume` print `DevReady classes: <version> from <path>` or
+  `DevReady classes: none (<why>)`; the TUI shows the version in DRY RUN and the run's console.
+  `check` only parses, so it neither looks the classes up nor shows them. The journal's `run`
+  record keeps the source (`devready`, absent before P10 and for plans without a pwsh script);
+  a resume whose source differs says `DevReady classes changed since the run started`.
+- **Known limit:** a plan that imports the repository's own module (DevReady's plans run
+  `Import-Module ./module/DevReady/DevReady.psd1`) runs that copy while planrun classifies with
+  the installed contract; during a release they can differ by one version: a new function is
+  unknown (Destructive), but a contract tightened in the repository is still classed by the
+  installed, looser one until `devready update`.
+- **Tests never read the machine's module:** unit tests build the table from
+  `tests/fixtures/devready-effects.json` (synthetic); `Fixture::env` sets
+  `PLANRUN_DEVREADY_EFFECTS` for the binary, the sessions and the TUI; the probe's shell test
+  prepends a fake module folder to `PSModulePath`. An ignored local test parses DevReady's
+  generated file from the sibling clone, to catch drift between the two repositories.
+- Gone: `DEVREADY_SAFE`, `DEVREADY_DESTRUCTIVE`, `DEVREADY_VERSION`, the `replace` and
+  `test`/`testfailed` special cases. `brief { … }` needs none: its block is classified like any
+  script block.
+- Behaviour change against the 1.19.1 table: `depsclean -DryRun`, `dprune -DryRun`,
+  `gprune -DryRun`, `jqpath` and `sha256` are Read.
```

**Step 2 — verify**

Targeted: no live file names the old DevReady table or its version:

```powershell
$files = @(Get-ChildItem crates -Recurse -File -Include *.rs, *.snap) + @(Get-Item CLAUDE.md, README.md, docs/architecture.md)
$hits = @($files | Select-String -Pattern '1\.19\.1|DEVREADY_(SAFE|DESTRUCTIVE|VERSION)|agent mode is .safe.')
"stale references: $($hits.Count)"
$hits | ForEach-Object { "$($_.Path):$($_.LineNumber): $($_.Line)" }
```

Expected (exit code 0; summary lines):

```text
stale references: 0
```

Gate:

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; cargo fmt --check; if ($LASTEXITCODE -eq 0) { cargo clippy --all-targets -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo clippy -p planrun-cli --all-targets --features e2e -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo test }; if ($LASTEXITCODE -eq 0) { cargo test -p planrun-cli --features e2e --test run }; $gate = $LASTEXITCODE; "gate exit code: $gate"
```

Expected (exit code 0; summary lines):

```text
gate exit code: 0
```

**Step 3 — commit**

Only the task's paths are staged, only when the gate's exit code above was 0, and only when every staged file is the verified one:

```powershell
if ($gate -eq 0) {
  git add -- CLAUDE.md docs/architecture.md docs/decisions.md
  $verified = [ordered]@{
      'CLAUDE.md' = 'c524edddc87366a5fb94d0cece9c45b2cfb2e0c7'
      'docs/architecture.md' = 'e5b4787d94b8a19cfb0141d9b20d03f3a8914d95'
      'docs/decisions.md' = 'ed16066911df697f965a45c925e4f3494bed1950'
  }
  $differ = @($verified.Keys | Where-Object { (git rev-parse ":$_") -ne $verified[$_] })
  if ($differ.Count -eq 0) { git commit -m "P10-T5: D100 and the docs" }
  else { "staged files differ from the verified tree: $($differ -join ', ')" }
} else { "the gate failed (exit code $gate): fix the task before committing" }
git status --porcelain
```

Expected: the commit, then no output from `git status --porcelain`. A line naming files instead of the commit means those files differ from the verified tree.

## After execution

Each step is a manual step for Rens; none is run by planrun.

1. By hand: the parity check's second half. With `PLANRUN_DEVREADY_EFFECTS` unset, run `cargo test -p planrun-cli --test local_classes -- --ignored --nocapture` again and compare it with the output from before P10-T1, in the terminal (D16). Its first line names the installed module. Loosenings other than the five regression calls are findings: a script may only leave Destructive where its only Destructive commands were `depsclean -DryRun`, `dprune -DryRun`, `gprune -DryRun`, `jqpath` or `sha256`. Tightenings are expected and are listed, not flagged: a stricter `effects` class than the old `safe` (Read) entry, or a prefix or `:value` switch (`-dry`, `-All:$true`) that the old `replace` case matched and the contract's rule does not. Reason texts changed wording (stated decisions 12 and 15).
2. By hand: `cargo test -p planrun-exec --test local_devready_effects -- --ignored --nocapture`, which parses the generated file in `../DevReady` (more than 50 functions).
3. By hand: `planrun run <a plan with pwsh scripts> --dry-run` in a repository on this machine shows `DevReady classes: <installed version> from <module folder>\devready-effects.json`; with `$env:PLANRUN_DEVREADY_EFFECTS = ''` it shows `none (disabled by PLANRUN_DEVREADY_EFFECTS)`.
4. Claude writes the P10 handover (CLAUDE.md, "When a phase is done"), with the backlog's two entries (`docs/roadmap.md`, Backlog) as candidates and the stated decisions 5, 8 and 9.
