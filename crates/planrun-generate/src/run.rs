//! The flow of D105: draft, parse, one run in a worktree at the base, record, final plan, and the
//! two checks that tie the writer's and the reader's types together.
//!
//! | Step | From | To |
//! |---|---|---|
//! | build | commits and prose | `WritePlan` (draft) |
//! | write | `WritePlan` (draft) | draft text, in the run folder |
//! | parse | draft text | `Plan` (draft) — the draft check: `from_ir(Plan) == WritePlan` |
//! | run | `Plan` (draft) | `Plan` (recorded): summary lines and blob ids |
//! | from_ir | `Plan` (recorded) | `WritePlan` (final), plus the verification note |
//! | write, parse | `WritePlan` (final) | `Plan` (final) — the final check: `normalize` equal |

use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use planrun_exec::git::Git;
use planrun_exec::journal::{self, End, Journal, Record, Seam};
use planrun_exec::policy::{
    CommandClassifier, DefaultClassifier, DevReadyEffects, EffectsSource, Policy, PolicyClass,
    RepoClasses,
};
use planrun_exec::runner::resume::{Analysis, analyse};
use planrun_exec::runner::{RunConfig, Runner};
use planrun_exec::scratch::Scratch;
use planrun_exec::shell::{OutLine, SessionConfig};
use planrun_exec::ui::{Choice, Position, Question, QuestionKind, Reply, Ui};
use planrun_exec::workspace::Workspace;
use planrun_exec::{devready, lock, repo_file};
use planrun_model::{
    ActionKind, ChangeKind, Expectation, GeneratedMarker, ManifestPath, ObjectId, Plan, Shell,
    TextRef,
};
use planrun_parse::marker::sha256_hex;
use planrun_parse::write::{self, WritePlan};
use planrun_parse::{ParseOptions, Registry, parse_plan_with};
use regex::Regex;
use sha2::{Digest, Sha256};

use crate::GenerateError;
use crate::build::{self, Built, BuiltTask, Inputs};
use crate::history;
use crate::kept::{self, Failure};
use crate::limit;
use crate::preflight;
use crate::prose::{self, Prose};
use crate::since;
use crate::verdict::{TaskVerdict, Verdict};

/// What `planrun generate` was asked.
#[derive(Debug, Clone)]
pub struct Request {
    /// The scratch: its clone and its prose file.
    pub scratch: Scratch,
    /// The base revision, in the clone.
    pub base: String,
    /// The head revision, in the clone.
    pub head: String,
    /// Where the plan goes.
    pub output: PathBuf,
    /// The previous plan, whose unchanged leading tasks are reused (`--since`).
    pub since: Option<PathBuf>,
    /// Go on with the interrupted run of this draft (`--resume`).
    pub resume: bool,
    /// Run the plan; false writes a `verified=no` draft (`--no-replay`).
    pub replay: bool,
    /// Keep the run folder when the run fails (`--keep-run`, D114).
    pub keep_run: bool,
    /// Extra environment for git and the shells (tests: the fixture's).
    pub env: Vec<(OsString, OsString)>,
}

fn io(what: &Path) -> impl FnOnce(std::io::Error) -> GenerateError + '_ {
    move |e| GenerateError::Io(format!("{}: {e}", what.display()))
}

fn run_error(message: impl Into<String>) -> GenerateError {
    GenerateError::Run(message.into())
}

/// The plan's stem: its file name without `.md`.
fn stem(output: &Path) -> String {
    output
        .file_stem()
        .map_or_else(|| "plan".to_owned(), |s| s.to_string_lossy().into_owned())
}

/// What [`generate`] came to: the verdict or why not, and the files that keep a failing
/// script's full output (D118).
#[derive(Debug)]
pub struct Generated {
    /// The verdict, or why no plan was written.
    pub result: Result<Verdict, GenerateError>,
    /// The kept files, in the order they were written.
    pub kept: Vec<PathBuf>,
}

/// Writes the plan for `request`, or says why not. `status` gets progress lines. The run folder
/// goes when the run ends, whatever the verdict, unless the run failed and `keep_run` asks to
/// keep it; a folder that cannot be removed is a warning, never the run's failure (D114). A
/// script that fails the run leaves its full output in the scratch's `kept/` (D118).
pub fn generate(request: &Request, status: &mut dyn FnMut(&str)) -> Generated {
    let mut kept = Vec::new();
    let result = generate_once(request, status, &mut kept);
    let mut result = cleanup(request, result, status);
    if let Ok(verdict) = &mut result {
        verdict.kept = kept.iter().map(|p| p.display().to_string()).collect();
    }
    Generated { result, kept }
}

/// Removes the run folder after the run, or keeps a failed run's (D114).
fn cleanup(
    request: &Request,
    result: Result<Verdict, GenerateError>,
    status: &mut dyn FnMut(&str),
) -> Result<Verdict, GenerateError> {
    let run_dir = request.scratch.run_dir(&stem(&request.output));
    if !run_dir.exists() {
        return result;
    }
    if result.is_err() && request.keep_run {
        status(&format!(
            "planrun: kept the run folder {} (--keep-run); `generate --resume` goes on from it",
            run_dir.display()
        ));
        return result;
    }
    match remove_run(&request.scratch.clone_dir(), &run_dir, &request.env) {
        Ok(()) if result.is_err() => status(&format!(
            "planrun: removed the run folder {}; --keep-run keeps a failed run's folder for \
             --resume",
            run_dir.display()
        )),
        Ok(()) => {}
        Err(e) => status(&format!(
            "planrun: warning: the run folder {} was not removed ({e}); `planrun scratch prune` \
             removes it with the scratch",
            run_dir.display()
        )),
    }
    result
}

/// Removes the run's worktree through git, then the run folder (D114).
pub fn remove_run(
    clone: &Path,
    run_dir: &Path,
    env: &[(OsString, OsString)],
) -> Result<(), String> {
    let git = Git::new(clone, env.to_vec());
    let worktree = run_dir.join("wt");
    if worktree.exists() {
        let wt = worktree.to_string_lossy().into_owned();
        git.run(&["worktree", "remove", "--force", &wt], None, &[])
            .map_err(|e| e.to_string())?;
    }
    git.run(&["worktree", "prune"], None, &[])
        .map_err(|e| e.to_string())?;
    std::fs::remove_dir_all(run_dir).map_err(|e| e.to_string())
}

fn generate_once(
    request: &Request,
    status: &mut dyn FnMut(&str),
    kept: &mut Vec<PathBuf>,
) -> Result<Verdict, GenerateError> {
    let clone = request.scratch.clone_dir();
    let git = Git::new(&clone, request.env.clone());
    let base = history::resolve(&git, &request.base)?;
    let head = history::resolve(&git, &request.head)?;
    let prose_path = request.scratch.prose();
    let prose_bytes = std::fs::read(&prose_path).map_err(io(&prose_path))?;
    let prose_hash = sha256_hex(&prose_bytes);
    let prose = prose::parse(&String::from_utf8_lossy(&prose_bytes))?;
    let probe = session(&clone, &request.env);
    let effects = devready::installed(&probe);
    let built = build::build(&Inputs {
        git: &git,
        base: &base,
        head: &head,
        prose: &prose,
        prose_hash: &prose_hash,
        effects: &effects,
    })?;
    let stem = stem(&request.output);
    let run_dir = request.scratch.run_dir(&stem);
    let draft_path = run_dir.join(format!("{stem}.md"));
    let worktree = run_dir.join("wt");
    let draft_text = write::assay(&built.plan);
    let registry = Registry::with_builtins().map_err(|e| run_error(e.to_string()))?;
    let draft = parse(&registry, &draft_path, &draft_text)?;
    let back = write::from_ir(&draft, built.plan.marker.as_ref())
        .map_err(|e| GenerateError::RoundTrip(format!("the draft: {e}")))?;
    if back != built.plan {
        return Err(GenerateError::RoundTrip(
            "the draft does not read back as written: the writer and the parser disagree"
                .to_owned(),
        ));
    }
    if !request.replay {
        write_plan(&request.output, &draft_text)?;
        status(&format!(
            "planrun: a draft, not run: {}",
            request.output.display()
        ));
        return Ok(verdict(request, &built, &[], false, 0, None));
    }
    let classes = session(&clone, &request.env);
    let classifier = DefaultClassifier::with_repo(
        devready::for_plan(&draft, &classes),
        repo_file::for_plan(&draft, &classes),
    );
    let (skips, _) = skip_positions(&draft, &built);
    let stops = preflight::questions(&draft, &run_policy()?, &classifier, &skips);
    if !stops.is_empty() {
        return Err(GenerateError::NeedsQuestion(stops));
    }
    let fingerprints = fingerprints(&git, &built, &prose, &classifier)?;
    let previous = match &request.since {
        Some(path) => Some(since::read(&registry, path, &base)?),
        None => None,
    };
    let ids: Vec<String> = built.tasks.iter().map(|t| t.id.clone()).collect();
    let reused = previous
        .as_ref()
        .map_or(0, |p| since::reusable(p, &ids, &fingerprints));
    let start = built.tasks[..reused]
        .iter()
        .rev()
        .find_map(|t| t.commit.as_ref().map(|c| c.id.clone()))
        .unwrap_or_else(|| base.clone());
    let ran = if reused == built.tasks.len() {
        status("planrun: every task is unchanged since the previous plan; nothing runs");
        Ran {
            outputs: HashMap::new(),
            skipped: Vec::new(),
            acknowledged: Vec::new(),
            devready: devready::for_plan(&draft, &classes),
        }
    } else {
        if let Some(budget) = limit::budget() {
            let longest = limit::longest_tracked(&git, &[&start, &head])?;
            limit::check(&worktree, &longest, budget)?;
        }
        prepare(
            &git,
            &run_dir,
            &worktree,
            &draft_path,
            &draft_text,
            &start,
            request.resume,
        )?;
        if reused > 0 {
            status(&format!(
                "planrun: {reused} leading tasks are unchanged since the previous plan; the run \
                 starts at {}",
                built.tasks[reused].id
            ));
        }
        let from = (reused > 0).then_some(reused);
        let line = format!(
            "planrun {} generate {}..{}, scratch {}, run {}",
            env!("CARGO_PKG_VERSION"),
            short(&base),
            short(&head),
            request.scratch.info.plan,
            run_dir
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default()
        );
        let keep = Keep {
            dir: request.scratch.kept_dir(),
            line,
            kept,
        };
        run(
            request,
            &draft,
            &draft_path,
            &worktree,
            &built,
            from,
            keep,
            status,
        )?
    };
    let mut recorded = draft.clone();
    record_blobs(
        &git,
        &worktree,
        &built,
        &mut recorded,
        &start,
        reused,
        &request.env,
    )?;
    let previous_lines = previous.as_ref().map(since::lines).unwrap_or_default();
    record_lines(
        &mut recorded,
        &ran.outputs,
        &previous_lines,
        reused,
        &prose.summary(),
    );
    let marker = GeneratedMarker {
        verified: true,
        tasks: fingerprints.iter().map(|f| f.as_str().into()).collect(),
        reused: u32::try_from(reused).unwrap_or(u32::MAX),
        ..built
            .plan
            .marker
            .clone()
            .ok_or_else(|| run_error("the draft has no marker"))?
    };
    recorded.meta.generated = Some(marker.clone());
    let mut final_plan: WritePlan = write::from_ir(&recorded, Some(&marker))
        .map_err(|e| GenerateError::RoundTrip(format!("the recorded plan: {e}")))?;
    let devready = match ran.devready.source() {
        EffectsSource::Found { version, .. } => Some(version.clone()),
        _ => None,
    };
    final_plan
        .intro
        .push_str(&note(&built, &base, &head, &ran, devready.as_deref()));
    if reused > 0 {
        let since = request
            .since
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        final_plan.intro.push_str(&format!(
            "\nTasks {} to {} are unchanged since `{since}` (same commits, prose and classes): \
             their results come from its run.\n",
            built.tasks[0].id,
            built.tasks[reused - 1].id
        ));
    }
    let text = write::assay(&final_plan);
    let read_back = parse(&registry, &request.output, &text)?;
    if write::normalize(&read_back) != write::normalize(&recorded) {
        return Err(GenerateError::RoundTrip(
            "the plan does not read back as the plan that ran".to_owned(),
        ));
    }
    write_plan(&request.output, &text)?;
    status(&format!("planrun: wrote {}", request.output.display()));
    let mut verdict = verdict(
        request,
        &built,
        &fingerprints,
        true,
        u32::try_from(reused).unwrap_or(u32::MAX),
        devready,
    );
    for t in verdict.tasks.iter_mut().take(reused) {
        t.reused = true;
    }
    for t in &mut verdict.tasks {
        t.skipped = built
            .tasks
            .iter()
            .find(|b| b.id == t.id)
            .map(|b| b.skips.clone())
            .unwrap_or_default();
    }
    Ok(verdict)
}

fn verdict(
    request: &Request,
    built: &Built,
    fingerprints: &[String],
    verified: bool,
    reused: u32,
    devready: Option<String>,
) -> Verdict {
    Verdict {
        schema: 1,
        ok: true,
        plan: Some(request.output.display().to_string()),
        verified,
        reused,
        devready,
        tasks: built
            .tasks
            .iter()
            .enumerate()
            .map(|(i, t)| TaskVerdict {
                id: t.id.clone(),
                fingerprint: fingerprints.get(i).cloned().unwrap_or_default(),
                reused: false,
                skipped: Vec::new(),
            })
            .collect(),
        error: None,
        kept: Vec::new(),
    }
}

fn session(root: &Path, env: &[(OsString, OsString)]) -> SessionConfig {
    SessionConfig {
        root: root.to_path_buf(),
        env: env.to_vec(),
        timeout: None,
        temp: std::env::temp_dir(),
    }
}

fn parse(registry: &Registry, path: &Path, text: &str) -> Result<Plan, GenerateError> {
    let name = path.display().to_string();
    parse_plan_with(
        registry,
        &name,
        text.as_bytes(),
        None,
        ParseOptions { draft: true },
    )
    .map(|p| p.plan)
    .map_err(|d| {
        let codes = d.error_codes().join(", ");
        GenerateError::RoundTrip(format!("{name} does not parse: {codes}"))
    })
}

fn write_plan(path: &Path, text: &str) -> Result<(), GenerateError> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(io(dir))?;
    }
    std::fs::write(path, text).map_err(io(path))
}

/// A fresh run folder with the draft and a worktree at the base; with `resume`, the folder of the
/// interrupted run, whose draft must be this one.
fn prepare(
    git: &Git,
    run_dir: &Path,
    worktree: &Path,
    draft_path: &Path,
    draft_text: &str,
    base: &str,
    resume: bool,
) -> Result<(), GenerateError> {
    if resume {
        let same = std::fs::read_to_string(draft_path).is_ok_and(|t| t == draft_text);
        if !same || !worktree.exists() {
            return Err(run_error(
                "--resume: no interrupted run of this draft (the commits or the prose file \
                 changed, or the failed run's folder was removed: keep it with --keep-run); \
                 generate without --resume",
            ));
        }
        return Ok(());
    }
    if worktree.exists() {
        let wt = worktree.to_string_lossy().into_owned();
        git.run(&["worktree", "remove", "--force", &wt], None, &[])?;
    }
    git.run(&["worktree", "prune"], None, &[])?;
    if run_dir.exists() {
        std::fs::remove_dir_all(run_dir).map_err(io(run_dir))?;
    }
    std::fs::create_dir_all(run_dir).map_err(io(run_dir))?;
    std::fs::write(draft_path, draft_text).map_err(io(draft_path))?;
    // A scratch made before D113 lacks it.
    git.run(&["config", "core.longpaths", "true"], None, &[])?;
    let wt = worktree.to_string_lossy().into_owned();
    git.run(&["worktree", "add", "-q", "--detach", &wt, base], None, &[])?;
    Ok(())
}

/// What the run left: each script's output by (task id, step, action), the steps skipped and
/// acknowledged, and DevReady's classes.
struct Ran {
    outputs: HashMap<(String, usize, usize), Vec<String>>,
    skipped: Vec<String>,
    acknowledged: Vec<String>,
    devready: Arc<DevReadyEffects>,
}

#[derive(Default)]
struct Capture {
    current: Option<(String, usize, usize)>,
    outputs: HashMap<(String, usize, usize), Vec<String>>,
    /// The current script's output, both streams, for a kept file (D118).
    lines: Vec<OutLine>,
}

/// Where a failing script's output goes (D118): the scratch's `kept/`, the header's first
/// line, and the list of files written.
struct Keep<'k> {
    dir: PathBuf,
    line: String,
    kept: &'k mut Vec<PathBuf>,
}

/// The run's policy: `--auto read,build,modify`, never wider (D105).
fn run_policy() -> Result<Policy, GenerateError> {
    Policy::new(
        &[PolicyClass::Read, PolicyClass::Build, PolicyClass::Modify],
        false,
    )
    .map_err(|e| run_error(e.to_string()))
}

/// The (task, step, action) of every command the prose file skips, and the tasks that hold one.
fn skip_positions(plan: &Plan, built: &Built) -> (HashSet<(usize, usize, usize)>, HashSet<usize>) {
    let mut skips = HashSet::new();
    let mut skip_tasks = HashSet::new();
    for (ti, task) in built.tasks.iter().enumerate() {
        for (command, _) in &task.skips {
            if let Some((si, ai)) = command_position(plan, ti, *command) {
                skips.insert((ti, si, ai));
                skip_tasks.insert(ti);
            }
        }
    }
    (skips, skip_tasks)
}

/// A commit id's first 10 hex digits.
fn short(id: &str) -> &str {
    id.get(..10).unwrap_or(id)
}

#[allow(clippy::too_many_arguments)]
fn run(
    request: &Request,
    plan: &Plan,
    draft_path: &Path,
    worktree: &Path,
    built: &Built,
    from: Option<usize>,
    keep: Keep<'_>,
    status: &mut dyn FnMut(&str),
) -> Result<Ran, GenerateError> {
    let ws =
        Workspace::open(worktree, request.env.clone()).map_err(|e| run_error(e.to_string()))?;
    let git_dir = ws.git().git_dir()?;
    let _lock = lock::acquire(&journal::dir(&git_dir)).map_err(|e| run_error(e.to_string()))?;
    let stem = stem(draft_path);
    let journal_path = journal::path_for(&git_dir, &stem);
    let analysis = if request.resume {
        let lines = journal::read(&journal_path).map_err(|e| run_error(e.to_string()))?;
        Some(
            analyse(&lines)
                .filter(Analysis::resumable)
                .ok_or_else(|| run_error("--resume: the run is not interrupted"))?,
        )
    } else {
        None
    };
    let mut journal = Journal::open(&journal_path).map_err(io(&journal_path))?;
    let capture = Arc::new(Mutex::new(Capture::default()));
    let seen = Arc::clone(&capture);
    journal.observe(Box::new(move |seam| {
        if let Seam::Appended(Record::ActionStart { at, kind, .. }) = seam
            && let Ok(mut c) = seen.lock()
        {
            let key = (at.task.clone(), at.step, at.action);
            c.current = matches!(kind.as_str(), "script" | "commit").then(|| key.clone());
            c.outputs.insert(key, Vec::new());
            c.lines.clear();
        }
    }));
    let session = session(ws.root(), &request.env);
    let devready = devready::for_plan(plan, &session);
    let repo = repo_file::for_plan(plan, &session);
    let policy = run_policy()?;
    let plan_path = std::fs::canonicalize(draft_path)
        .unwrap_or_else(|_| draft_path.to_path_buf())
        .display()
        .to_string();
    let config = RunConfig {
        plan_path,
        policy,
        from,
        to: None,
        session,
        devready: devready.clone(),
        repo: repo.clone(),
    };
    let Keep { dir, line, kept } = keep;
    let mut ui = GenerateUi::new(plan, built, Arc::clone(&capture), status, dir, line);
    let mut runner = Runner::new(plan, &ws, &mut journal, &mut ui, config);
    let finished = match &analysis {
        Some(a) => runner.resume(a),
        None => runner.run(),
    };
    kept.append(&mut ui.kept);
    let finished = finished.map_err(|e| run_error(e.to_string()))?;
    if finished.end != End::Completed {
        let why = ui
            .stop
            .clone()
            .or(finished.reason)
            .unwrap_or_else(|| "it stopped".to_owned());
        return Err(run_error(format!(
            "the run stopped: {why}. Fix the commits or the prose file and generate again; \
             after an interruption, add --resume"
        )));
    }
    let skipped = std::mem::take(&mut ui.skipped);
    let acknowledged = std::mem::take(&mut ui.acknowledged);
    drop(ui);
    let outputs = capture
        .lock()
        .map(|mut c| std::mem::take(&mut c.outputs))
        .unwrap_or_default();
    Ok(Ran {
        outputs,
        skipped,
        acknowledged,
        devready,
    })
}

/// The run's `Ui`: it never asks anyone. It skips the steps the prose file skips (and opens the
/// gate of their task, which a skip closes), acknowledges Manual steps, runs again what resume
/// offers to run again, and stops on any other question.
struct GenerateUi<'a> {
    ids: Vec<String>,
    skips: HashSet<(usize, usize, usize)>,
    skip_tasks: HashSet<usize>,
    capture: Arc<Mutex<Capture>>,
    status: &'a mut dyn FnMut(&str),
    plan: &'a Plan,
    stop: Option<String>,
    skipped: Vec<String>,
    acknowledged: Vec<String>,
    kept_dir: PathBuf,
    kept_line: String,
    kept: Vec<PathBuf>,
}

impl<'a> GenerateUi<'a> {
    fn new(
        plan: &'a Plan,
        built: &Built,
        capture: Arc<Mutex<Capture>>,
        status: &'a mut dyn FnMut(&str),
        kept_dir: PathBuf,
        kept_line: String,
    ) -> Self {
        let (skips, skip_tasks) = skip_positions(plan, built);
        GenerateUi {
            ids: plan.tasks.iter().map(|t| t.id.raw.to_string()).collect(),
            skips,
            skip_tasks,
            capture,
            status,
            plan,
            stop: None,
            skipped: Vec::new(),
            acknowledged: Vec::new(),
            kept_dir,
            kept_line,
            kept: Vec::new(),
        }
    }

    /// Stops the run at `question`; the script it is about, if its output is current, leaves
    /// that output in `kept/` (D118).
    fn stop(&mut self, question: &Question, why: String) -> Reply {
        self.keep(question);
        self.stop = Some(why.clone());
        Reply::Stop(why)
    }

    fn keep(&mut self, question: &Question) {
        let Some(p) = question.at else {
            return;
        };
        let Some(id) = self.ids.get(p.task).cloned() else {
            return;
        };
        let Ok((current, lines)) = self
            .capture
            .lock()
            .map(|c| (c.current.clone(), c.lines.clone()))
        else {
            return;
        };
        if current != Some((id.clone(), p.step, p.action)) {
            return;
        }
        let (status, why, lines) = match &question.kind {
            QuestionKind::Mismatch { status, output, .. } => {
                (format!("{status:?}"), question.kind.why(), output.clone())
            }
            kind => (
                format!("the run stopped at a `{}` question", kind.name()),
                question.text.clone(),
                lines,
            ),
        };
        let command = self
            .plan
            .tasks
            .get(p.task)
            .and_then(|t| t.steps.get(p.step))
            .and_then(|s| s.actions.get(p.action))
            .and_then(|a| match &a.kind {
                ActionKind::RunScript(s) | ActionKind::Commit(s) => {
                    self.plan.source.resolve(&s.body).lines().next()
                }
                _ => None,
            })
            .unwrap_or_default()
            .to_owned();
        let failure = Failure {
            run: self.kept_line.clone(),
            task: id,
            step: p.step + 1,
            action: p.action + 1,
            command,
            status,
            why,
        };
        let ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
        let name = kept::file_name(ms, &failure);
        match kept::write(&self.kept_dir, &name, &kept::text(&failure, &lines)) {
            Ok(path) => self.kept.push(path),
            Err(e) => (self.status)(&format!(
                "planrun: warning: the failing output was not kept in {} ({e})",
                self.kept_dir.display()
            )),
        }
    }

    fn at(&self, at: Option<Position>) -> String {
        at.and_then(|p| {
            self.ids
                .get(p.task)
                .map(|id| format!("{id} step {}", p.step))
        })
        .unwrap_or_else(|| "the plan".to_owned())
    }
}

/// The step and action of command `command` (from 0) of task `ti`: the n-th script of its
/// `verify` step.
fn command_position(plan: &Plan, ti: usize, command: usize) -> Option<(usize, usize)> {
    let task = plan.tasks.get(ti)?;
    let (si, step) = task
        .steps
        .iter()
        .enumerate()
        .find(|(_, s)| s.title.as_ref().is_some_and(|t| plan.text(t) == "verify"))?;
    let ai = step
        .actions
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a.kind, ActionKind::RunScript(_)))
        .nth(command)?
        .0;
    Some((si, ai))
}

impl Ui for GenerateUi<'_> {
    fn status(&mut self, line: &str) {
        (self.status)(line);
    }

    fn output(&mut self, line: &OutLine) {
        if let Ok(mut c) = self.capture.lock()
            && let Some(key) = c.current.clone()
        {
            c.outputs.entry(key).or_default().push(line.text.clone());
            c.lines.push(line.clone());
        }
    }

    fn ask(&mut self, question: &Question) -> Reply {
        let declared = question
            .at
            .is_some_and(|p| self.skips.contains(&(p.task, p.step, p.action)));
        let where_ = self.at(question.at);
        match &question.kind {
            QuestionKind::TypedYes { .. } | QuestionKind::Run { .. } if declared => {
                self.skipped.push(where_);
                if question.typed.is_some() {
                    Reply::Typed("skip".to_owned())
                } else {
                    Reply::Choice(Choice::Skip)
                }
            }
            QuestionKind::Gate { .. }
                if question
                    .at
                    .is_some_and(|p| self.skip_tasks.contains(&p.task)) =>
            {
                Reply::Typed("yes".to_owned())
            }
            QuestionKind::Manual => {
                let text = question
                    .at
                    .and_then(|p| self.plan.tasks.get(p.task))
                    .map(|t| t.id.raw.to_string())
                    .unwrap_or_default();
                self.acknowledged.push(text);
                Reply::Choice(Choice::Continue)
            }
            _ if question.typed.is_none()
                && !matches!(
                    question.kind,
                    QuestionKind::Mismatch { .. } | QuestionKind::Confirm { .. }
                ) =>
            {
                for choice in [Choice::Run, Choice::Retry, Choice::Continue] {
                    if question.choices.contains(&choice) {
                        return Reply::Choice(choice);
                    }
                }
                self.stop(question, format!("{where_}: {}", question.text.join(" ")))
            }
            _ => self.stop(question, format!("{where_}: {}", question.text.join(" | "))),
        }
    }

    fn view(&mut self, _at: Position) {}

    fn diff(&mut self) {}

    fn shell(&mut self) {}
}

/// Each task path's blob, from the source commit, after checking the run produced it (D105). The
/// first `reused` tasks did not run: their blobs are their commits' (`--since`).
fn record_blobs(
    git: &Git,
    worktree: &Path,
    built: &Built,
    recorded: &mut Plan,
    start: &str,
    reused: usize,
    env: &[(OsString, OsString)],
) -> Result<(), GenerateError> {
    for (ti, task) in built.tasks.iter().enumerate().take(reused) {
        if let Some(source) = &task.commit {
            source_blobs(git, &source.id, recorded, ti)?;
        }
    }
    if reused == built.tasks.len() {
        return Ok(());
    }
    let wt = Git::new(worktree, env.to_vec());
    let list = wt.run(
        &["rev-list", "--reverse", &format!("{start}..HEAD")],
        None,
        &[],
    )?;
    let executed: Vec<String> = String::from_utf8_lossy(&list)
        .lines()
        .map(str::to_owned)
        .collect();
    let with_commits: Vec<(usize, &BuiltTask)> = built
        .tasks
        .iter()
        .enumerate()
        .skip(reused)
        .filter(|(_, t)| t.commit.is_some())
        .collect();
    if executed.len() != with_commits.len() {
        return Err(run_error(format!(
            "the run made {} commits; the plan has {} tasks with a commit",
            executed.len(),
            with_commits.len()
        )));
    }
    for ((ti, task), done) in with_commits.into_iter().zip(&executed) {
        let Some(source) = &task.commit else {
            continue;
        };
        for entry in &mut recorded.tasks[ti].manifest.entries {
            let ManifestPath::File(path) = &entry.path else {
                continue;
            };
            let want = history::blob_id(git, &source.id, path.as_str())?;
            let got = history::blob_id(&wt, done, path.as_str())?;
            if want != got {
                return Err(run_error(format!(
                    "{}: `{path}` is {} after the run, and {} in the commit",
                    task.id,
                    got.as_deref().unwrap_or("absent"),
                    want.as_deref().unwrap_or("absent")
                )));
            }
            if entry.change == ChangeKind::Delete {
                continue;
            }
            let id = want.ok_or_else(|| run_error(format!("`{path}` is absent in the commit")))?;
            entry.blob = Some(ObjectId::parse(&id).map_err(|e| run_error(e.to_string()))?);
        }
    }
    Ok(())
}

/// The blobs of task `ti`'s file entries as commit `commit` holds them.
fn source_blobs(
    git: &Git,
    commit: &str,
    recorded: &mut Plan,
    ti: usize,
) -> Result<(), GenerateError> {
    for entry in &mut recorded.tasks[ti].manifest.entries {
        let ManifestPath::File(path) = &entry.path else {
            continue;
        };
        if entry.change == ChangeKind::Delete {
            continue;
        }
        let id = history::blob_id(git, commit, path.as_str())?
            .ok_or_else(|| run_error(format!("`{path}` is absent in {commit}")))?;
        entry.blob = Some(ObjectId::parse(&id).map_err(|e| run_error(e.to_string()))?);
    }
    Ok(())
}

fn duration() -> Option<&'static Regex> {
    static RE: OnceLock<Option<Regex>> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"finished in [0-9.]+s").ok())
        .as_ref()
}

fn ansi() -> Option<&'static Regex> {
    static RE: OnceLock<Option<Regex>> = OnceLock::new();
    RE.get_or_init(|| Regex::new("\x1b\\[[0-9;]*m").ok())
        .as_ref()
}

/// The lines of `output` that start with a summary prefix, durations as `…` (D105).
pub fn summary(output: &[String], patterns: &[String]) -> String {
    let mut kept = String::new();
    for line in output {
        let line = line.trim_end_matches('\r');
        let line = ansi().map_or_else(|| line.to_owned(), |r| r.replace_all(line, "").into_owned());
        let starts = patterns
            .iter()
            .any(|p| line.starts_with(p.as_str()) || line.trim_start().starts_with(p.as_str()));
        if !starts {
            continue;
        }
        let line = duration().map_or_else(
            || line.clone(),
            |r| r.replace_all(&line, "finished in …s").into_owned(),
        );
        kept.push_str(&line);
        kept.push('\n');
    }
    kept
}

/// Each script's summary lines into its expectation; the first `reused` tasks take the previous
/// plan's (`--since`).
fn record_lines(
    recorded: &mut Plan,
    outputs: &HashMap<(String, usize, usize), Vec<String>>,
    previous: &HashMap<(String, usize, usize), String>,
    reused: usize,
    patterns: &[String],
) {
    for (ti, task) in recorded.tasks.iter_mut().enumerate() {
        let id = task.id.raw.to_string();
        for (si, step) in task.steps.iter_mut().enumerate() {
            for (ai, action) in step.actions.iter_mut().enumerate() {
                let span = action.span;
                let (ActionKind::RunScript(script) | ActionKind::Commit(script)) = &mut action.kind
                else {
                    continue;
                };
                let key = (id.clone(), si, ai);
                let lines = if ti < reused {
                    previous.get(&key).cloned().unwrap_or_default()
                } else {
                    outputs
                        .get(&key)
                        .map(|o| summary(o, patterns))
                        .unwrap_or_default()
                };
                let exit = script
                    .expect
                    .as_ref()
                    .map_or(planrun_model::ExitExpect::Success, |e| e.exit);
                script.expect = Some(Expectation {
                    exit,
                    lines: Some(TextRef::Owned {
                        text: lines.into(),
                        from: span,
                    }),
                    prose: None,
                    comments: None,
                });
            }
        }
    }
}

/// Each task's fingerprint (D105, review S2): the first 12 hex of the SHA-256 of its parent and
/// commit trees, its prose entry, its commands with the class each runs under and whether it is
/// skipped, and the summary prefixes.
pub fn fingerprints(
    git: &Git,
    built: &Built,
    prose: &Prose,
    classifier: &DefaultClassifier,
) -> Result<Vec<String>, GenerateError> {
    let patterns = prose.summary().join("\u{1f}");
    let mut found = Vec::new();
    for task in &built.tasks {
        let mut hash = Sha256::new();
        let (parent, tree) = match &task.commit {
            Some(c) => (history::tree(git, &c.parent)?, history::tree(git, &c.id)?),
            None => ("-".to_owned(), "-".to_owned()),
        };
        hash.update(parent.as_bytes());
        hash.update(tree.as_bytes());
        if let Some(entry) = prose.tasks.get(&task.id) {
            hash.update(format!("{entry:?}").as_bytes());
            for (i, (_, command)) in entry.commands.iter().enumerate() {
                let class = classifier.classify(Shell::Pwsh, command);
                let skipped = task.skips.iter().any(|(n, _)| *n == i);
                hash.update(format!("\u{1e}{command}\u{1f}{class:?}\u{1f}{skipped}").as_bytes());
            }
        }
        hash.update(patterns.as_bytes());
        let digest = hash.finalize();
        found.push(digest.iter().take(6).map(|b| format!("{b:02x}")).collect());
    }
    Ok(found)
}

/// The verification note under the intro: what ran, what was skipped or only acknowledged. It
/// holds no manual marker, so it stays out of the plan's preamble.
fn note(built: &Built, base: &str, head: &str, ran: &Ran, devready: Option<&str>) -> String {
    let short = |id: &str| id.get(..10).unwrap_or(id).to_owned();
    let mut text = format!(
        "\n## How this plan was verified\n\nGenerated by `planrun generate` {} from `{}..{}` of \
         the scratch clone. Every task ran once, unattended, in a worktree at the base \
         (`--auto read,build,modify`), and each task's files after the run are the blobs of its \
         commit; the Files list records them, and the commit gate checks them.",
        env!("CARGO_PKG_VERSION"),
        short(base),
        short(head)
    );
    text.push_str(&match devready {
        Some(v) => format!(
            " DevReady calls were classed with DevReady {v}'s effects file.
"
        ),
        None => " No DevReady effects file was used.
"
        .to_owned(),
    });
    let skips: Vec<String> = built
        .tasks
        .iter()
        .flat_map(|t| {
            t.skips
                .iter()
                .map(move |(n, why)| format!("- {}, command {}: {why}", t.id, n + 1))
        })
        .collect();
    if !skips.is_empty() || !ran.skipped.is_empty() {
        text.push_str("\nSkipped in the run, so not proven by it:\n\n");
        text.push_str(&skips.join("\n"));
        text.push('\n');
    }
    if !ran.acknowledged.is_empty() {
        text.push_str(&format!(
            "\nAcknowledged in the run without being done: the `pre` text of {}.\n",
            ran.acknowledged.join(", ")
        ));
    }
    text
}

/// The classes the plan's commands run under, for a test or a dry look.
pub fn classify(
    devready: Arc<DevReadyEffects>,
    repo: Arc<RepoClasses>,
    command: &str,
) -> PolicyClass {
    DefaultClassifier::with_repo(devready, repo).classify(Shell::Pwsh, command)
}
