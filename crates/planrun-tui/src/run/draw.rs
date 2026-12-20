//! Drawing the run view: the navigator, CHANGES or the viewed action, and the console or the
//! dock (docs/tui-design.md §6.C). The state it draws lives in the parent module.

use super::*;
use ratatui::style::{Color, Modifier};

use crate::draw::{Surface, body, fill, plan_regions};

impl Run {
    /// Draws the run view in `area`.
    pub fn draw(&self, buf: &mut Buffer, area: Rect, g: Glyphs) {
        let plan = self.plan();
        let (nav, upper, lower) = plan_regions(buf, area, tree::WIDTH);
        let n = plan.tasks.len();
        let at = self.current.map_or(0, |t| t + 1);
        let title = format!("task {at} of {n}");
        self.tree.draw(
            buf,
            nav,
            plan,
            &title,
            self.focus == 0,
            &|node| self.mark(node),
            g,
        );
        match &self.inspector {
            Inspector::Changes => self.draw_changes(buf, upper, g),
            Inspector::Action(p) => self.draw_viewed(buf, upper, *p, g),
            Inspector::Tree(files, untracked) => {
                self.draw_tree_diff(buf, upper, files, untracked, g)
            }
        }
        match &self.dock {
            _ if self.ending => draw_end(buf, lower, g),
            _ if self.prune.open => self.draw_prune(buf, lower, g),
            Some(dock) => dock.draw(buf, lower, plan, self.focus == 2, g),
            None => self.draw_console(buf, lower, g),
        }
    }

    /// `[v]`: the action in full, its planned diff or its block; the dock stays open (D90).
    fn draw_viewed(&self, buf: &mut Buffer, area: Rect, p: (usize, usize, usize), g: Glyphs) {
        let plan = self.plan();
        let Some(action) = self.action(p) else {
            return;
        };
        let line = plan.source.line_col(action.span.start).line;
        band(
            buf,
            area,
            Surface::Base,
            self.focus == 1,
            "ACTION",
            &format!("line {line} of the plan"),
            g,
        );
        let inner = body(area);
        let mut pen = Pen::new(buf, inner.x + 1, inner.y, inner.right(), g);
        pen.glyph(tree::kind_glyph(action), bold(tree::kind_color(action)))
            .gap(1);
        pen.text(&tree::label(plan, action), bold(Token::Fg));
        let rest = Rect::new(
            inner.x,
            inner.y + 1,
            inner.width,
            inner.height.saturating_sub(1),
        );
        if let Some(diff) = diff::planned(plan, &action.kind) {
            diff::header(buf, rest, &diff, ("PLANNED", Token::Fg2), "", g);
            let rows = Rect::new(
                rest.x,
                rest.y + 1,
                rest.width,
                rest.height.saturating_sub(1),
            );
            diff::draw_rows(buf, rows, &diff.rows, 0, g);
            return;
        }
        let body = match &action.kind {
            ActionKind::RunScript(s) | ActionKind::Commit(s) => plan.text(&s.body),
            ActionKind::Manual { text, .. } | ActionKind::Note { text } => plan.text(text),
            _ => "",
        };
        for (i, l) in body.lines().take(usize::from(rest.height)).enumerate() {
            let mut pen = Pen::new(
                buf,
                rest.x + 1,
                rest.y + u16::try_from(i).unwrap_or(0),
                rest.right(),
                g,
            );
            pen.text(&text::right(&(i + 1).to_string(), 4), fg(Token::Fg3))
                .gap(2)
                .text(l, fg(Token::Fg));
        }
    }

    /// `[d]`: the working tree against HEAD, and the untracked files.
    fn draw_tree_diff(
        &self,
        buf: &mut Buffer,
        area: Rect,
        files: &[FileDiff],
        untracked: &[String],
        g: Glyphs,
    ) {
        band(
            buf,
            area,
            Surface::Base,
            self.focus == 1,
            "DIFF",
            "git diff HEAD, and the untracked files",
            g,
        );
        let area = body(area);
        let mut y = area.y;
        for file in files {
            if y + 1 >= area.bottom() {
                return;
            }
            let header = Rect::new(area.x, y, area.width, 1);
            diff::header(buf, header, file, ("WORKING TREE", Token::Act), "", g);
            let n = u16::try_from(file.rows.len())
                .unwrap_or(u16::MAX)
                .min(area.bottom() - y - 1);
            diff::draw_rows(
                buf,
                Rect::new(area.x, y + 1, area.width, n),
                &file.rows,
                0,
                g,
            );
            y += n + 1;
        }
        for path in untracked {
            if y >= area.bottom() {
                return;
            }
            Pen::new(buf, area.x + 1, y, area.right(), g)
                .text("?? ", fg(Token::Warn))
                .text(path, fg(Token::Fg));
            y += 1;
        }
        if files.is_empty() && untracked.is_empty() {
            Pen::new(buf, area.x + 1, y, area.right(), g)
                .text("no changes against HEAD", fg(Token::Fg2));
        }
    }

    fn draw_changes(&self, buf: &mut Buffer, area: Rect, g: Glyphs) {
        let task = self
            .current
            .map(|t| self.plan().tasks[t].id.raw.to_string());
        let n = self.changes.len();
        let detail = match &task {
            Some(id) => format!(
                "task {id} {} {n} file{}",
                g.get(Glyph::Dot),
                if n == 1 { "" } else { "s" }
            ),
            None => String::new(),
        };
        band(
            buf,
            area,
            Surface::Base,
            self.focus == 1,
            "CHANGES",
            &detail,
            g,
        );
        if n == 0 {
            return;
        }
        let area = body(area);
        let shown: Vec<FileDiff> = self
            .changes
            .iter()
            .map(|planned| {
                self.on_disk
                    .iter()
                    .find(|d| d.path == planned.path)
                    .cloned()
                    .unwrap_or_else(|| planned.clone())
            })
            .collect();
        let mut pen = Pen::new(buf, area.x + 1, area.y, area.right(), g);
        for (i, f) in shown.iter().enumerate() {
            let (add, del) = f.counts();
            let style = if i == self.file {
                bold(Token::Fg)
            } else {
                fg(Token::Fg2)
            };
            pen.text(&f.path, style).gap(1);
            if add > 0 {
                pen.text(&format!("+{add}"), fg(Token::Fg2)).gap(1);
            }
            if del > 0 {
                pen.text(&format!("{}{del}", g.get(Glyph::Delete)), fg(Token::Fg2))
                    .gap(1);
            }
            pen.gap(2);
        }
        hrule(buf, area.x, area.right(), area.y + 1, g);
        let file = &shown[self.file.min(n - 1)];
        let header = Rect::new(
            area.x,
            area.y + 2,
            area.width,
            area.height.saturating_sub(2),
        );
        let chip = self.chip(&file.path);
        let detail = match chip.0 {
            "APPLIED" => "on disk, not committed",
            "COMMITTED" => "in HEAD",
            _ => "not written yet",
        };
        diff::header(buf, header, file, chip, detail, g);
        let rows = Rect::new(
            header.x,
            header.y + 1,
            header.width,
            header.height.saturating_sub(1),
        );
        diff::draw_rows(buf, rows, &file.rows, 0, g);
    }

    fn draw_console(&self, buf: &mut Buffer, area: Rect, g: Glyphs) {
        band(buf, area, Surface::Well, self.focus == 2, "CONSOLE", "", g);
        let mut pen = Pen::new(buf, area.x + 13, area.y, area.right(), g);
        for (i, name) in ["all", "events", "output", "verify", "warnings"]
            .iter()
            .enumerate()
        {
            let on_ = usize::from(self.filter) == i + 1;
            let style = if on_ {
                bold(Token::Act)
            } else {
                fg(Token::Fg3)
            };
            pen.text(name, style).gap(3);
        }
        let follow = if self.follow {
            format!("{} following", g.get(Glyph::Follow))
        } else {
            "f follows".to_owned()
        };
        Pen::new(buf, area.x, area.y, area.right().saturating_sub(1), g)
            .right(&format!("t times    {follow}"), fg(Token::Fg3));
        let area = body(area);
        let lines = self.shown();
        let live = self.active() && self.dock.is_none();
        let height = usize::from(area.height.saturating_sub(u16::from(live)));
        let end = if self.follow {
            lines.len()
        } else {
            (self.scroll + 1).min(lines.len())
        };
        let start = end.saturating_sub(height);
        for (i, line) in lines[start..end].iter().enumerate() {
            let y = area.y + u16::try_from(i).unwrap_or(0);
            let mut pen = Pen::new(buf, area.x + 1, y, area.right(), g);
            if self.times {
                pen.text(&clock(line.at), fg(Token::Fg3)).gap(2);
            }
            self.draw_line(&mut pen, line, g);
        }
        if live {
            let y = area.y + u16::try_from(end - start).unwrap_or(0);
            let running = self
                .acts
                .values()
                .filter_map(|a| match a {
                    Act::Running(s) => Some(*s),
                    _ => None,
                })
                .max();
            let mut pen = Pen::new(buf, area.x + 1, y, area.right(), g);
            pen.glyph(Glyph::Spin(self.frame), bold(Token::Act)).gap(1);
            let what = match running {
                Some(_) => "running".to_owned(),
                None => "working".to_owned(),
            };
            pen.text(
                &format!("{what} {} {}", g.get(Glyph::Dot), self.assumed.describe()),
                fg(Token::Fg2),
            );
        }
    }
}

impl Run {
    /// One console line after its time (D98): a task's separator, a command, output under its
    /// gutter, or an event's glyph and text.
    fn draw_line(&self, pen: &mut Pen<'_>, line: &Line, g: Glyphs) {
        let rule = g.get(Glyph::HRule);
        match line.label {
            Label::Task => {
                pen.text(&rule.repeat(2), fg(Token::Rule)).gap(1);
                pen.text(&line.id, bold(Token::Meta)).gap(1);
                pen.text(&line.text, bold(Token::Fg)).gap(1);
                let end = line.task.map(|t| task_end(self, t)).unwrap_or_default();
                for (s, color) in &end {
                    pen.text(s, fg(*color)).gap(1);
                }
                let n = pen.room();
                pen.text(&rule.repeat(n), fg(Token::Rule));
            }
            Label::Run => {
                pen.text(&line.text, fg(Token::Act));
            }
            Label::Out => {
                pen.glyph(Glyph::VRule, fg(Token::Rule)).gap(1);
                output(pen, line, Token::Fg);
            }
            Label::Err => {
                pen.glyph(Glyph::Select, fg(Token::Warn)).gap(1);
                output(pen, line, Token::Warn);
            }
            _ => {
                let (glyph, color) = line.glyph;
                pen.glyph(glyph, bold(color)).gap(1);
                if !line.id.is_empty() {
                    pen.text(&line.id, fg(Token::Meta)).gap(1);
                }
                let color = if line.warning {
                    Token::Warn
                } else {
                    Token::Fg2
                };
                pen.text(&line.text, fg(color));
            }
        }
    }
}

/// Output's spans in their styles, on `base` where they name no foreground (D124).
fn output(pen: &mut Pen<'_>, line: &Line, base: Token) {
    let runs: Vec<(&str, Style)> = line
        .spans
        .iter()
        .map(|s| (s.text.as_str(), ansi_style(&s.style, base)))
        .collect();
    pen.runs(&runs);
}

/// An SGR style on the theme: the 16 named colours become tokens, indexed and RGB colours stay.
pub(crate) fn ansi_style(a: &ansi::AnsiStyle, base: Token) -> Style {
    let mut style = Style::new().fg(a.fg.map_or(base.color(), ansi_color));
    if let Some(bg) = a.bg {
        style = style.bg(ansi_color(bg));
    }
    let flags = [
        (a.bold, Modifier::BOLD),
        (a.dim, Modifier::DIM),
        (a.italic, Modifier::ITALIC),
        (a.underline, Modifier::UNDERLINED),
        (a.inverse, Modifier::REVERSED),
    ];
    for (on, modifier) in flags {
        if on {
            style = style.add_modifier(modifier);
        }
    }
    style
}

fn ansi_color(c: ansi::AnsiColor) -> Color {
    match c {
        ansi::AnsiColor::Named(n) => named(n).color(),
        ansi::AnsiColor::Indexed(n) => Color::Indexed(n),
        ansi::AnsiColor::Rgb(r, g, b) => Color::Rgb(r, g, b),
    }
}

/// The theme's token for a named colour (0–7 normal, 8–15 bright).
fn named(n: u8) -> Token {
    match n % 8 {
        0 => Token::Fg3,
        1 => Token::Err,
        2 => Token::Ok,
        3 => Token::Warn,
        4 | 6 => Token::Act,
        5 => Token::Meta,
        _ if n == 15 => Token::Fg,
        _ => Token::Fg2,
    }
}

impl Run {
    /// The prune prompt (D125): the plan's executed scratch clones, their size, `y` and `n`.
    fn draw_prune(&self, buf: &mut Buffer, area: Rect, g: Glyphs) {
        let surface = Surface::Well;
        fill(buf, area, on(Token::Fg, surface.bg()));
        fill(
            buf,
            Rect::new(area.x, area.y, area.width, 1),
            on(Token::Fg, surface.band()),
        );
        let mut pen = Pen::new(buf, area.x, area.y, area.right(), g);
        pen.glyph(Glyph::Band, fg(Token::Warn)).gap(1);
        pen.glyph(Glyph::Waiting, bold(Token::Warn)).gap(1);
        pen.text("PRUNE SCRATCH CLONES", bold(Token::Warn)).gap(2);
        pen.text("the run completed", fg(Token::Fg2));
        let stem = self
            .path
            .file_stem()
            .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
        let n = self.prune.clones.len();
        let question = format!(
            "Prune {n} scratch clones of {stem} ({})?",
            self.prune.size()
        );
        let right = area.right().saturating_sub(1);
        Pen::new(buf, area.x + 2, area.y + 2, right, g).text(&question, bold(Token::Fg));
        let last = area.bottom().saturating_sub(4);
        for (i, clone) in self.prune.clones.iter().enumerate() {
            let y = area.y + 3 + u16::try_from(i).unwrap_or(u16::MAX);
            if y >= last {
                break;
            }
            let line = format!(
                "{}  {}",
                clone.scratch.dir.display(),
                scratch::megabytes(clone.bytes)
            );
            Pen::new(buf, area.x + 4, y, right, g).text(&line, fg(Token::Fg2));
        }
        let y = area.bottom().saturating_sub(3);
        let mut pen = Pen::new(buf, area.x + 2, y, area.right(), g);
        pen.chip("y", "prune").gap(3).chip("n", "keep");
    }
}

/// The Ctrl-C confirm (D91): planrun ends as an interrupt ends it; resume goes on.
fn draw_end(buf: &mut Buffer, area: Rect, g: Glyphs) {
    let surface = Surface::Well;
    fill(buf, area, on(Token::Fg, surface.bg()));
    fill(
        buf,
        Rect::new(area.x, area.y, area.width, 1),
        on(Token::Fg, surface.band()),
    );
    let mut pen = Pen::new(buf, area.x, area.y, area.right(), g);
    pen.glyph(Glyph::Band, fg(Token::Warn)).gap(1);
    pen.glyph(Glyph::Waiting, bold(Token::Warn)).gap(1);
    pen.text("END PLANRUN", bold(Token::Warn)).gap(2);
    pen.text("ctrl+c", fg(Token::Fg2));
    let lines = [
        "planrun ends now, as an interrupt ends it: every session's process tree is killed,",
        "the running block stops mid-way, and no run-end is written.",
        "`planrun resume` (or History, F4) goes on from the journal.",
    ];
    for (i, l) in lines.iter().enumerate() {
        Pen::new(
            buf,
            area.x + 2,
            area.y + 2 + u16::try_from(i).unwrap_or(0),
            area.right().saturating_sub(1),
            g,
        )
        .text(l, fg(Token::Fg2));
    }
    let y = area.bottom().saturating_sub(3);
    let mut pen = Pen::new(buf, area.x + 2, y, area.right(), g);
    pen.chip("y", "end planrun now")
        .gap(3)
        .chip("n", "keep running");
}
