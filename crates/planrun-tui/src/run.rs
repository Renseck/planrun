//! The plan view in Run mode (docs/tui-design.md §6.C, decisions D84, D90): the same layout as
//! Inspect, filled from the live runner. The navigator's states, durations, outcome tags and
//! change-state chips come from the journal's records; the console from `Ui::output` and
//! `Ui::status`, shown as prose and never parsed. The console groups by task, shows each event
//! as a glyph and its text, and hides the times until `t` (D98). A question opens the dock over
//! the console.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::Sender;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

use planrun_exec::journal::{At, Outcome, Record};
use planrun_exec::policy::{DefaultClassifier, DevReadyEffects, RepoClasses};
use planrun_exec::runner::Finished;
use planrun_exec::scratch::{self, Listed, Scratch};
use planrun_exec::shell::{OutLine, Stream};
use planrun_exec::ui::{Question, Reply};
use planrun_model::{ActionKind, ManifestPath, Plan};
use planrun_parse::Parsed;

use crate::ansi;
use crate::diff::{self, FileDiff};
use crate::dock::Dock;
use crate::draw::{Pen, band, hrule};
use crate::glyph::{Glyph, Glyphs};
use crate::inspect::{Assumed, tag};
use crate::keys::Key;
use crate::text;
use crate::theme::{Token, bold, fg, on};
use crate::tree::{self, Mark, Node, Tree};

mod draw;

/// A console line's label (§6.B/C).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Label {
    /// A task starts.
    Task,
    /// Preflight.
    Pre,
    /// A step's files.
    File,
    /// A script starts.
    Run,
    /// Output on stdout.
    Out,
    /// Output on stderr.
    Err,
    /// A script's verdict.
    Verify,
    /// A commit.
    Commit,
    /// Status prose, answers.
    Event,
}

impl Label {
    /// Whether filter `n` (1 all, 2 events, 3 output, 4 verify, 5 warnings) shows it.
    fn shown(self, filter: u8, warning: bool) -> bool {
        match filter {
            2 => !matches!(self, Label::Out | Label::Err),
            3 => matches!(self, Label::Out | Label::Err),
            4 => matches!(self, Label::Verify | Label::Commit),
            5 => self == Label::Err || warning,
            _ => true,
        }
    }
}

/// One console line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// Milliseconds since the run started.
    pub at: u64,
    /// Its label: what the filters select.
    pub label: Label,
    /// The glyph an event shows, and its colour (D98); unused for a task, a command and output.
    pub glyph: (Glyph, Token),
    /// An identifier shown in meta before the text (a commit's hash), or empty.
    pub id: String,
    /// Its text.
    pub text: String,
    /// A warning (a mismatch, a failure).
    pub warning: bool,
    /// The task a separator stands for.
    pub task: Option<usize>,
    /// Output's text in its styles (D124); empty for every other label.
    pub spans: Vec<ansi::Span>,
}

/// How far the run is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Phase {
    /// Taking the lock, opening the journal.
    Starting,
    /// Running.
    Executing,
    /// It ended.
    Ended(Result<Finished, String>),
}

/// One action's journaled state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Act {
    /// `action-start` without its end.
    Running(u64),
    /// `action-end`, with its duration and status.
    Ended {
        /// How.
        outcome: Outcome,
        /// Milliseconds it took.
        took: u64,
    },
}

/// The live run.
pub struct Run {
    /// The plan file.
    pub path: PathBuf,
    /// The plan.
    pub parsed: Arc<Parsed>,
    /// The policy it runs with.
    pub assumed: Assumed,
    /// A resume.
    pub resume: bool,
    /// When it started.
    pub started: u64,
    /// How far it is.
    pub phase: Phase,
    /// Tasks started, by position.
    pub tasks_started: BTreeSet<usize>,
    /// Tasks ended, by position, with their HEAD.
    pub tasks_done: BTreeMap<usize, Option<String>>,
    /// The current task.
    pub current: Option<usize>,
    /// Actions by (task, step, action).
    pub acts: BTreeMap<(usize, usize, usize), Act>,
    /// Written file groups (their first action).
    pub written: BTreeSet<(usize, usize, usize)>,
    /// The console.
    pub console: Vec<Line>,
    /// The console filter, 1–5.
    pub filter: u8,
    /// Following the console's end.
    pub follow: bool,
    /// The console shows each line's time (`t`, D98); for the session only.
    pub times: bool,
    /// The console's first line when not following.
    pub scroll: usize,
    /// The navigator.
    pub tree: Tree,
    /// The open question.
    pub dock: Option<Dock>,
    /// The CHANGES files of the current task, and the one shown.
    pub changes: Vec<FileDiff>,
    /// The file shown in CHANGES.
    pub file: usize,
    /// The diff `git diff HEAD` gave for the current task's paths.
    pub on_disk: Vec<FileDiff>,
    /// Focus: 0 the navigator, 1 CHANGES, 2 the console or the dock.
    pub focus: u8,
    /// What the upper right panel shows.
    pub inspector: Inspector,
    /// Ctrl-C was pressed: the dock asks whether to end planrun (D91).
    pub ending: bool,
    /// The plan's executed scratch clones after a completed run, and their prompt (D125).
    pub prune: Prune,
    /// The spinner's frame.
    pub frame: u8,
    /// The clock at the last tick, for the running action's elapsed time.
    pub now: u64,
    /// Classifies the pending actions: the run's own DevReady classes once it started (D100).
    pub classifier: DefaultClassifier,
}

/// The plan's executed scratch clones after a completed run, and the prompt that offers to
/// remove them (D125).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Prune {
    /// The clones still there.
    pub clones: Vec<Listed>,
    /// The prompt is open.
    pub open: bool,
    /// Their removal is running.
    pub busy: bool,
}

impl Prune {
    /// Their size on disk, as `planrun scratch list` prints it.
    pub fn size(&self) -> String {
        scratch::megabytes(self.clones.iter().map(|c| c.bytes).sum())
    }

    /// Whether `p` can open the prompt: clones are left and none is being removed.
    pub fn offered(&self) -> bool {
        !self.clones.is_empty() && !self.busy
    }
}

/// What the upper right panel shows while a run is on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inspector {
    /// CHANGES: the current task's files.
    Changes,
    /// `[v]`: the action in full.
    Action((usize, usize, usize)),
    /// `[d]`: `git diff HEAD` and the untracked files.
    Tree(Vec<FileDiff>, Vec<String>),
}

/// What the app should do after a run message.
pub enum Follow {
    /// Nothing.
    None,
    /// Read the current task's diff again.
    Changes(usize, Vec<String>),
}

impl Run {
    /// A run of `parsed` with `assumed`, starting at `now`; its pending actions are classified
    /// by `classifier` (Inspect's) until the run's own DevReady classes arrive.
    pub fn new(
        path: PathBuf,
        parsed: Arc<Parsed>,
        assumed: Assumed,
        resume: bool,
        now: u64,
        classifier: DefaultClassifier,
    ) -> Run {
        Run {
            path,
            parsed,
            assumed,
            resume,
            started: now,
            phase: Phase::Starting,
            tasks_started: BTreeSet::new(),
            tasks_done: BTreeMap::new(),
            current: None,
            acts: BTreeMap::new(),
            written: BTreeSet::new(),
            console: Vec::new(),
            filter: 1,
            follow: true,
            times: false,
            scroll: 0,
            tree: Tree::default(),
            dock: None,
            changes: Vec::new(),
            file: 0,
            on_disk: Vec::new(),
            focus: 0,
            inspector: Inspector::Changes,
            ending: false,
            prune: Prune::default(),
            frame: 0,
            now,
            classifier,
        }
    }

    /// The plan.
    pub fn plan(&self) -> &Plan {
        &self.parsed.plan
    }

    /// Whether the runner still runs.
    pub fn active(&self) -> bool {
        !matches!(self.phase, Phase::Ended(_))
    }

    fn task_of(&self, id: &str) -> Option<usize> {
        self.plan().tasks.iter().position(|t| &*t.id.raw == id)
    }

    fn place(&self, at: &At) -> Option<(usize, usize, usize)> {
        Some((self.task_of(&at.task)?, at.step, at.action))
    }

    fn log(&mut self, now: u64, label: Label, text: String, warning: bool) {
        let glyph = if warning {
            (Glyph::Warning, Token::Warn)
        } else {
            (Glyph::Dot, Token::Fg3)
        };
        self.event(now, label, glyph, String::new(), text, warning);
    }

    fn event(
        &mut self,
        now: u64,
        label: Label,
        glyph: (Glyph, Token),
        id: String,
        text: String,
        warning: bool,
    ) {
        self.console.push(Line {
            at: now.saturating_sub(self.started),
            label,
            glyph,
            id,
            text,
            warning,
            task: None,
            spans: Vec::new(),
        });
    }

    /// The plan's executed scratch clones were found: the prompt opens when there are any.
    pub fn scratches(&mut self, clones: Vec<Listed>) {
        if clones.is_empty() {
            return;
        }
        self.prune = Prune {
            clones,
            open: true,
            busy: false,
        };
    }

    /// The prompt's answer: `y` starts the removal (its clones returned), `n` or `esc` closes it.
    pub fn prune_key(&mut self, key: Key) -> Option<Vec<Scratch>> {
        match key {
            Key::Char('y') => {
                self.prune.open = false;
                self.prune.busy = true;
                Some(
                    self.prune
                        .clones
                        .iter()
                        .map(|c| c.scratch.clone())
                        .collect(),
                )
            }
            Key::Char('n') | Key::Esc => {
                self.prune.open = false;
                None
            }
            _ => None,
        }
    }

    /// The removal ended: one console line per clone; the clones removed leave the list.
    pub fn pruned(&mut self, now: u64, results: Vec<(Scratch, Result<(), String>)>) {
        self.prune.busy = false;
        let mut removed = 0;
        for (clone, result) in results {
            let folder = clone.dir.display().to_string();
            match result {
                Ok(()) => {
                    removed += 1;
                    self.prune.clones.retain(|c| c.scratch.dir != clone.dir);
                    let text = format!("pruned {folder}");
                    self.event(
                        now,
                        Label::Event,
                        (Glyph::Done, Token::Ok),
                        String::new(),
                        text,
                        false,
                    );
                }
                Err(e) => {
                    let text = format!("{folder}: {e}");
                    self.event(
                        now,
                        Label::Event,
                        (Glyph::Failed, Token::Err),
                        String::new(),
                        text,
                        true,
                    );
                }
            }
        }
        let left = self.prune.clones.len();
        let text = match left {
            0 => format!("{removed} scratch clones pruned"),
            n => format!("{removed} scratch clones pruned, {n} left: p offers them again"),
        };
        self.log(now, Label::Event, text, left > 0);
    }

    /// The run started, classifying with `devready` and `repo`.
    pub fn started(&mut self, devready: Arc<DevReadyEffects>, repo: Arc<RepoClasses>) {
        self.phase = Phase::Executing;
        self.classifier = DefaultClassifier::with_repo(devready, repo);
    }

    /// The run ended.
    pub fn ended(&mut self, now: u64, result: Result<Finished, String>) {
        let (text, warning) = match &result {
            Ok(f) if f.reason.is_none() => ("the run completed".to_owned(), false),
            Ok(f) => (
                format!("stopped: {}", f.reason.clone().unwrap_or_default()),
                true,
            ),
            Err(e) => (e.clone(), true),
        };
        let glyph = if warning {
            (Glyph::Failed, Token::Err)
        } else {
            (Glyph::Done, Token::Ok)
        };
        self.event(now, Label::Event, glyph, String::new(), text, warning);
        self.phase = Phase::Ended(result);
        self.dock = None;
    }

    /// `Ui::status`.
    pub fn status(&mut self, now: u64, line: &str) {
        let label = if line.starts_with("preflight") {
            Label::Pre
        } else {
            Label::Event
        };
        for l in line.lines() {
            self.log(now, label, l.to_owned(), false);
        }
    }

    /// `Ui::output`.
    pub fn output(&mut self, now: u64, line: &OutLine) {
        let label = match line.stream {
            Stream::Stdout => Label::Out,
            Stream::Stderr => Label::Err,
        };
        let spans = ansi::spans(line.text.trim_end_matches('\r'));
        self.log(now, label, ansi::plain(&spans), false);
        if let Some(last) = self.console.last_mut() {
            last.spans = spans;
        }
    }

    /// `Ui::ask`.
    pub fn ask(&mut self, question: Question, reply: Sender<Reply>) {
        if let Some(at) = question.at {
            self.tree.select(Node::Action(at.task, at.step, at.action));
        }
        let commit = question.at.is_some_and(|at| {
            matches!(
                self.action((at.task, at.step, at.action)).map(|a| &a.kind),
                Some(ActionKind::Commit(_))
            )
        });
        let mut dock = Dock::new(question, reply);
        dock.guard_quit = commit;
        self.dock = Some(dock);
        self.focus = 2;
    }

    /// A journal record.
    pub fn record(&mut self, now: u64, record: &Record) -> Follow {
        match record {
            Record::TaskStart { task, .. } => {
                let Some(t) = self.task_of(task) else {
                    return Follow::None;
                };
                self.tasks_started.insert(t);
                self.current = Some(t);
                let title = self.plan().text(&self.plan().tasks[t].title).to_owned();
                self.event(
                    now,
                    Label::Task,
                    (Glyph::Dot, Token::Fg3),
                    task.clone(),
                    title,
                    false,
                );
                if let Some(line) = self.console.last_mut() {
                    line.task = Some(t);
                }
                self.file = 0;
                self.on_disk.clear();
                self.changes = self.files(t);
                return self.refresh();
            }
            Record::StepPrepared { at, .. } => {
                self.event(
                    now,
                    Label::File,
                    (Glyph::Patch, Token::Fg2),
                    String::new(),
                    format!("step {} prepared", at.step),
                    false,
                );
            }
            Record::StepWritten { at }
            | Record::StepVerified { at }
            | Record::StepAccepted { at } => {
                if let Some(p) = self.place(at) {
                    self.written.insert(p);
                }
                let (what, glyph) = if matches!(record, Record::StepWritten { .. }) {
                    ("written", (Glyph::Patch, Token::Fg2))
                } else {
                    ("found done", (Glyph::Done, Token::Ok))
                };
                let paths = self.group_paths(at);
                self.event(
                    now,
                    Label::File,
                    glyph,
                    String::new(),
                    format!("step {what} {} {paths}", Glyphs::unicode().get(Glyph::Dot)),
                    false,
                );
                return self.refresh();
            }
            Record::StepFailed { error, .. } => {
                self.event(
                    now,
                    Label::File,
                    (Glyph::Failed, Token::Err),
                    String::new(),
                    format!("step failed, rolled back: {error}"),
                    true,
                );
            }
            Record::ActionStart { at, kind, .. } => {
                if let Some(p) = self.place(at) {
                    self.acts.insert(p, Act::Running(now));
                    self.tree.select(Node::Action(p.0, p.1, p.2));
                    if kind == "script" {
                        let label = self.action_label(p);
                        self.log(now, Label::Run, format!("$ {label}"), false);
                    }
                }
            }
            Record::ActionEnd {
                at,
                outcome,
                status,
                head,
                ..
            } => {
                let Some(p) = self.place(at) else {
                    return Follow::None;
                };
                let started = match self.acts.get(&p) {
                    Some(Act::Running(s)) => *s,
                    _ => now,
                };
                self.acts.insert(
                    p,
                    Act::Ended {
                        outcome: *outcome,
                        took: now.saturating_sub(started),
                    },
                );
                let commit = matches!(self.action(p).map(|a| &a.kind), Some(ActionKind::Commit(_)));
                let warning = matches!(
                    outcome,
                    Outcome::Failed | Outcome::Refused | Outcome::Accepted | Outcome::Missing
                );
                let status = status.clone().unwrap_or_default();
                if commit {
                    let hash = head
                        .commit
                        .as_deref()
                        .map_or("", |c| &c[..c.len().min(7)])
                        .to_owned();
                    let glyph = if warning {
                        verdict(*outcome)
                    } else {
                        (Glyph::Commit, Token::Ok)
                    };
                    self.event(
                        now,
                        Label::Commit,
                        glyph,
                        hash,
                        outcome_word(*outcome).to_owned(),
                        warning,
                    );
                } else {
                    self.event(
                        now,
                        Label::Verify,
                        verdict(*outcome),
                        String::new(),
                        format!("{} {status}", outcome_word(*outcome)),
                        warning,
                    );
                }
                return self.refresh();
            }
            Record::Answer {
                question,
                answer,
                why,
                ..
            } => {
                self.log(
                    now,
                    Label::Event,
                    format!("answered {question}: {answer}"),
                    false,
                );
                for line in why {
                    self.log(now, Label::Event, format!("  {line}"), false);
                }
            }
            Record::GateOverride { .. } => {
                self.log(
                    now,
                    Label::Event,
                    "the commit gate was opened with a typed yes".to_owned(),
                    true,
                );
            }
            Record::TaskEnd { task, head } => {
                if let Some(t) = self.task_of(task) {
                    self.tasks_done.insert(t, head.commit.clone());
                    self.tree.folded.insert(t);
                    return self.refresh();
                }
            }
            _ => {}
        }
        Follow::None
    }

    /// The paths of the file group at `at`.
    fn group_paths(&self, at: &At) -> String {
        let Some((t, s, a)) = self.place(at) else {
            return String::new();
        };
        let step = &self.plan().tasks[t].steps[s];
        let g = Glyphs::unicode();
        step.actions[a..]
            .iter()
            .take_while(|x| {
                planrun_exec::handler::file_path(&x.kind).is_some()
                    && !matches!(x.kind, ActionKind::Generated { .. })
            })
            .map(|x| {
                format!(
                    "{} {}",
                    g.get(tree::kind_glyph(x)),
                    tree::label(self.plan(), x)
                )
            })
            .collect::<Vec<_>>()
            .join("  ")
    }

    fn action(&self, (t, s, a): (usize, usize, usize)) -> Option<&planrun_model::Action> {
        self.plan().tasks.get(t)?.steps.get(s)?.actions.get(a)
    }

    fn action_label(&self, p: (usize, usize, usize)) -> String {
        self.action(p)
            .map_or_else(String::new, |a| tree::label(self.plan(), a))
    }

    /// The current task's files: its file actions' paths and its manifest's file entries.
    fn files(&self, t: usize) -> Vec<FileDiff> {
        let plan = self.plan();
        let task = &plan.tasks[t];
        let mut out: Vec<FileDiff> = Vec::new();
        for action in task.steps.iter().flat_map(|s| s.actions.iter()) {
            if matches!(action.kind, ActionKind::Generated { .. }) {
                continue;
            }
            let Some(planned) = diff::planned(plan, &action.kind) else {
                continue;
            };
            match out.iter_mut().find(|f| f.path == planned.path) {
                Some(f) => f.rows.extend(planned.rows),
                None => out.push(planned),
            }
        }
        for entry in &task.manifest.entries {
            if let ManifestPath::File(p) = &entry.path
                && !out.iter().any(|f| f.path == p.to_string())
            {
                out.push(FileDiff {
                    path: p.to_string(),
                    rows: Vec::new(),
                });
            }
        }
        out
    }

    fn refresh(&self) -> Follow {
        match self.current {
            Some(t) => Follow::Changes(t, self.changes.iter().map(|f| f.path.clone()).collect()),
            None => Follow::None,
        }
    }

    /// `git diff HEAD` (or the commit's own diff) of task `t`'s paths.
    pub fn diffed(&mut self, t: usize, files: Vec<FileDiff>) {
        if self.current == Some(t) {
            self.on_disk = files;
        }
    }

    /// Whether the file group containing (`t`, `s`, `a`) was written.
    fn applied(&self, t: usize, s: usize, a: usize) -> bool {
        let step = &self.plan().tasks[t].steps[s];
        (0..=a)
            .rev()
            .take_while(|&i| planrun_exec::handler::file_path(&step.actions[i].kind).is_some())
            .any(|i| self.written.contains(&(t, s, i)))
    }

    /// The change state of `path` in the current task: committed, applied or planned.
    fn chip(&self, path: &str) -> (&'static str, Token) {
        let Some(t) = self.current else {
            return ("PLANNED", Token::Fg2);
        };
        if self.tasks_done.contains_key(&t) {
            return ("COMMITTED", Token::Ok);
        }
        let task = &self.plan().tasks[t];
        for (s, step) in task.steps.iter().enumerate() {
            for (a, action) in step.actions.iter().enumerate() {
                let same = planrun_exec::handler::file_path(&action.kind)
                    .is_some_and(|p| p.to_string() == path);
                if same && self.applied(t, s, a) {
                    return ("APPLIED", Token::Act);
                }
            }
        }
        ("PLANNED", Token::Fg2)
    }

    /// The navigator's mark of `node`.
    pub fn mark(&self, node: Node) -> Mark {
        match node {
            Node::Task(t) => {
                if let Some(head) = self.tasks_done.get(&t) {
                    let hash = head
                        .as_deref()
                        .map_or(String::new(), |c| c[..c.len().min(7)].to_owned());
                    return Mark {
                        glyph: Glyph::Done,
                        color: Token::Ok,
                        tag: hash,
                        tag_color: Token::Meta,
                    };
                }
                if self.current == Some(t) && self.active() {
                    let glyph = if self.dock.is_some() {
                        Glyph::Waiting
                    } else {
                        Glyph::Running
                    };
                    let color = if self.dock.is_some() {
                        Token::Warn
                    } else {
                        Token::Act
                    };
                    return Mark::plain(glyph, color);
                }
                if self.current == Some(t) {
                    return Mark::plain(Glyph::Failed, Token::Err);
                }
                Mark {
                    glyph: Glyph::Pending,
                    color: Token::Fg3,
                    tag: tree::manual_tag(&self.plan().tasks[t], Glyphs::unicode()),
                    tag_color: Token::Warn,
                }
            }
            Node::Step(t, s) => {
                let n = self.plan().tasks[t].steps[s].actions.len();
                let marks: Vec<Mark> = (0..n).map(|a| self.mark(Node::Action(t, s, a))).collect();
                let pick = [
                    Glyph::Waiting,
                    Glyph::Running,
                    Glyph::Failed,
                    Glyph::Warning,
                ]
                .into_iter()
                .find_map(|g| marks.iter().find(|m| m.glyph == g));
                if let Some(m) = pick {
                    return Mark::plain(m.glyph, m.color);
                }
                if !marks.is_empty()
                    && marks.iter().all(|m| {
                        m.glyph == Glyph::Done || m.glyph == Glyph::Skipped || m.glyph == Glyph::Dot
                    })
                    && marks.iter().any(|m| m.glyph == Glyph::Done)
                {
                    return Mark::plain(Glyph::Done, Token::Ok);
                }
                if !marks.is_empty() && marks.iter().all(|m| m.glyph == Glyph::Skipped) {
                    return Mark::plain(Glyph::Skipped, Token::Fg3);
                }
                Mark::plain(Glyph::Pending, Token::Fg3)
            }
            Node::Action(t, s, a) => self.action_mark(t, s, a),
        }
    }

    fn action_mark(&self, t: usize, s: usize, a: usize) -> Mark {
        let plan = self.plan();
        let task = &plan.tasks[t];
        let action = &task.steps[s].actions[a];
        let waiting = self
            .dock
            .as_ref()
            .and_then(|d| d.question.at)
            .is_some_and(|p| (p.task, p.step, p.action) == (t, s, a));
        if waiting {
            let tag = if self
                .dock
                .as_ref()
                .is_some_and(|d| d.question.typed.is_some())
            {
                "yes?"
            } else {
                "waiting"
            };
            return Mark {
                glyph: Glyph::Waiting,
                color: Token::Warn,
                tag: tag.into(),
                tag_color: Token::Warn,
            };
        }
        if matches!(action.kind, ActionKind::Note { .. }) {
            return Mark::plain(Glyph::Dot, Token::Fg3);
        }
        let file = planrun_exec::handler::file_path(&action.kind).is_some()
            && !matches!(action.kind, ActionKind::Generated { .. });
        if file && self.applied(t, s, a) {
            return Mark::plain(Glyph::Done, Token::Ok);
        }
        match self.acts.get(&(t, s, a)) {
            Some(Act::Running(since)) => Mark {
                glyph: Glyph::Running,
                color: Token::Act,
                tag: text::duration(self.now.saturating_sub(*since)),
                tag_color: Token::Act,
            },
            Some(Act::Ended { outcome, .. }) => {
                let (glyph, color) = match outcome {
                    Outcome::Passed
                    | Outcome::Confirmed
                    | Outcome::Acknowledged
                    | Outcome::Present
                    | Outcome::Kept => (Glyph::Done, Token::Ok),
                    Outcome::Accepted => (Glyph::Warning, Token::Warn),
                    Outcome::SkippedPolicy | Outcome::SkippedUser => (Glyph::Skipped, Token::Fg3),
                    Outcome::Failed | Outcome::Refused | Outcome::Missing => {
                        (Glyph::Failed, Token::Err)
                    }
                };
                let tag = match outcome {
                    Outcome::Passed | Outcome::Confirmed => String::new(),
                    other => outcome_word(*other).to_owned(),
                };
                Mark {
                    glyph,
                    color,
                    tag,
                    tag_color: Token::Fg3,
                }
            }
            None => {
                let decision =
                    self.assumed
                        .policy()
                        .decide(task, action, &plan.source, &self.classifier);
                let (tag, tag_color) =
                    if matches!(action.kind, ActionKind::Commit(_)) && self.gate_shut(t) {
                        ("gate shut".to_owned(), Token::Warn)
                    } else {
                        tag(action, decision)
                    };
                Mark {
                    glyph: Glyph::Pending,
                    color: Token::Fg3,
                    tag,
                    tag_color,
                }
            }
        }
    }

    /// Whether the journal shows task `t` holding an outcome that closes its commit gate (D75):
    /// a failed, unconfirmed, skipped-by-you or accepted action, or a missing `Generated` path,
    /// as each action's last outcome. A Gate that ran in an ended session also closes it; the
    /// journal does not show that here, and the runner's question still asks.
    fn gate_shut(&self, t: usize) -> bool {
        self.acts.range((t, 0, 0)..(t + 1, 0, 0)).any(|(_, act)| {
            matches!(
                act,
                Act::Ended {
                    outcome: Outcome::Failed
                        | Outcome::Refused
                        | Outcome::SkippedUser
                        | Outcome::Accepted
                        | Outcome::Missing,
                    ..
                }
            )
        })
    }

    /// Handles `key` outside the dock; false when it is not the run view's.
    pub fn key(&mut self, key: Key) -> bool {
        match key {
            Key::Tab => self.focus = (self.focus + 1) % 3,
            Key::BackTab => self.focus = (self.focus + 2) % 3,
            Key::Char('f') => {
                self.follow = true;
            }
            Key::Char(c @ '1'..='5') => self.filter = c as u8 - b'0',
            Key::Char('t') => self.times = !self.times,
            _ => return self.panel_key(key),
        }
        true
    }

    fn panel_key(&mut self, key: Key) -> bool {
        match self.focus {
            0 => {
                let plan = self.parsed.plan.clone();
                self.tree.key(key, &plan)
            }
            1 => {
                let n = self.changes.len().max(1);
                match key {
                    Key::Right | Key::Char('l') => self.file = (self.file + 1) % n,
                    Key::Left | Key::Char('h') => self.file = (self.file + n - 1) % n,
                    _ => return false,
                }
                true
            }
            _ => {
                let shown = self.shown().len();
                let at = if self.follow {
                    shown.saturating_sub(1)
                } else {
                    self.scroll
                };
                match key {
                    Key::Up | Key::Char('k') => {
                        self.follow = false;
                        self.scroll = at.saturating_sub(1);
                    }
                    Key::Down | Key::Char('j') => {
                        self.scroll = (at + 1).min(shown.saturating_sub(1));
                        self.follow = self.scroll + 1 >= shown;
                    }
                    Key::PageUp => {
                        self.follow = false;
                        self.scroll = at.saturating_sub(10);
                    }
                    Key::End => self.follow = true,
                    _ => return false,
                }
                true
            }
        }
    }

    fn shown(&self) -> Vec<&Line> {
        self.console
            .iter()
            .filter(|l| l.label.shown(self.filter, l.warning))
            .collect()
    }

    /// The header's right side.
    pub fn state(&self, g: Glyphs) -> Vec<(String, Style)> {
        let bar = |t: Token| on(t, Token::Bg1);
        let mut out = vec![
            (" RUN ".to_owned(), bold(Token::Act).bg(Token::Bg1.color())),
            ("  ".to_owned(), bar(Token::Fg)),
        ];
        match (&self.phase, &self.dock) {
            (Phase::Ended(Ok(f)), _) if f.reason.is_none() => {
                out.push((format!("{} done", g.get(Glyph::Done)), bar(Token::Ok)));
            }
            (Phase::Ended(_), _) => {
                out.push((format!("{} stopped", g.get(Glyph::Failed)), bar(Token::Err)))
            }
            (_, Some(_)) => out.push((
                format!("{} waiting for you", g.get(Glyph::Waiting)),
                bold(Token::Warn).bg(Token::Bg1.color()),
            )),
            (Phase::Starting, None) => out.push((
                format!("{} starting", g.get(Glyph::Background)),
                bar(Token::Fg2),
            )),
            (Phase::Executing, None) => {
                out.push((format!("{} ", g.get(Glyph::Running)), bar(Token::Act)));
                out.push(("executing".to_owned(), bar(Token::Fg)));
            }
        }
        if self.dock.is_none() || !self.active() {
            out.push((
                format!("  {}  {}", g.get(Glyph::Dot), self.assumed.describe()),
                bar(Token::Fg3),
            ));
        }
        out
    }

    /// The crumbs after the repository.
    pub fn crumbs(&self, g: Glyphs) -> Vec<String> {
        let name = self
            .path
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        let mut out = vec![name];
        let plan = self.plan();
        let Some(node) = self.tree.current(plan) else {
            return out;
        };
        out.push(plan.tasks[node.task()].id.raw.to_string());
        if let Node::Action(t, s, a) = node {
            let step = &plan.tasks[t].steps[s];
            if let Some(n) = step.number {
                out.push(format!("step {n}"));
            }
            let action = &step.actions[a];
            let label = tree::label(plan, action);
            let short = match action.kind {
                ActionKind::RunScript(_) => {
                    label.split_whitespace().next().unwrap_or("").to_owned()
                }
                _ => text::fit(&label, 24, g.get(Glyph::Ellipsis)),
            };
            out.push(format!("{} {short}", g.get(tree::kind_glyph(action))));
        }
        out
    }

    /// The keys the footer shows.
    pub fn footer(&self) -> Vec<(String, String)> {
        if self.ending {
            return vec![
                ("y".into(), "end planrun".into()),
                ("n".into(), "keep running".into()),
            ];
        }
        if self.prune.open {
            return vec![("y".into(), "prune".into()), ("n".into(), "keep".into())];
        }
        if let Some(dock) = &self.dock {
            return dock.footer();
        }
        if !self.active() {
            let mut keys = vec![
                ("esc".into(), "plans".into()),
                ("F4".into(), "history".into()),
                ("tab".into(), "next panel".into()),
            ];
            if self.prune.offered() {
                let n = self.prune.clones.len();
                keys.insert(0, ("p".into(), format!("prune {n} clones")));
            }
            return keys;
        }
        vec![
            ("f".into(), "follow".into()),
            ("1–5".into(), "filter".into()),
            ("t".into(), "times".into()),
            ("tab".into(), "next panel".into()),
            ("ctrl+c".into(), "interrupt…".into()),
        ]
    }
}

/// The glyph of a script's or a commit's verdict in the console (D98).
fn verdict(outcome: Outcome) -> (Glyph, Token) {
    match outcome {
        Outcome::Passed
        | Outcome::Confirmed
        | Outcome::Acknowledged
        | Outcome::Present
        | Outcome::Kept => (Glyph::Done, Token::Ok),
        Outcome::Accepted => (Glyph::Warning, Token::Warn),
        Outcome::SkippedPolicy | Outcome::SkippedUser => (Glyph::Skipped, Token::Fg3),
        Outcome::Failed | Outcome::Refused | Outcome::Missing => (Glyph::Failed, Token::Err),
    }
}

/// How a task's separator ends: `✓` and its hash once it ended, `✕ stopped` when the run
/// stopped inside it, nothing while it runs.
pub fn task_end(run: &Run, t: usize) -> Vec<(String, Token)> {
    let g = Glyphs::unicode();
    if let Some(head) = run.tasks_done.get(&t) {
        let hash = head
            .as_deref()
            .map_or(String::new(), |c| c[..c.len().min(7)].to_owned());
        return vec![
            (g.get(Glyph::Done).to_owned(), Token::Ok),
            (hash, Token::Meta),
        ];
    }
    if run.current == Some(t) && matches!(run.phase, Phase::Ended(_)) {
        return vec![(format!("{} stopped", g.get(Glyph::Failed)), Token::Err)];
    }
    Vec::new()
}

fn outcome_word(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Passed => "passed",
        Outcome::Confirmed => "confirmed",
        Outcome::Refused => "refused",
        Outcome::Accepted => "accepted",
        Outcome::Failed => "failed",
        Outcome::SkippedPolicy => "skipped",
        Outcome::SkippedUser => "skipped by you",
        Outcome::Acknowledged => "done",
        Outcome::Present => "present",
        Outcome::Missing => "missing",
        Outcome::Kept => "kept",
    }
}

/// `mm:ss` since the run started (D94).
pub fn clock(ms: u64) -> String {
    let s = ms / 1000;
    format!("{:02}:{:02}", s / 60, s % 60)
}

#[cfg(test)]
#[path = "run_tests.rs"]
mod tests;
