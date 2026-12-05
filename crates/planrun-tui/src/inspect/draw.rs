//! Drawing the plan view in Inspect mode: the navigator, ACTION and DRY RUN, and the policy
//! picker (docs/tui-design.md §6.B). The state it draws lives in the parent module.

use planrun_exec::devready::has_pwsh_script;

use super::*;
use crate::draw::{Surface, plan_regions};

impl Inspect {
    /// Draws the plan view in `area`.
    pub fn draw(&self, buf: &mut Buffer, area: Rect, rel: &str, g: Glyphs) {
        let plan = self.plan();
        let (nav, upper, lower) = plan_regions(buf, area, tree::WIDTH);
        let n = plan.tasks.len();
        let title = format!("{n} task{}", if n == 1 { "" } else { "s" });
        self.tree.draw(
            buf,
            nav,
            plan,
            &title,
            self.focus == Focus::Tree,
            &|node| self.mark(node),
            g,
        );
        self.draw_action(buf, upper, rel, g);
        if self.picking {
            self.draw_picker(buf, lower, g);
        } else {
            self.draw_dry(buf, lower, g);
        }
    }

    fn draw_action(&self, buf: &mut Buffer, area: Rect, rel: &str, g: Glyphs) {
        let plan = self.plan();
        let Some(node) = self.tree.current(plan) else {
            band(buf, area, Surface::Base, false, "ACTION", "", g);
            return;
        };
        let line = |span: planrun_model::Span| plan.source.line_col(span.start).line;
        let (title, detail, place) = match node {
            Node::Task(t) => (
                "TASK",
                plan.tasks[t].id.raw.to_string(),
                line(plan.tasks[t].span),
            ),
            Node::Step(t, s) => (
                "STEP",
                step_name(plan, t, s, g),
                line(plan.tasks[t].steps[s].span),
            ),
            Node::Action(t, s, a) => {
                let step = &plan.tasks[t].steps[s];
                let number = step
                    .number
                    .map_or_else(|| g.get(Glyph::Dot).to_owned(), |n| n.to_string());
                let detail = format!("{} of {} in step {number}", a + 1, step.actions.len());
                ("ACTION", detail, line(step.actions[a].span))
            }
        };
        band(
            buf,
            area,
            Surface::Base,
            self.focus == Focus::Action,
            title,
            &detail,
            g,
        );
        Pen::new(buf, area.x, area.y, area.right().saturating_sub(1), g)
            .right(&format!("{rel}:{place}"), fg(Token::Fg3));
        let body = Rect::new(
            area.x + 2,
            area.y + 2,
            area.width.saturating_sub(3),
            area.height.saturating_sub(2),
        );
        match node {
            Node::Action(t, s, a) => self.draw_action_body(buf, body, t, s, a, g),
            Node::Step(t, s) => self.draw_step_body(buf, body, t, s, g),
            Node::Task(t) => self.draw_task_body(buf, body, t, g),
        }
    }

    fn draw_action_body(
        &self,
        buf: &mut Buffer,
        area: Rect,
        t: usize,
        s: usize,
        a: usize,
        g: Glyphs,
    ) {
        let plan = self.plan();
        let task = &plan.tasks[t];
        let action = &task.steps[s].actions[a];
        let right = area.right();
        let mut y = area.y;
        let mut pen = Pen::new(buf, area.x, y, right, g);
        pen.glyph(tree::kind_glyph(action), bold(tree::kind_color(action)))
            .gap(1);
        pen.text(kind_name(action), bold(Token::Fg));
        if let Some(path) = planrun_exec::handler::file_path(&action.kind) {
            pen.gap(2).text(&path.to_string(), bold(Token::Fg));
        }
        y += 2;
        let label = |buf: &mut Buffer, y: u16, name: &str| -> u16 {
            let mut pen = Pen::new(buf, area.x, y, right, g);
            pen.cell(name, 9, fg(Token::Fg3));
            pen.x
        };
        let decision = self.decision(t, s, a);
        let x = label(buf, y, "class");
        let (class_text, class_color) =
            class_line(plan, task, action, &self.classifier, self.classes_pending);
        Pen::new(buf, x, y, right, g).text(&class_text, fg(class_color));
        y += 1;
        let x = label(buf, y, "policy");
        Pen::new(buf, x, y, right, g).text(&policy_line(action, decision), fg(Token::Fg2));
        y += 1;
        let x = label(buf, y, "dry run");
        let mut pen = Pen::new(buf, x, y, right, g);
        match self.report(t, s, a) {
            Some(report) => verdict(&mut pen, &report.outcome, g),
            None => {
                pen.glyph(Glyph::Background, fg(Token::Fg2))
                    .text(" running", fg(Token::Fg2));
            }
        }
        y += 2;
        let rest = Rect::new(
            area.x.saturating_sub(1),
            y,
            area.width + 1,
            area.bottom().saturating_sub(y),
        );
        if rest.height == 0 {
            return;
        }
        if let Some(diff) = diff::planned(plan, &action.kind) {
            self.draw_diff(buf, rest, &diff, g);
            return;
        }
        let body = match &action.kind {
            ActionKind::RunScript(script) | ActionKind::Commit(script) => plan.text(&script.body),
            ActionKind::Manual { text, .. } | ActionKind::Note { text } => plan.text(text),
            _ => "",
        };
        for (i, l) in body
            .lines()
            .skip(self.action_top)
            .take(usize::from(rest.height))
            .enumerate()
        {
            let y = rest.y + u16::try_from(i).unwrap_or(0);
            let mut pen = Pen::new(buf, rest.x + 1, y, rest.right(), g);
            pen.text(
                &crate::text::right(&(i + 1 + self.action_top).to_string(), 4),
                fg(Token::Fg3),
            );
            pen.gap(2).text(l, fg(Token::Fg));
        }
    }

    fn draw_diff(&self, buf: &mut Buffer, area: Rect, diff: &FileDiff, g: Glyphs) {
        diff::header(buf, area, diff, ("PLANNED", Token::Fg2), "", g);
        let rows = Rect::new(
            area.x,
            area.y + 1,
            area.width,
            area.height.saturating_sub(1),
        );
        diff::draw_rows(buf, rows, &diff.rows, self.action_top, g);
    }

    fn draw_step_body(&self, buf: &mut Buffer, area: Rect, t: usize, s: usize, g: Glyphs) {
        let plan = self.plan();
        let step = &plan.tasks[t].steps[s];
        let mut y = area.y;
        let title = step.title.as_ref().map_or("", |t| plan.text(t));
        Pen::new(buf, area.x, y, area.right(), g).text(title, bold(Token::Fg));
        y += 2;
        for (a, action) in step.actions.iter().enumerate() {
            if y >= area.bottom() {
                break;
            }
            let mark = self.mark(Node::Action(t, s, a));
            let mut pen = Pen::new(buf, area.x, y, area.right(), g);
            pen.glyph(mark.glyph, bold(mark.color)).gap(1);
            pen.glyph(tree::kind_glyph(action), bold(tree::kind_color(action)))
                .gap(1);
            pen.cell(&tree::label(plan, action), 48, fg(Token::Fg2))
                .gap(1);
            pen.text(&mark.tag, fg(mark.tag_color));
            y += 1;
        }
    }

    fn draw_task_body(&self, buf: &mut Buffer, area: Rect, t: usize, g: Glyphs) {
        let plan = self.plan();
        let task = &plan.tasks[t];
        let mut y = area.y;
        Pen::new(buf, area.x, y, area.right(), g).text(plan.text(&task.title), bold(Token::Fg));
        y += 2;
        Pen::new(buf, area.x, y, area.right(), g).text("FILES", bold(Token::Fg3));
        y += 1;
        if task.manifest.entries.is_empty() {
            Pen::new(buf, area.x, y, area.right(), g)
                .text("no manifest: every file action asks (D50)", fg(Token::Fg2));
            y += 1;
        }
        for entry in &task.manifest.entries {
            if y >= area.bottom() {
                return;
            }
            let mut pen = Pen::new(buf, area.x, y, area.right(), g);
            pen.cell(
                &format!("{:?}", entry.change).to_lowercase(),
                10,
                fg(Token::Fg3),
            );
            pen.text(&entry.path.to_string(), fg(Token::Fg));
            if entry.origin == PathOrigin::Bare {
                pen.gap(2).text("bare: never in scope", fg(Token::Warn));
            }
            y += 1;
        }
        let Some(report) = self.dry.value().and_then(|d| d.tasks.get(t)) else {
            return;
        };
        y += 1;
        for f in &report.manifest {
            if y >= area.bottom() {
                return;
            }
            let (glyph, color) = finding_mark(f);
            let mut pen = Pen::new(buf, area.x, y, area.right(), g);
            pen.glyph(glyph, bold(color))
                .gap(1)
                .text(f.code, fg(Token::Fg))
                .gap(2)
                .text(&f.message, fg(Token::Fg2));
            y += 1;
        }
    }

    fn draw_dry(&self, buf: &mut Buffer, area: Rect, g: Glyphs) {
        band(
            buf,
            area,
            Surface::Well,
            self.focus == Focus::DryRun,
            "DRY RUN",
            &format!(
                "advisory {} preflight decides at run time",
                g.get(Glyph::Dot)
            ),
            g,
        );
        let Some(dry) = self.dry.value() else {
            let text = match &self.dry {
                Bg::Failed(e) | Bg::Unavailable(e) => e.clone(),
                _ => format!("{} running", g.get(Glyph::Background)),
            };
            Pen::new(buf, area.x + 2, area.y + 2, area.right(), g).text(&text, fg(Token::Fg2));
            return;
        };
        let lines = self.dry_lines(dry, g);
        let counts = band_counts(&lines, g);
        let mut pen = Pen::new(buf, area.x, area.y, area.right().saturating_sub(1), g);
        let w: usize = counts.iter().map(|(s, _)| crate::text::width(s)).sum();
        pen.to(area
            .right()
            .saturating_sub(1 + u16::try_from(w).unwrap_or(0)));
        for (s, color) in &counts {
            pen.text(s, fg(*color));
        }
        let inner = crate::draw::body(area);
        for (i, line) in lines
            .iter()
            .skip(self.dry_top)
            .take(usize::from(inner.height))
            .enumerate()
        {
            let y = inner.y + u16::try_from(i).unwrap_or(0);
            match line {
                DryLine::Section(title) => {
                    crate::draw::section(buf, inner, y, title, &[], g);
                }
                DryLine::Row(row) => {
                    let mut pen = Pen::new(buf, inner.x + 1, y, inner.right(), g);
                    pen.glyph(row.glyph, bold(row.color)).gap(1);
                    pen.cell(&row.task, 7, fg(Token::Meta));
                    pen.cell(&row.what, 34, fg(Token::Fg)).gap(1);
                    pen.text(&row.why, fg(row.why_color));
                }
                DryLine::Note(text) => {
                    Pen::new(buf, inner.x + 1, y, inner.right(), g).text(text, fg(Token::Fg3));
                }
                DryLine::Summary(summary) => {
                    let mut pen = Pen::new(buf, inner.x + 1, y, inner.right(), g);
                    for (i, (s, color)) in summary.parts(g).iter().enumerate() {
                        if i > 0 {
                            pen.text(&format!(" {} ", g.get(Glyph::Dot)), fg(Token::Fg3));
                        }
                        pen.text(s, fg(*color));
                    }
                }
            }
        }
    }

    /// DRY RUN's lines, grouped (D98): errors, what needs you, warnings, then one summary line
    /// for what simulates cleanly, what is skipped and what is not simulated.
    fn dry_lines(&self, dry: &DryRun, g: Glyphs) -> Vec<DryLine> {
        let plan = self.plan();
        let mut groups: [Vec<DryRow>; 3] = [Vec::new(), Vec::new(), Vec::new()];
        let (mut clean, mut skipped, mut other) = (0, 0, 0);
        let finding = |task: String, f: &Finding| -> (usize, DryRow) {
            let (glyph, color) = finding_mark(f);
            let why_color = if f.is_error() { Token::Err } else { Token::Fg2 };
            let at = if f.is_error() { 0 } else { 2 };
            let row = DryRow {
                glyph,
                color,
                task,
                what: f.code.to_owned(),
                why: f.message.clone(),
                why_color,
            };
            (at, row)
        };
        for f in &dry.start {
            let (at, row) = finding(String::new(), f);
            groups[at].push(row);
        }
        for report in &dry.tasks {
            let task = &plan.tasks[report.task];
            for f in &report.manifest {
                let (at, row) = finding(task.id.raw.to_string(), f);
                groups[at].push(row);
            }
            for r in &report.actions {
                if matches!(r.action.kind, ActionKind::Note { .. }) {
                    continue;
                }
                let step = &task.steps[r.step];
                let a = step
                    .actions
                    .iter()
                    .position(|x| x.span == r.action.span)
                    .unwrap_or(0);
                let decision = self.decision(report.task, r.step, a);
                let at = match group(&r.outcome, decision) {
                    Group::Errors => 0,
                    Group::NeedsYou => 1,
                    Group::Warnings => 2,
                    Group::Clean => {
                        clean += 1;
                        continue;
                    }
                    Group::Skipped => {
                        skipped += 1;
                        continue;
                    }
                    Group::Other => {
                        other += 1;
                        continue;
                    }
                };
                let (glyph, color) = match (at, &r.action.kind) {
                    (0, _) => (Glyph::Failed, Token::Err),
                    (2, _) => (Glyph::Warning, Token::Warn),
                    (_, ActionKind::Manual { .. }) => (Glyph::Manual, Token::Warn),
                    _ => (Glyph::Waiting, Token::Warn),
                };
                let (why, why_color) = dry_text(&r.outcome, decision);
                let why_color = match (at, decision) {
                    (0, _) | (_, Decision::TypedYes) => Token::Err,
                    _ if why_color == Token::Err => Token::Err,
                    _ => Token::Fg2,
                };
                groups[at].push(DryRow {
                    glyph,
                    color,
                    task: task.id.raw.to_string(),
                    what: format!(
                        "{} {}",
                        g.get(tree::kind_glyph(&r.action)),
                        tree::label(plan, &r.action)
                    ),
                    why,
                    why_color,
                });
            }
        }
        let mut lines = Vec::new();
        for (title, rows) in ["ERRORS", "NEEDS YOU", "WARNINGS"].into_iter().zip(groups) {
            if rows.is_empty() {
                continue;
            }
            lines.push(DryLine::Section(title));
            lines.extend(rows.into_iter().map(DryLine::Row));
        }
        let summary = Summary {
            clean,
            skipped,
            other,
            no_dirt: dry.start.is_empty(),
        };
        if !summary.parts(g).is_empty() {
            lines.push(DryLine::Summary(summary));
        }
        if has_pwsh_script(plan) {
            let source = devready_source(self.classifier.devready().source());
            lines.push(DryLine::Note(format!("DevReady classes: {source}")));
            let repo = repo_source(self.classifier.repo().source());
            lines.push(DryLine::Note(format!("Repo classes: {repo}")));
            for entry in self.classifier.inert() {
                lines.push(DryLine::Note(entry.ignored()));
            }
        }
        lines
    }

    fn draw_picker(&self, buf: &mut Buffer, area: Rect, g: Glyphs) {
        band(
            buf,
            area,
            Surface::Well,
            true,
            "POLICY",
            "assumed for the tags above, and for R",
            g,
        );
        let mut y = area.y + 2;
        let rows = [
            ("r", "read", self.assumed.auto.contains(&PolicyClass::Read)),
            (
                "b",
                "build",
                self.assumed.auto.contains(&PolicyClass::Build),
            ),
            (
                "m",
                "modify",
                self.assumed.auto.contains(&PolicyClass::Modify),
            ),
            ("e", "run expected failures", self.assumed.expected),
        ];
        for (key, name, on_) in rows {
            let mut pen = Pen::new(buf, area.x + 2, y, area.right(), g);
            pen.chip(key, "").gap(1);
            let (glyph, color) = if on_ {
                (Glyph::Done, Token::Act)
            } else {
                (Glyph::Pending, Token::Fg3)
            };
            pen.glyph(glyph, bold(color))
                .gap(1)
                .text(name, fg(Token::Fg));
            if key != "e" {
                pen.gap(2).text("runs without asking", fg(Token::Fg3));
            }
            y += 1;
        }
        y += 1;
        Pen::new(buf, area.x + 2, y, area.right(), g).text(
            "Destructive scripts always need a typed yes (D69).",
            fg(Token::Fg2),
        );
        Pen::new(buf, area.x + 2, y + 1, area.right(), g).text(
            &format!(
                "--auto {}",
                if self.assumed.auto.is_empty() {
                    "(none)".to_owned()
                } else {
                    self.assumed.auto_words()
                }
            ),
            fg(Token::Meta),
        );
    }
}

/// One line of DRY RUN.
#[derive(Debug, Clone, PartialEq, Eq)]
enum DryLine {
    /// A group's title.
    Section(&'static str),
    /// An action or a finding.
    Row(DryRow),
    /// The one line for the rest.
    Summary(Summary),
    /// A plain line after it: where the DevReady classes came from.
    Note(String),
}

/// What the summary line counts.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Summary {
    clean: usize,
    skipped: usize,
    other: usize,
    no_dirt: bool,
}

impl Summary {
    /// Its parts, zeros left out.
    fn parts(&self, g: Glyphs) -> Vec<(String, Token)> {
        let mut parts = Vec::new();
        if self.clean > 0 {
            let s = format!("{} {} simulate cleanly", g.get(Glyph::Done), self.clean);
            parts.push((s, Token::Ok));
        }
        if self.skipped > 0 {
            let s = format!("{} {} skipped", g.get(Glyph::Skipped), self.skipped);
            parts.push((s, Token::Fg3));
        }
        if self.other > 0 {
            parts.push((format!("{} not simulated", self.other), Token::Fg3));
        }
        if self.no_dirt {
            parts.push(("no dirt in the plan's paths".to_owned(), Token::Fg2));
        }
        parts
    }
}

/// A row of a group: glyph, task id, what, why.
#[derive(Debug, Clone, PartialEq, Eq)]
struct DryRow {
    glyph: Glyph,
    color: Token,
    task: String,
    what: String,
    why: String,
    why_color: Token,
}

/// Where an action goes in DRY RUN (D98).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Group {
    /// It would fail.
    Errors,
    /// It would ask, need a typed yes, or wait.
    NeedsYou,
    /// Its result depends on something that did not run.
    Warnings,
    /// It simulates cleanly and runs on its own.
    Clean,
    /// The policy skips it.
    Skipped,
    /// Not simulated, and nothing to decide: a `Generated` check, a script under `auto`.
    Other,
}

/// The group of an action with `outcome` under `decision`.
fn group(outcome: &Outcome, decision: Decision) -> Group {
    match (outcome, decision) {
        (Outcome::Failed(_), _) => Group::Errors,
        (Outcome::Depends(_), _) => Group::Warnings,
        (_, Decision::Skip(_)) => Group::Skipped,
        (Outcome::WouldAsk(_) | Outcome::Waits, _) => Group::NeedsYou,
        (_, Decision::Ask(_) | Decision::AskUnscoped | Decision::TypedYes | Decision::Wait) => {
            Group::NeedsYou
        }
        (Outcome::Ok(_), _) => Group::Clean,
        _ => Group::Other,
    }
}

/// The band's counts: `✕ n · ✓ n · ! n` (errors, clean simulations, warnings), zeros left out.
fn band_counts(lines: &[DryLine], g: Glyphs) -> Vec<(String, Token)> {
    let mut group = "";
    let (mut errors, mut warnings) = (0, 0);
    let mut clean = 0;
    for line in lines {
        match line {
            DryLine::Section(title) => group = title,
            DryLine::Row(_) if group == "ERRORS" => errors += 1,
            DryLine::Row(_) if group == "WARNINGS" => warnings += 1,
            DryLine::Row(_) | DryLine::Note(_) => {}
            DryLine::Summary(summary) => clean = summary.clean,
        }
    }
    let mut out = Vec::new();
    for (n, glyph, color) in [
        (errors, Glyph::Failed, Token::Err),
        (clean, Glyph::Done, Token::Ok),
        (warnings, Glyph::Warning, Token::Warn),
    ] {
        if n == 0 {
            continue;
        }
        if !out.is_empty() {
            out.push((format!(" {} ", g.get(Glyph::Dot)), Token::Fg3));
        }
        out.push((format!("{} {n}", g.get(glyph)), color));
    }
    out
}

fn verdict(pen: &mut Pen<'_>, outcome: &Outcome, _g: Glyphs) {
    match outcome {
        Outcome::Ok(effect) => {
            pen.glyph(Glyph::Done, fg(Token::Ok)).gap(1).text(
                &format!("{effect} {} simulates cleanly", _g.get(Glyph::Dot)),
                fg(Token::Fg2),
            );
        }
        Outcome::WouldAsk(effect) => {
            pen.glyph(Glyph::Dot, fg(Token::Fg3)).gap(1).text(
                &format!("{effect} {} would ask (unscoped)", _g.get(Glyph::Dot)),
                fg(Token::Fg2),
            );
        }
        Outcome::Failed(f) => {
            pen.glyph(Glyph::Failed, fg(Token::Err))
                .gap(1)
                .text(&format!("{}: {}", f.code, f.message), fg(Token::Err));
        }
        Outcome::Depends(f) => {
            pen.glyph(Glyph::Warning, fg(Token::Warn))
                .gap(1)
                .text(&f.message, fg(Token::Warn));
        }
        Outcome::NotRun => {
            pen.glyph(Glyph::Dot, fg(Token::Fg3))
                .gap(1)
                .text("not run in a dry run", fg(Token::Fg2));
        }
        Outcome::NotChecked => {
            pen.glyph(Glyph::Dot, fg(Token::Fg3))
                .gap(1)
                .text("not checked: its script did not run", fg(Token::Fg2));
        }
        Outcome::Waits => {
            pen.glyph(Glyph::Dot, fg(Token::Fg3))
                .gap(1)
                .text("waits for you", fg(Token::Fg2));
        }
        Outcome::Shown => {
            pen.glyph(Glyph::Dot, fg(Token::Fg3))
                .gap(1)
                .text("shown", fg(Token::Fg2));
        }
    }
}

#[cfg(test)]
#[path = "draw_tests.rs"]
mod tests;
