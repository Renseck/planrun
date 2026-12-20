//! The plan view in Inspect mode (docs/tui-design.md §6.B, decision D84): filled from a dry run
//! (D55) and the assumed policy. ACTION shows the selected action's class and reasons, the
//! policy's decision, the dry run's verdict, its plan line and its planned diff; DRY RUN lists
//! every verdict, marked advisory: the real preflight decides at run time. `a` changes the
//! assumed policy, and `R` runs with exactly that policy.

use std::path::PathBuf;
use std::sync::Arc;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

use planrun_exec::finding::{Finding, Severity};
use planrun_exec::policy::{
    Decision, DefaultClassifier, EffectsSource, Policy, PolicyClass, RepoSource,
};
use planrun_exec::preflight::{ActionReport, DryRun, Outcome};
use planrun_model::{Action, ActionKind, PathOrigin, Plan, Shell};
use planrun_parse::Parsed;

use crate::diff::{self, FileDiff};
use crate::draw::{Pen, band};
use crate::glyph::{Glyph, Glyphs};
use crate::jobs::Bg;
use crate::keys::Key;
use crate::theme::{Token, bold, fg, on};
use crate::tree::{self, Mark, Node, Tree};

mod draw;

/// The panel with focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Focus {
    /// The navigator.
    #[default]
    Tree,
    /// ACTION.
    Action,
    /// DRY RUN.
    DryRun,
}

/// The policy Inspect assumes, and `R` runs with (D84).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Assumed {
    /// `--auto`.
    pub auto: Vec<PolicyClass>,
    /// `--run-expected-failures`.
    pub expected: bool,
}

impl Assumed {
    /// The policy; Destructive is never among `auto`, so it always builds.
    pub fn policy(&self) -> Policy {
        Policy::new(&self.auto, self.expected).unwrap_or_default()
    }

    /// `default`, or `auto read,build` and `expected failures run`.
    pub fn describe(&self) -> String {
        if self.auto.is_empty() && !self.expected {
            return "default".to_owned();
        }
        let mut parts = Vec::new();
        if !self.auto.is_empty() {
            parts.push(format!("auto {}", self.auto_words()));
        }
        if self.expected {
            parts.push("expected failures run".to_owned());
        }
        parts.join(" · ")
    }

    /// `read,build`, as `--auto` takes it.
    pub fn auto_words(&self) -> String {
        let words: Vec<&str> = self.auto.iter().map(|c| class_word(*c)).collect();
        words.join(",")
    }

    fn toggle(&mut self, class: PolicyClass) {
        if let Some(i) = self.auto.iter().position(|c| *c == class) {
            self.auto.remove(i);
        } else {
            self.auto.push(class);
            self.auto.sort();
        }
    }
}

/// A class as `--auto` spells it.
pub fn class_word(class: PolicyClass) -> &'static str {
    match class {
        PolicyClass::Read => "read",
        PolicyClass::Build => "build",
        PolicyClass::Modify => "modify",
        PolicyClass::Destructive => "destructive",
    }
}

/// A class as the panels name it.
pub fn class_name(class: PolicyClass) -> &'static str {
    match class {
        PolicyClass::Read => "Read",
        PolicyClass::Build => "Build",
        PolicyClass::Modify => "Modify",
        PolicyClass::Destructive => "Destructive",
    }
}

/// What a key did in Inspect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Did {
    /// Nothing for the app.
    None,
    /// Run with the assumed policy, from this task when `Some`.
    Run(Option<usize>),
    /// Back to Plans.
    Back,
    /// Not Inspect's key.
    Unused,
}

/// The Inspect state of one plan.
#[derive(Debug, Clone)]
pub struct Inspect {
    /// The plan file.
    pub path: PathBuf,
    /// The parsed plan.
    pub parsed: Arc<Parsed>,
    /// The assumed policy.
    pub assumed: Assumed,
    /// The dry run.
    pub dry: Bg<DryRun>,
    /// The navigator.
    pub tree: Tree,
    /// The panel with focus.
    pub focus: Focus,
    /// The first row of ACTION's body shown.
    pub action_top: usize,
    /// The first row of DRY RUN shown.
    pub dry_top: usize,
    /// The policy picker is open.
    pub picking: bool,
    /// Classifies the plan's scripts: no DevReady classes until the dry run brings them (D100).
    pub classifier: DefaultClassifier,
    /// The dry run has not brought DevReady's classes yet: ACTION says so for a pwsh script.
    pub classes_pending: bool,
}

impl Inspect {
    /// Inspect of `parsed`, its dry run still running.
    pub fn new(path: PathBuf, parsed: Arc<Parsed>) -> Inspect {
        Inspect {
            path,
            parsed,
            assumed: Assumed::default(),
            dry: Bg::Running,
            tree: Tree::default(),
            focus: Focus::Tree,
            action_top: 0,
            dry_top: 0,
            picking: false,
            classifier: DefaultClassifier::default(),
            classes_pending: true,
        }
    }

    /// The plan.
    pub fn plan(&self) -> &Plan {
        &self.parsed.plan
    }

    /// Handles `key`.
    pub fn key(&mut self, key: Key) -> Did {
        if self.picking {
            match key {
                Key::Char('r') => self.assumed.toggle(PolicyClass::Read),
                Key::Char('b') => self.assumed.toggle(PolicyClass::Build),
                Key::Char('m') => self.assumed.toggle(PolicyClass::Modify),
                Key::Char('e') => self.assumed.expected = !self.assumed.expected,
                Key::Enter | Key::Esc | Key::Char('a') => self.picking = false,
                _ => {}
            }
            return Did::None;
        }
        match key {
            Key::Tab => {
                self.focus = match self.focus {
                    Focus::Tree => Focus::Action,
                    Focus::Action => Focus::DryRun,
                    Focus::DryRun => Focus::Tree,
                };
                return Did::None;
            }
            Key::BackTab => {
                self.focus = match self.focus {
                    Focus::Tree => Focus::DryRun,
                    Focus::Action => Focus::Tree,
                    Focus::DryRun => Focus::Action,
                };
                return Did::None;
            }
            Key::Char('a') => {
                self.picking = true;
                return Did::None;
            }
            Key::Char('r') if self.dry.value().is_some() => return Did::Run(None),
            Key::Char('R') if self.dry.value().is_some() => {
                let from = self.tree.current(self.plan()).map(Node::task);
                return Did::Run(from.filter(|t| *t > 0));
            }
            Key::Esc => return Did::Back,
            _ => {}
        }
        let scroll = |top: &mut usize| match key {
            Key::Up | Key::Char('k') => *top = top.saturating_sub(1),
            Key::Down | Key::Char('j') => *top += 1,
            Key::PageUp => *top = top.saturating_sub(10),
            Key::PageDown => *top += 10,
            Key::Home => *top = 0,
            _ => {}
        };
        match self.focus {
            Focus::Tree => {
                let plan = self.parsed.plan.clone();
                if self.tree.key(key, &plan) {
                    self.action_top = 0;
                    return Did::None;
                }
                Did::Unused
            }
            Focus::Action => {
                scroll(&mut self.action_top);
                Did::None
            }
            Focus::DryRun => {
                scroll(&mut self.dry_top);
                Did::None
            }
        }
    }

    /// The report of the action at (`t`, `s`, `a`).
    fn report(&self, t: usize, s: usize, a: usize) -> Option<&ActionReport> {
        let dry = self.dry.value()?;
        let action = &self.plan().tasks.get(t)?.steps.get(s)?.actions.get(a)?;
        dry.tasks
            .get(t)?
            .actions
            .iter()
            .find(|r| r.step == s && r.action.span == action.span)
    }

    /// The decision for the action at (`t`, `s`, `a`) under the assumed policy.
    fn decision(&self, t: usize, s: usize, a: usize) -> Decision {
        let plan = self.plan();
        let task = &plan.tasks[t];
        self.assumed.policy().decide(
            task,
            &task.steps[s].actions[a],
            &plan.source,
            &self.classifier,
        )
    }

    /// The navigator's mark of `node`.
    pub fn mark(&self, node: Node) -> Mark {
        match node {
            Node::Action(t, s, a) => {
                let (glyph, color) = self.status(t, s, a);
                let action = &self.plan().tasks[t].steps[s].actions[a];
                let (tag, tag_color) = tag(action, self.decision(t, s, a));
                Mark {
                    glyph,
                    color,
                    tag,
                    tag_color,
                }
            }
            Node::Step(t, s) => {
                let n = self.plan().tasks[t].steps[s].actions.len();
                let all: Vec<(Glyph, Token)> = (0..n).map(|a| self.status(t, s, a)).collect();
                let (glyph, color) = worst(&all);
                Mark::plain(glyph, color)
            }
            Node::Task(t) => {
                let task = &self.plan().tasks[t];
                let mut all: Vec<(Glyph, Token)> = Vec::new();
                for (s, step) in task.steps.iter().enumerate() {
                    all.extend((0..step.actions.len()).map(|a| self.status(t, s, a)));
                }
                if let Some(report) = self.dry.value().and_then(|d| d.tasks.get(t)) {
                    all.extend(report.manifest.iter().map(finding_mark));
                }
                let (glyph, color) = worst(&all);
                Mark {
                    glyph,
                    color,
                    tag: tree::manual_tag(task, Glyphs::unicode()),
                    tag_color: Token::Warn,
                }
            }
        }
    }

    /// The status glyph of an action: the dry run's verdict, or ⊘ when the policy skips it.
    fn status(&self, t: usize, s: usize, a: usize) -> (Glyph, Token) {
        if matches!(self.decision(t, s, a), Decision::Skip(_)) {
            return (Glyph::Skipped, Token::Fg3);
        }
        match self.report(t, s, a).map(|r| &r.outcome) {
            None if self.dry.value().is_none() => (Glyph::Background, Token::Fg2),
            Some(Outcome::Ok(_)) => (Glyph::Done, Token::Ok),
            Some(Outcome::Failed(_)) => (Glyph::Failed, Token::Err),
            Some(Outcome::Depends(_)) => (Glyph::Warning, Token::Warn),
            _ => (Glyph::Dot, Token::Fg3),
        }
    }

    /// The header's right side.
    pub fn state(&self, g: Glyphs) -> Vec<(String, Style)> {
        let bar = |t: Token| on(t, Token::Bg1);
        let mut out = vec![
            (
                " INSPECT ".to_owned(),
                bold(Token::Meta).bg(Token::Bg1.color()),
            ),
            ("  policy ".to_owned(), bar(Token::Fg3)),
            (
                self.assumed.describe(),
                bold(Token::Fg).bg(Token::Bg1.color()),
            ),
            ("  dry run ".to_owned(), bar(Token::Fg3)),
        ];
        let Some(dry) = self.dry.value() else {
            out.push((
                format!("{} running", g.get(Glyph::Background)),
                bar(Token::Fg2),
            ));
            return out;
        };
        let (ok, warn, err) = counts(dry);
        out.push((format!("{} ", g.get(Glyph::Done)), bar(Token::Ok)));
        out.push((format!("{ok} ok"), bar(Token::Fg2)));
        if warn > 0 {
            out.push((format!("  {} ", g.get(Glyph::Warning)), bar(Token::Warn)));
            out.push((format!("{warn} warn"), bar(Token::Warn)));
        }
        if err > 0 {
            out.push((format!("  {} ", g.get(Glyph::Failed)), bar(Token::Err)));
            out.push((format!("{err} failed"), bar(Token::Err)));
        }
        out
    }

    /// The crumbs after the repository: the plan file, the task, the selected step or action.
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
        match node {
            Node::Task(_) => {}
            Node::Step(t, s) => out.push(step_name(plan, t, s, g)),
            Node::Action(t, s, a) => {
                let action = &plan.tasks[t].steps[s].actions[a];
                out.push(format!(
                    "{} {}",
                    g.get(tree::kind_glyph(action)),
                    crumb_label(plan, action)
                ));
            }
        }
        out
    }

    /// The keys the footer shows.
    pub fn footer(&self) -> Vec<(String, String)> {
        if self.picking {
            return vec![
                ("r b m".into(), "auto classes".into()),
                ("e".into(), "expected failures".into()),
                ("enter".into(), "done".into()),
            ];
        }
        vec![
            ("r".into(), "run with this policy".into()),
            ("R".into(), "from this task".into()),
            ("a".into(), "policy…".into()),
            ("enter".into(), "fold".into()),
            ("tab".into(), "panel".into()),
            ("esc".into(), "plans".into()),
        ]
    }
}

fn counts(dry: &DryRun) -> (usize, usize, usize) {
    let mut ok = 0;
    for t in &dry.tasks {
        ok += t
            .actions
            .iter()
            .filter(|a| matches!(a.outcome, Outcome::Ok(_) | Outcome::WouldAsk(_)))
            .count();
    }
    let warn = dry
        .findings()
        .filter(|f| f.severity == Severity::Warning)
        .count();
    let err = dry.findings().filter(|f| f.is_error()).count();
    (ok, warn, err)
}

fn finding_mark(f: &Finding) -> (Glyph, Token) {
    if f.is_error() {
        (Glyph::Failed, Token::Err)
    } else {
        (Glyph::Warning, Token::Warn)
    }
}

/// The worst of the marks: failed, then a warning, then done, then all skipped, else not
/// simulated.
fn worst(all: &[(Glyph, Token)]) -> (Glyph, Token) {
    for glyph in [Glyph::Failed, Glyph::Warning, Glyph::Background] {
        if let Some(m) = all.iter().find(|m| m.0 == glyph) {
            return *m;
        }
    }
    if all.iter().any(|m| m.0 == Glyph::Done) {
        return (Glyph::Done, Token::Ok);
    }
    if !all.is_empty() && all.iter().all(|m| m.0 == Glyph::Skipped) {
        return (Glyph::Skipped, Token::Fg3);
    }
    (Glyph::Dot, Token::Fg3)
}

/// The tag of an action in Inspect: what the policy will do, when it is not `auto` (D98). A
/// commit's gate is open before a run, so it shows no tag unless it needs a typed yes.
pub fn tag(action: &Action, decision: Decision) -> (String, Token) {
    if matches!(action.kind, ActionKind::Commit(_)) && decision != Decision::TypedYes {
        return (String::new(), Token::Fg3);
    }
    match decision {
        Decision::Auto => (String::new(), Token::Fg3),
        Decision::Ask(_) | Decision::AskUnscoped => ("ask".into(), Token::Fg2),
        Decision::TypedYes => ("type yes".into(), Token::Err),
        Decision::Wait => ("waits".into(), Token::Warn),
        Decision::Show => (String::new(), Token::Fg3),
        Decision::Skip(_) => ("skip".into(), Token::Fg3),
    }
}

fn kind_name(action: &Action) -> &'static str {
    match action.kind {
        ActionKind::WriteFile { .. } => "WRITE FILE",
        ActionKind::ApplyPatch { .. } => "APPLY PATCH",
        ActionKind::ReplaceExact { .. } => "REPLACE EXACT",
        ActionKind::Delete { .. } => "DELETE",
        ActionKind::Generated { .. } => "GENERATED",
        ActionKind::RunScript(_) => "RUN SCRIPT",
        ActionKind::Commit(_) => "COMMIT",
        ActionKind::Note { .. } => "NOTE",
        ActionKind::Manual { .. } => "MANUAL",
    }
}

fn class_line(
    plan: &Plan,
    task: &planrun_model::Task,
    action: &Action,
    classifier: &DefaultClassifier,
    pending: bool,
) -> (String, Token) {
    match &action.kind {
        ActionKind::RunScript(s) | ActionKind::Commit(s) if pending && s.shell == Shell::Pwsh => (
            "class pending: DevReady's classes are being looked up".into(),
            Token::Fg3,
        ),
        ActionKind::RunScript(s) | ActionKind::Commit(s) => {
            let c = classifier.explain(s.shell, plan.text(&s.body));
            let color = if c.class == PolicyClass::Destructive {
                Token::Err
            } else {
                Token::Fg2
            };
            let mut text = class_name(c.class).to_owned();
            if !c.reasons.is_empty() {
                text.push_str(": ");
                text.push_str(&c.reasons.join("; "));
            } else if !c.repo.is_empty() {
                text.push_str(" · repo file: ");
                text.push_str(&c.repo.join("; "));
            }
            (text, color)
        }
        ActionKind::Manual { reason, .. } => (format!("Manual: {reason:?}"), Token::Warn),
        ActionKind::Note { .. } => ("Note: shown, never run".into(), Token::Fg2),
        ActionKind::Generated { .. } => ("checked to exist before the commit".into(), Token::Fg2),
        _ => {
            let Some(path) = planrun_exec::handler::file_path(&action.kind) else {
                return (String::new(), Token::Fg2);
            };
            let entry = task
                .manifest
                .entries
                .iter()
                .find(|e| e.path.file() == Some(path));
            match entry {
                Some(e) if task.manifest.scopes(path) => (
                    format!(
                        "Modify · in task scope (manifest: {} {path})",
                        format!("{:?}", e.change).to_lowercase()
                    ),
                    Token::Fg2,
                ),
                _ => (
                    "Modify · outside the task's files (D50)".into(),
                    Token::Warn,
                ),
            }
        }
    }
}

fn policy_line(action: &Action, decision: Decision) -> String {
    let file = planrun_exec::handler::file_path(&action.kind).is_some()
        && !matches!(action.kind, ActionKind::Generated { .. });
    let what = match decision {
        Decision::Auto if file => {
            "runs without asking: a file action inside the task's scope".to_owned()
        }
        Decision::Auto => "runs without asking".to_owned(),
        Decision::Ask(c) => format!("asks first: {} is not in --auto", class_name(c)),
        Decision::AskUnscoped => "asks first: outside the task's files (D50)".to_owned(),
        Decision::TypedYes => "needs a typed yes: Destructive".to_owned(),
        Decision::Wait => "waits for you: planrun cannot do it".to_owned(),
        Decision::Show => "shown in place".to_owned(),
        Decision::Skip(_) => "skipped: an expected failure (a = run expected failures)".to_owned(),
    };
    if matches!(action.kind, ActionKind::Commit(_)) {
        return format!("behind the commit gate; {what}");
    }
    what
}

fn dry_text(outcome: &Outcome, decision: Decision) -> (String, Token) {
    if let Decision::Skip(_) = decision {
        return ("skipped: expected failure".into(), Token::Fg2);
    }
    match outcome {
        Outcome::Ok(e) => (format!("{e}, simulates"), Token::Fg2),
        Outcome::WouldAsk(e) => (format!("{e}, would ask"), Token::Fg2),
        Outcome::Failed(f) => (format!("{}: {}", f.code, f.message), Token::Err),
        Outcome::Depends(f) => (f.message.clone(), Token::Warn),
        Outcome::NotRun => match decision {
            Decision::TypedYes => ("typed yes (Destructive)".into(), Token::Fg2),
            Decision::Ask(c) => (format!("would ask ({})", class_name(c)), Token::Fg2),
            _ => ("not run in a dry run".into(), Token::Fg2),
        },
        Outcome::NotChecked => ("not checked".into(), Token::Fg2),
        Outcome::Waits => ("manual: waits for you".into(), Token::Fg2),
        Outcome::Shown => ("shown".into(), Token::Fg2),
    }
}

fn step_name(plan: &Plan, t: usize, s: usize, g: Glyphs) -> String {
    let step = &plan.tasks[t].steps[s];
    match step.number {
        Some(n) => format!("step {n}"),
        None => format!("step {}", g.get(Glyph::Dot)),
    }
}

fn crumb_label(plan: &Plan, action: &Action) -> String {
    let label = tree::label(plan, action);
    match &action.kind {
        ActionKind::RunScript(_) => label.split_whitespace().next().unwrap_or("").to_owned(),
        _ => crate::text::fit(&label, 24, "…"),
    }
}

/// Where the repo file's classes came from, as the TUI shows it: the key and the number of
/// entries, or why there are none (the CLI also names the file; D101).
pub fn repo_source(source: &RepoSource) -> String {
    match source {
        RepoSource::Found { key, entries, .. } => {
            let s = if *entries == 1 { "y" } else { "ies" };
            format!("{key} ({entries} entr{s})")
        }
        missing => missing.to_string(),
    }
}

/// Where DevReady's classes came from, as the TUI shows it: the version, or why there are none
/// (the CLI also names the file; D100).
pub fn devready_source(source: &EffectsSource) -> String {
    match source {
        EffectsSource::Found { version, .. } => version.clone(),
        missing => missing.to_string(),
    }
}

#[cfg(test)]
mod repo_tests {
    //! D101 in Inspect: the source as the TUI shows it, and ACTION's class line naming the
    //! entries that classed a script.

    use std::sync::Arc;

    use planrun_exec::policy::{DefaultClassifier, RepoClasses, RepoSource};
    use planrun_parse::{Registry, parse_plan};

    use super::{class_line, repo_source};
    use crate::theme::Token;

    const PLAN: &str = "# P

### Task 1: t

- [ ] **Step 1: s**

Run: `pwsh -NoProfile -File t.ps1`
Expected: passes

## End
";

    #[test]
    fn the_source_is_the_key_and_the_entries() {
        let found = RepoSource::Found {
            key: "github.com/renseck/greeter".to_owned(),
            path: "C:/h/x.json".to_owned(),
            entries: 1,
        };
        assert_eq!(repo_source(&found), "github.com/renseck/greeter (1 entry)");
        let missing = RepoSource::Missing {
            why: "no repo file".to_owned(),
        };
        assert_eq!(repo_source(&missing), "none (no repo file)");
    }

    #[test]
    fn the_class_line_names_the_entry() {
        let registry = Registry::with_builtins().unwrap_or_else(|e| panic!("{e}"));
        let plan = parse_plan(&registry, "p.md", PLAN.as_bytes(), Some("superpowers"))
            .unwrap_or_else(|d| panic!("{:?}", d.error_codes()))
            .plan;
        let text =
            r#"{ "schema": 1, "key": "k", "classes": { "pwsh -NoProfile -File t.ps1": "build" } }"#;
        let repo = RepoClasses::parse(text, "k.json", "k").unwrap_or_else(|e| panic!("{e}"));
        let classifier = DefaultClassifier::with_repo(Arc::default(), Arc::new(repo));
        let task = &plan.tasks[0];
        let action = &task.steps[0].actions[0];
        let (line, color) = class_line(&plan, task, action, &classifier, false);
        assert_eq!(line, "Build · repo file: pwsh -NoProfile -File t.ps1");
        assert_eq!(color, Token::Fg2);
        let (bare, _) = class_line(&plan, task, action, &DefaultClassifier::default(), false);
        assert_eq!(bare, "Destructive: `pwsh`");
    }
}
