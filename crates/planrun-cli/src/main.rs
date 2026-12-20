//! The `planrun` binary (docs/architecture.md §7).

#![forbid(unsafe_code)]

mod agent;
mod capabilities;
mod claude;
mod dry_run;
#[cfg(feature = "e2e")]
mod e2e;
mod generate;
mod list;
mod marketplace;
mod plugin;
mod render;
mod run;
mod scratch;
mod ui;
mod update;
mod view;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use clap::{Parser, Subcommand};
use planrun_exec::discover::{self, Discovery};
use planrun_exec::policy::DefaultClassifier;
use planrun_exec::preflight;
use planrun_exec::shell::SessionConfig;
use planrun_exec::workspace::Workspace;
use planrun_exec::{devready, repo_file};
use planrun_parse::{Diagnostics, ParseOptions, Parsed, Registry, marker, parse_plan_with, source};

use crate::view::{Detail, Viewer};

/// Executes structured implementation plans against a git repository, task by task.
#[derive(Debug, Parser)]
#[command(name = "planrun", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Parse and check a plan; print diagnostics and the coverage report. Writes nothing.
    #[command(after_help = "Agent: safe.")]
    Check {
        /// The plan file, or a name the discovered plans' file names contain (D97).
        plan: PathBuf,
        /// Force a format id instead of detecting one.
        #[arg(long)]
        format: Option<String>,
        /// Accept a `planrun generate --no-replay` draft instead of failing on it (D103).
        #[arg(long)]
        draft: bool,
        /// The prose file a generated plan was made from: warn when it changed since (D103).
        #[arg(long)]
        prose: Option<PathBuf>,
    },
    /// Print the typed plan, or one task (`P1-T2`) or step (`P1-T2/1`, `P1-T2/intro`).
    #[command(after_help = "Agent: safe.")]
    Show {
        /// The plan file, or a name the discovered plans' file names contain (D97).
        plan: PathBuf,
        /// A task or task/step.
        target: Option<String>,
        /// Force a format id.
        #[arg(long)]
        format: Option<String>,
    },
    /// Execute a plan in the git repository of the current directory, task by task.
    #[command(
        after_help = "Agent: dry-run-only. Only with --dry-run: plans are executed by Rens (D110)."
    )]
    Run {
        /// The plan file, or a name the discovered plans' file names contain (D97).
        plan: PathBuf,
        /// Parse, check and validate against a virtual tree; change nothing, run nothing.
        #[arg(long)]
        dry_run: bool,
        /// Force a format id.
        #[arg(long)]
        format: Option<String>,
        /// Script classes that run without asking: read, build, modify (D69).
        #[arg(long)]
        auto: Option<String>,
        /// Run the verifications that expect to fail (D67).
        #[arg(long)]
        run_expected_failures: bool,
        /// The first task to run.
        #[arg(long)]
        from: Option<String>,
        /// The last task to run.
        #[arg(long)]
        to: Option<String>,
        /// Give up the plan's unfinished run; its journal is kept under another name.
        #[arg(long)]
        restart: bool,
        /// Run a `planrun generate --no-replay` draft, whose steps never ran (D103).
        #[arg(long)]
        unverified: bool,
    },
    /// Go on with the plan's interrupted or stopped run (D14).
    #[command(after_help = "Agent: interactive. Plans are executed by Rens (D110).")]
    Resume {
        /// The plan file, or a name the discovered plans' file names contain (D97).
        plan: PathBuf,
        /// Force a format id.
        #[arg(long)]
        format: Option<String>,
        /// Script classes that run without asking; the journaled run's when not given.
        #[arg(long)]
        auto: Option<String>,
        /// Run the verifications that expect to fail.
        #[arg(long)]
        run_expected_failures: bool,
        /// The first task (the journaled run's when not given).
        #[arg(long)]
        from: Option<String>,
        /// The last task (the journaled run's when not given).
        #[arg(long)]
        to: Option<String>,
        /// Resume a `planrun generate --no-replay` draft, whose steps never ran (D103).
        #[arg(long)]
        unverified: bool,
    },
    /// What the plan's journal says: the tasks done, the one interrupted. Changes nothing.
    #[command(after_help = "Agent: safe.")]
    Status {
        /// The plan file, or a name the discovered plans' file names contain (D97).
        plan: PathBuf,
        /// Force a format id.
        #[arg(long)]
        format: Option<String>,
    },
    /// The plan files of the current directory's repository, with their formats and journals
    /// (D96, D97). Changes nothing.
    #[command(after_help = "Agent: safe.")]
    List,
    /// The TUI over the repository of the current directory (docs/tui-design.md, D84–D94).
    #[command(after_help = "Agent: interactive.")]
    Tui {
        /// A directory of plan files (its `*.md` files, D94); the discovered plans when not
        /// given (D97).
        plans_dir: Option<PathBuf>,
    },
    /// Write a plan from a scratch's verified commits and its prose file, run it once in a
    /// worktree at the base, and prove it reads back as what ran (D105).
    #[command(
        after_help = "Agent: safe. Writes the -o plan into the working tree and the scratch area (D106), and runs the scratch's tasks under --auto read,build,modify (D105)."
    )]
    Generate {
        /// `<base>..<head>`: revisions of the scratch clone; one commit per task.
        range: String,
        /// The plan stem the scratch was made for (`planrun scratch new <stem>`).
        #[arg(long)]
        scratch: String,
        /// Where the plan goes.
        #[arg(short = 'o', long = "output")]
        output: PathBuf,
        /// The previous plan: its unchanged leading tasks are not run again.
        #[arg(long)]
        since: Option<PathBuf>,
        /// Go on with the interrupted run of the same draft.
        #[arg(long)]
        resume: bool,
        /// Write a draft without running it (`verified=no`).
        #[arg(long)]
        no_replay: bool,
        /// Keep the run folder when the run fails, for `--resume` (D114); removed otherwise.
        #[arg(long)]
        keep_run: bool,
        /// Reuse no task from the scratch's ledger of earlier runs (D122); the run still
        /// records into it.
        #[arg(long)]
        fresh: bool,
        /// Print the verdict as one line of JSON.
        #[arg(long)]
        json: bool,
    },
    /// The scratch area that `planrun generate` reads from (D107): a clone per plan, outside the
    /// repository.
    Scratch {
        /// What to do.
        #[command(subcommand)]
        action: ScratchAction,
    },
    /// What this planrun can do, as JSON; `--write` puts it beside the executable, where the
    /// integration-kit's plan-gate reads it (D108).
    #[command(after_help = "Agent: dry-run-only. Printing is the preview; --write is Rens'.")]
    Capabilities {
        /// Write `planrun-capabilities.json` beside the executable instead of printing it.
        #[arg(long)]
        write: bool,
    },
    /// The Claude Code hooks of planrun's plugin (D109): `hook <hook> [arg]`, `context`.
    #[command(hide = true)]
    Claude {
        /// What to do.
        #[command(subcommand)]
        action: ClaudeAction,
    },
    /// Install the latest GitHub release over this executable when it is newer (D83).
    #[command(after_help = "Agent: interactive.")]
    Update {
        /// Report whether a newer release exists; change nothing.
        #[arg(long)]
        check: bool,
    },
}

/// `planrun claude` (D109), hidden: Claude Code's plugin calls it.
#[derive(Debug, Subcommand)]
enum ClaudeAction {
    /// Answer one hook (kit runtime B): the payload on stdin, one JSON object or nothing on
    /// stdout, always exit 0. `main` runs it before clap, so any argument is accepted.
    Hook {
        /// The hook name, its argument, and anything a newer plugin passes.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Print the SessionStart lines.
    Context,
    /// Write the plugin's generated files (plugin.json, hooks.json, the planrun skill's command
    /// list) from this binary; `--check` only reports stale ones (exit 1).
    Plugin {
        /// Report stale files; write nothing.
        #[arg(long)]
        check: bool,
    },
}

/// `planrun scratch` (D107).
#[derive(Debug, Subcommand)]
enum ScratchAction {
    /// Clone the current directory's repository into the scratch area for a plan; writes
    /// nothing into the repository.
    #[command(after_help = "Agent: safe. Writes only the scratch area (D107).")]
    New {
        /// The plan stem (the plan's file name without `.md`).
        plan: String,
        /// The commit the clone starts at.
        #[arg(long, default_value = "HEAD")]
        base: String,
    },
    /// Every scratch: its plan, state, size, base and origin. Changes nothing.
    #[command(after_help = "Agent: safe.")]
    List,
    /// Remove scratches, build caches included: a preview unless `--apply`; nothing is selected
    /// without a filter.
    #[command(after_help = "Agent: dry-run-only. Only without --apply.")]
    Prune {
        /// Only this plan stem.
        #[arg(long)]
        plan: Option<String>,
        /// Only scratches whose plan's journal holds a completed run.
        #[arg(long)]
        executed: bool,
        /// Only scratches made more than this many days ago.
        #[arg(long)]
        older_than: Option<u64>,
        /// Remove them; without it, only list them.
        #[arg(long)]
        apply: bool,
    },
}

/// Exit codes: 0 fine, 1 the plan has errors or the run stopped, 2 a usage or I/O problem.
pub(crate) const OK: u8 = 0;
pub(crate) const PLAN_ERRORS: u8 = 1;
pub(crate) const USAGE: u8 = 2;

fn main() -> ExitCode {
    let started = Instant::now();
    let raw: Vec<OsString> = std::env::args_os().skip(1).collect();
    if let Some(args) = claude::hook_args(&raw) {
        return claude::hook(&args, started);
    }
    update::cleanup_beside_current_exe();
    let cli = Cli::parse();
    let mut out = String::new();
    let code = match &cli.command {
        Command::Check {
            plan,
            format,
            draft,
            prose,
        } => check(
            plan,
            format.as_deref(),
            ParseOptions { draft: *draft },
            prose.as_deref(),
            &mut out,
        ),
        Command::Show {
            plan,
            target,
            format,
        } => show(plan, target.as_deref(), format.as_deref(), &mut out),
        Command::Run {
            plan,
            dry_run: true,
            format,
            ..
        } => run_dry(plan, format.as_deref(), &mut out),
        Command::Run {
            plan,
            format,
            auto,
            run_expected_failures,
            from,
            to,
            restart,
            unverified,
            ..
        } => {
            if let Some(code) = run::refused_under_claude_code(run::Executes::Run, plan, &mut out) {
                return finish(code, &out);
            }
            let opts = run::Options {
                auto: auto.clone(),
                run_expected_failures: *run_expected_failures,
                from: from.clone(),
                to: to.clone(),
                restart: *restart,
            };
            let parse = ParseOptions { draft: *unverified };
            with_plan(plan, format.as_deref(), parse, &mut out, |file, p, out| {
                run::run(file, p, &opts, out)
            })
        }
        Command::Resume {
            plan,
            format,
            auto,
            run_expected_failures,
            from,
            to,
            unverified,
        } => {
            if let Some(code) =
                run::refused_under_claude_code(run::Executes::Resume, plan, &mut out)
            {
                return finish(code, &out);
            }
            let opts = run::Options {
                auto: auto.clone(),
                run_expected_failures: *run_expected_failures,
                from: from.clone(),
                to: to.clone(),
                restart: false,
            };
            let parse = ParseOptions { draft: *unverified };
            with_plan(plan, format.as_deref(), parse, &mut out, |file, p, out| {
                run::resume(file, p, &opts, out)
            })
        }
        Command::Status { plan, format } => {
            // A draft's journal is read like any other: status changes nothing.
            let parse = ParseOptions { draft: true };
            with_plan(plan, format.as_deref(), parse, &mut out, |file, p, out| {
                run::status(file, p, out)
            })
        }
        Command::List => match setup(&mut out) {
            Ok(setup) => list::list(&setup, &mut out),
            Err(code) => code,
        },
        Command::Update { check } => update::run(*check, &mut out),
        Command::Capabilities { write } => capabilities::run(*write, &mut out),
        Command::Generate {
            range,
            scratch,
            output,
            since,
            resume,
            no_replay,
            keep_run,
            fresh,
            json,
        } => generate::generate(
            &generate::Args {
                range: range.clone(),
                scratch: scratch.clone(),
                output: output.clone(),
                since: since.clone(),
                resume: *resume,
                no_replay: *no_replay,
                keep_run: *keep_run,
                fresh: *fresh,
                json: *json,
            },
            &mut out,
        ),
        Command::Scratch { action } => match action {
            ScratchAction::New { plan, base } => scratch::new(plan, base, &mut out),
            ScratchAction::List => scratch::list(&mut out),
            ScratchAction::Prune {
                plan,
                executed,
                older_than,
                apply,
            } => {
                let selection = planrun_exec::scratch::Selection {
                    plan: plan.clone(),
                    executed: *executed,
                    older_than_days: *older_than,
                };
                scratch::prune(&selection, *apply, &mut out)
            }
        },
        Command::Tui { plans_dir } => tui(plans_dir.clone(), &mut out),
        Command::Claude { action } => match action {
            ClaudeAction::Hook { args } => {
                let mut raw: Vec<OsString> = vec!["claude".into(), "hook".into()];
                raw.extend(args.iter().map(OsString::from));
                let parsed = claude::hook_args(&raw);
                return parsed.map_or(ExitCode::SUCCESS, |a| claude::hook(&a, started));
            }
            ClaudeAction::Context => claude::context(started, &mut out),
            ClaudeAction::Plugin { check } => plugin::run(*check, &mut out),
        },
    };
    finish(code, &out)
}

/// Prints the collected output, to stdout on success and to stderr otherwise, and exits.
fn finish(code: u8, out: &str) -> ExitCode {
    if code == OK {
        print!("{out}");
    } else {
        eprint!("{out}");
    }
    ExitCode::from(code)
}

/// `planrun tui`: exit 0 when it quits, 2 when it cannot start (no terminal, no repository).
fn tui(plans_dir: Option<PathBuf>, out: &mut String) -> u8 {
    let dir = match std::env::current_dir() {
        Ok(dir) => dir,
        Err(e) => {
            out.push_str(&format!("planrun: the current directory: {e}\n"));
            return USAGE;
        }
    };
    let host = planrun_tui::Host {
        dir,
        plans: plans_dir,
        version: env!("CARGO_PKG_VERSION").to_owned(),
        update: Some(Box::new(update::state)),
    };
    match planrun_tui::run(host) {
        Ok(()) => OK,
        Err(e) => {
            out.push_str(&format!("planrun: {e}\n"));
            USAGE
        }
    }
}

/// Loads the plan and hands it to `f`; a plan that does not parse runs nothing (D3).
fn with_plan(
    path: &Path,
    format: Option<&str>,
    options: ParseOptions,
    out: &mut String,
    f: impl FnOnce(&Path, &planrun_model::Plan, &mut String) -> u8,
) -> u8 {
    match load_with(path, format, options, out) {
        Loaded::Parsed(parsed, _, file) => f(&file, &parsed.plan, out),
        Loaded::Failed(code) => code,
    }
}

/// A plan read and parsed, with its format's description (D95) and the file it was read from
/// (D97), or the exit code when it was not.
enum Loaded {
    Parsed(Box<Parsed>, String, PathBuf),
    Failed(u8),
}

/// What discovery found from the current directory (D96), and the registry built from it.
pub(crate) struct Setup {
    /// What discovery found.
    pub(crate) discovery: Discovery,
    /// The built-in formats with the discovered ones on top (D95).
    pub(crate) registry: Registry,
}

/// Discovers from the current directory and layers the formats found over the built-ins; a
/// problem is a usage problem (exit code 2).
pub(crate) fn setup(out: &mut String) -> Result<Setup, u8> {
    let here = match std::env::current_dir() {
        Ok(dir) => dir,
        Err(e) => {
            out.push_str(&format!("planrun: the current directory: {e}\n"));
            return Err(USAGE);
        }
    };
    let discovery = match Discovery::open(&here, discover::user_dir().as_deref()) {
        Ok(discovery) => discovery,
        Err(e) => {
            out.push_str(&format!("planrun: error[{}]: {e}\n", e.code()));
            return Err(USAGE);
        }
    };
    let layers = discovery
        .formats()
        .iter()
        .map(|s| (s.id.as_str(), s.text.as_str(), &s.source));
    match Registry::with_layers(layers) {
        Ok(registry) => Ok(Setup {
            discovery,
            registry,
        }),
        Err(e) => {
            out.push_str(&format!("planrun: the formats: {e}\n"));
            Err(USAGE)
        }
    }
}

fn load(path: &Path, format: Option<&str>, out: &mut String) -> Loaded {
    load_with(path, format, ParseOptions::default(), out)
}

fn load_with(path: &Path, format: Option<&str>, options: ParseOptions, out: &mut String) -> Loaded {
    let setup = match setup(out) {
        Ok(setup) => setup,
        Err(code) => return Loaded::Failed(code),
    };
    let resolved = match setup.discovery.resolve(path, &[]) {
        Ok(resolved) => resolved,
        Err(e) => {
            out.push_str(&format!("planrun: error[{}]: {e}\n", e.code()));
            return Loaded::Failed(USAGE);
        }
    };
    if resolved.by_name {
        eprintln!("planrun: `{}` is {}", path.display(), resolved.shown);
    }
    let name = resolved.shown.clone();
    let bytes = match std::fs::read(&resolved.path) {
        Ok(bytes) => bytes,
        Err(e) => {
            out.push_str(&format!("planrun: {name}: {e}\n"));
            return Loaded::Failed(USAGE);
        }
    };
    match parse_plan_with(&setup.registry, &name, &bytes, format, options) {
        Ok(parsed) => {
            let id = parsed.plan.format.0.to_string();
            let label = setup
                .registry
                .origin(&id)
                .map_or_else(|| id.clone(), |o| o.describe(&id, setup.discovery.root()));
            Loaded::Parsed(Box::new(parsed), label, resolved.path)
        }
        Err(diagnostics) => {
            failed(&name, &bytes, &diagnostics, out);
            Loaded::Failed(PLAN_ERRORS)
        }
    }
}

/// Renders the diagnostics of a plan that did not parse, against its normalized text.
fn failed(name: &str, bytes: &[u8], diagnostics: &Diagnostics, out: &mut String) {
    let text = source::load(name, bytes)
        .map(|s| s.text().to_owned())
        .unwrap_or_default();
    render::diagnostics(name, &text, &diagnostics.0, out);
    let errors = diagnostics.error_codes().len();
    let plural = if errors == 1 { "" } else { "s" };
    out.push_str(&format!("planrun: {name}: {errors} error{plural}\n"));
}

fn check(
    path: &Path,
    format: Option<&str>,
    options: ParseOptions,
    prose: Option<&Path>,
    out: &mut String,
) -> u8 {
    let (parsed, label) = match load_with(path, format, options, out) {
        Loaded::Parsed(parsed, label, _) => (parsed, label),
        Loaded::Failed(code) => return code,
    };
    let plan = &parsed.plan;
    let name = plan.source.name.to_string();
    render::diagnostics(&name, plan.source.text(), &parsed.diagnostics.0, out);
    if let Some(prose) = prose
        && let Err(code) = prose_changed(plan, prose, out)
    {
        return code;
    }
    render::coverage(plan, &parsed.coverage, out);
    out.push_str(&format!(
        "planrun: {name}: ok ({label}, {} tasks)\n",
        plan.tasks.len()
    ));
    OK
}

/// `check --prose`: a warning when the prose file no longer hashes to the marker's `prose`
/// (D103); a usage error when it cannot be read or the plan has no marker.
fn prose_changed(plan: &planrun_model::Plan, prose: &Path, out: &mut String) -> Result<(), u8> {
    let Some(marker) = &plan.meta.generated else {
        out.push_str("planrun: --prose: this plan has no `planrun generate` marker\n");
        return Err(USAGE);
    };
    let bytes = std::fs::read(prose).map_err(|e| {
        out.push_str(&format!("planrun: {}: {e}\n", prose.display()));
        USAGE
    })?;
    if marker::sha256_hex(&bytes) != *marker.prose {
        out.push_str(&format!(
            "warning[prose-changed]: {} changed since this plan was generated from it\n",
            prose.display()
        ));
    }
    Ok(())
}

fn show(path: &Path, target: Option<&str>, format: Option<&str>, out: &mut String) -> u8 {
    let (parsed, label) = match load(path, format, out) {
        Loaded::Parsed(parsed, label, _) => (parsed, label),
        Loaded::Failed(code) => return code,
    };
    let viewer = Viewer::new(&parsed.plan);
    let Some(target) = target else {
        let mut whole = viewer.plan();
        whole.format = label;
        view::plan_text(&whole, out);
        return OK;
    };
    let (task_id, step) = match target.split_once('/') {
        Some((task, step)) => (task, Some(step)),
        None => (target, None),
    };
    let Some(task) = parsed.plan.tasks.iter().find(|t| &*t.id.raw == task_id) else {
        out.push_str(&format!("planrun: the plan has no task `{task_id}`\n"));
        return USAGE;
    };
    let Some(step) = step else {
        view::task_text(&viewer.task(task), Detail::Summary, out);
        return OK;
    };
    let found = task.steps.iter().find(|s| match s.number {
        Some(n) => n.to_string() == step,
        None => step == "intro",
    });
    let Some(found) = found else {
        out.push_str(&format!("planrun: task `{task_id}` has no step `{step}`\n"));
        return USAGE;
    };
    view::step_text(&viewer.step(found), Detail::Full, out);
    OK
}

/// `run --dry-run`: parse and check, then the dry run in the repository of the current
/// directory. Exit 0 when nothing would fail, 1 when something would, 2 when git or the
/// repository cannot be used.
fn run_dry(path: &Path, format: Option<&str>, out: &mut String) -> u8 {
    let parsed = match load(path, format, out) {
        Loaded::Parsed(parsed, ..) => parsed,
        Loaded::Failed(code) => return code,
    };
    let plan = &parsed.plan;
    let name = plan.source.name.to_string();
    render::diagnostics(&name, plan.source.text(), &parsed.diagnostics.0, out);
    let here = match std::env::current_dir() {
        Ok(dir) => dir,
        Err(e) => {
            out.push_str(&format!("planrun: the current directory: {e}\n"));
            return USAGE;
        }
    };
    let ws = match Workspace::open(&here, Vec::new()) {
        Ok(ws) => ws,
        Err(e) => {
            out.push_str(&format!("planrun: {e}\n"));
            return USAGE;
        }
    };
    let report = match preflight::dry_run(&ws, plan) {
        Ok(report) => report,
        Err(e) => {
            out.push_str(&format!("planrun: {e}\n"));
            return USAGE;
        }
    };
    let session = SessionConfig {
        root: ws.root().to_path_buf(),
        env: Vec::new(),
        timeout: None,
        temp: std::env::temp_dir(),
    };
    let classifier = DefaultClassifier::with_repo(
        devready::for_plan(plan, &session),
        repo_file::for_plan(plan, &session),
    );
    dry_run::report(plan, &report, &classifier, out);
    if report.has_errors() {
        let errors = report.findings().filter(|f| f.is_error()).count();
        out.push_str(&format!(
            "planrun: {name}: the dry run found {errors} error(s)\n"
        ));
        return PLAN_ERRORS;
    }
    out.push_str(&format!("planrun: {name}: dry run ok\n"));
    OK
}
