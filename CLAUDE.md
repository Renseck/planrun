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
                       patch, check, diagnostic; marker (P12: a generated plan's first line);
                       write/ (P12: the assay writer, from_ir, normalize)
crates/planrun-exec    IR → effects: git, workspace, eol, tree, handler, transaction,
                       preflight, finding (P3); shell/ (sessions, kill.rs: the only unsafe
                       code), expect, policy/ (classifier, decisions; devready: DevReady's
                       classes, P10) (P4); journal, lock,
                       done, ui, runner/ (tasks, scripts, sessions, gate, resume) (P5);
                       lock.live, runner/preview (P6b); discover (P7: format specs, plan
                       globs, plan names); devready (P10: the probe for DevReady's
                       effects file); repo_file (P11: Rens' DevReady repo file, its key
                       and name; policy/repo: its classes, D101); scratch (P12: the scratch
                       area, D107)
crates/planrun-generate  planrun generate (P12, D105): prose, history, build (the draft),
                       run (the one run, recording, round trip), since, verdict; limit
                       (P14: Windows' path limit, D113); kept (P16: a failing script's
                       output, D118); preflight (P17: what would stop the run, D119);
                       ledger (P17: tasks that passed in earlier runs, D122); encode
                       (P17: planrun's derived step for control bytes and binary, D123)
crates/planrun-claude  the Claude Code hooks, kit runtime B (P13, D109): input, log, lock,
                       state, rules (claude-plugin/rules.json, compiled in), session,
                       pre_edit (the plan guard, D111), command_rules, capability; the
                       `conformance` test feature
crates/planrun-cli     the `planrun` binary: check, show (view, render), run (dry_run, run,
                       ui: line prompts), resume, status, update (P6a, D83), tui, list (P7);
                       generate, scratch, capabilities (P12, D105, D107, D108);
                       claude (hook, context), plugin (the generator), agent (D112),
                       marketplace (the update's re-pin) (P13, D109); the `e2e` test
                       feature (e2e.rs)
crates/planrun-tui     the TUI (P6c, docs/tui-design.md): app, driver, terminal, jobs,
                       worker (the runner's thread and its Ui); views plans, inspect, run,
                       dock, history, preview, palette, help; theme, glyph, draw, chrome,
                       tree, diff, ansi (P18: output's escapes, D124), grid (snapshots);
                       README.md: the manual check list
formats/*.toml         built-in plan formats (embedded): assay, superpowers, before-after; the
                       file name is the format id
claude-plugin/         the planrun plugin (D109): rules.json (the source), skills planrun and
                       planrun-generate; plugin.json, hooks.json and the planrun skill's
                       command list are generated (`planrun claude plugin`)
.claude-plugin/        the marketplace (one plugin); claude-integration.json: the kit's
                       declaration; claude-kit/: integration-kit 1.4.0, vendored, never edited
docs/                  architecture, plan-grammar, extending, decisions, roadmap,
                       tui-design, plans/, handovers/ (one per finished phase)
tests/corpus/          synthetic/ (one plan per format), invalid/ (one error each), local/ (private)
tests/fixtures/greeter the repo the synthetic assay plan applies to
tests/support          fixture.rs: a temporary git copy of the greeter fixture, included
                       with #[path] by the exec and cli tests
tests/claude           command-rules/ (the rules' labelled evidence, Export-Evidence.ps1),
                       eval/ (the kit's headless evals: scenarios.json, the sandbox)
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
6. **Paths in actions are `RepoPath`** (D7). Outside the repository planrun writes only
   `.git/planrun/`, the OS temp directory and the scratch area, which only `planrun generate` and
   `planrun scratch new` write (D106, D107). The working tree gets only what the plan writes, and
   the plan file `planrun generate -o` writes after its round trip passed. The hooks write their
   log (`~/.planrun/claude-hooks.log`) and per-session state under the OS temp directory (D109).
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
cargo test -p planrun-cli --features e2e --test run --test generate   # the end-to-end runs (D82)
cargo clippy -p planrun-cli --all-targets --features conformance -- -D warnings
cargo test -p planrun-cli --features conformance --test claude_conformance   # the kit's hook cases (D109)
cargo run -p planrun-cli -- claude plugin    # regenerate the plugin's files after a rules or command change
cargo run -p planrun-cli -- check tests/corpus/synthetic/assay-style.md
```

The gate for every task is fmt, clippy (warnings are errors) and test, each also with the `e2e`
and `conformance` features of planrun-cli (D82, D109).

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
  with an environment that keeps the user's git configuration out, DevReady's effects file
  and repo files out (`PLANRUN_DEVREADY_EFFECTS`, `DEVREADY_REPOS_DIR`), a scratch area of
  its own (`PLANRUN_SCRATCH_DIR`), and Claude Code's `CLAUDECODE` blanked (D110). A test keeps
  its state in its fixture (git config, the shells' `XDG_CACHE_HOME`), never in the runner's
  home or in state shared with parallel tests (D99): Linux CI runs them concurrently and fast.
  The hook tests point `PLANRUN_HOOK_LOG` and `PLANRUN_HOOK_STATE_DIR` at a folder of their own.
  Exec tests build the IR by hand (`crates/planrun-exec/tests/support/ir.rs`, D2); tests that
  need a parsed plan live in planrun-cli.
- Shell tests (`crates/planrun-exec/tests/shell.rs`) skip a missing shell with a message;
  `PLANRUN_REQUIRE_SHELLS=1` makes it a failure, and every plan's verification sets it (D63).
- Runner tests (`crates/planrun-exec/tests/runner.rs`, `resume.rs`) drive the runner with a
  scripted `Ui` and crash it from the journal's observer; the binary's end-to-end runs are
  `crates/planrun-cli/tests/run.rs`, behind the `e2e` feature (D82).
- Table tests (classifier, matcher) keep their rows on one line each under `#[rustfmt::skip]`.
- `tests/fixtures/devready-repo-vectors.json` is DevReady's `docs/design/repo-vectors.json`,
  vendored (D101): never edit it; copy DevReady's over it and update `VECTORS_SHA256` in
  `crates/planrun-exec/src/repo_file_tests.rs`. Without a sibling `../DevReady` that has the file,
  the drift test prints `SKIPPED:`.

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
  
