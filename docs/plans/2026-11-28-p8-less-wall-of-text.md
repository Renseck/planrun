# planrun P8 — Less wall-of-text

**Goal:** the plan view reads as regions, not as one grid of text (D98, amending D84 and D89): every region fills its own surface with gut gaps where the hairlines were, the navigator shows its hierarchy by weight and colour and tags only what adds something, the console groups by task with glyphs instead of labels and hides its times until `t`, the dry run lists what needs you first, the header holds the view tabs and the footer is one row. The only new behaviour is `t`. Design: `docs/superpowers/specs/2026-11-28-p8-less-wall-of-text-design.md` (reviewed by Rens, its rulings folded in).

- **P8-T1** (planrun-tui): `run`, `inspect` and `dock` keep their state; their drawing moves to `draw` children, unchanged.
- **P8-T2** (planrun-tui): the tokens `side`, `sideband`, `well`, `wellband`, `gut`; every region on its surface, gut gaps, a blank row under each band.
- **P8-T3** (planrun-tui): task id meta, title fg, steps fg2, actions fg3; a blank row between tasks; tags only where they add something, `gate shut`.
- **P8-T4** (planrun-tui): task separators, event glyphs, `$` commands, `│`/`▌` output gutters; `t` toggles the times.
- **P8-T5** (planrun-tui): ERRORS, NEEDS YOU, WARNINGS, one summary line; the band counts `✕ n · ✓ n · ! n`.
- **P8-T6** (planrun-tui): `Plans  Plan  History` tabs after PLANRUN; one footer row of `key label`, `? all keys` last; the plans directory in the Plans band.
- **P8-T7** (docs): D98 (amends D84, D89); docs/tui-design.md §1–§8, §11; the crate README's check list; architecture §7.1; the roadmap's P8 and P9.

**Base:** the commit that adds this plan and its spec, on top of `b92699f` (`Handover`); at `af5c72f` fmt, clippy (with and without `e2e`), `cargo test` with `PLANRUN_REQUIRE_SHELLS=1` (36 `test result: ok` lines, 346 tests) and the `e2e` test pass. After P8-T7: 36 lines, 355 tests. Execute from the commit of this plan. Gate per task: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo clippy -p planrun-cli --all-targets --features e2e -- -D warnings`, `cargo test`, `cargo test -p planrun-cli --features e2e --test run`, with `PLANRUN_REQUIRE_SHELLS=1` (D82).

**Shell and environment:** PowerShell 7 on Windows; Rust 1.95.0 (stable); git on `PATH`; pwsh 7 and Git for Windows (D63). No new crate, no change outside `crates/planrun-tui` and `docs/`.

**Before P8-T1:** this plan and its spec committed, and a clean `git status --porcelain`. To run the plan with planrun itself, run a copy outside `target/`, since every gate builds `target/debug/planrun.exe`: `cargo build --release`, `Copy-Item target/release/planrun.exe $env:TEMP\planrun-p8.exe`, then `& $env:TEMP\planrun-p8.exe run p8 --auto read,build,modify`. Every commit asks to confirm its prose expectation: **answer `y`, not `q`** (the handover's item 15). The real plans stay in `tests/corpus/local/` (D16); this plan quotes none of them, and its tests use the synthetic assay plan only.

**How this plan was verified:** every task was built in a scratch clone of `b92699f` plus the spec, outside this repository (`core.autocrlf=false`), one commit per task. At each commit the gate passes, and so does the task's targeted command; the summary lines below come from those runs. `cargo clippy --all-targets --target x86_64-unknown-linux-gnu -- -D warnings` passed on P8-T7's tree. At P8-T6 the first `cargo test` died on a rustc access violation (a release build ran beside it); it passed when run again at that commit, as did the `e2e` test. Every changed snapshot was read against the spec before it was pinned; each task's goal says what changed in them. The plan was generated from that history (full contents from `git show`, exact diffs from `git diff`, blob ids from `git rev-parse`), `planrun check` passes on it, and `planrun run --dry-run` on a fresh clone of the base reports every diff's result blob as the verified one. It was **not** replayed by planrun.

## Stated decisions made while building

Where the build departs from the spec, or settles what the spec left open:

1. **The split (P8-T1) is child modules**, `run/draw.rs`, `inspect/draw.rs`, `dock/draw.rs`, each `use super::*` plus its own `impl` block, so the drawing keeps reaching the state's private fields and helpers without a visibility change. The parent modules keep their imports, which the children use through the glob.
2. **`draw::band` fills the whole panel** with its surface and the band row with the band colour; text drawn on the band afterwards sets no background. That is why `Pen::chip` loses its band parameter and the band rows' `on(…, Bg1)` styles became `fg(…)`: a band on `well` or `side` then needs no special case.
3. **`tree::WIDTH` stays 37**: 36 navigator columns and the gut column (it counted the hairline before). The right side splits 55/45 as before, the gut row taken from the lower part.
4. **The header row (bg1) sits directly on the bg0 bands (bg1)**, as it did before P8, in 24-bit and in 256 colour alike; ruling 2's pinned indices keep every region apart from its neighbours, and the navigator's `sideband` (236) apart from the header.
5. **`gate shut` is read from the journal's outcomes** (D75's failed, unconfirmed, skipped by you, accepted, and a missing `Generated` path, each action's last one). The runner's `Gate` is crate-private to planrun-exec and also counts a Gate that ran in an ended session; the tag does not show that case, and the runner's question still asks. D98 says so.
6. **A pending row in Run uses Inspect's tags**, so it loses `auto` and the open gate too; an Inspect commit shows `type yes` when its decision needs one, and nothing otherwise.
7. **The running action's time** comes from `Run::now`, set by `App::tick` with the spinner's frame; no timer of its own.
8. **Console glyphs:** a commit that was made is `⊙` in ok with its hash in meta; a commit that failed or was refused gets its verdict's glyph. The run's end is `✓` (completed) or `✕` (stopped or failed). A plain warning event (the gate override) is `!` in warn.
9. **`t times`** is always the band's wording, whether the times are on or off; the palette's entry is "Console: show or hide the times", help's line `f · 1–5 · t`. Like the filters' keys, `t` from the palette goes to the dock's input when a typed dock has focus.
10. **The dry run's groups:** a dependency (`Depends`) is a warning even when the policy would ask; a clean simulation that asks (an unscoped file action) needs you; a script under `auto` and a `Generated` check count as not simulated. Error findings (start and manifest) join ERRORS, warning findings WARNINGS. The band's counts replace `exit 0` / `exit 1`; the header still says the dry run's state.
11. **The footer leaves out a key that does not fit whole** rather than cutting its label, and keeps `? all keys` and three clear cells before the update indicator. At 120 columns Inspect's footer drops `esc plans` (help lists it). Plans' own `? help` key is gone, since `? all keys` is always there.
12. **`Context.target` is no longer drawn** (the header's first crumb is the repository's name). The field stays: planrun-cli fills it, and removing it is no part of the look.
13. **Tests added:** the 256-index pairs (theme), the blank row (tree), the elapsed time and `gate shut` (`run_tests.rs`), `t` and the separator's end (`run_tests.rs`), the dry run's groups and band counts (`inspect/draw_tests.rs`), the footer's fitting (chrome).

## Tasks

### P8-T1: split run, inspect and dock into state and drawing

**Goal:** The handover's item 3, before the look changes: `run.rs`, `inspect.rs` and `dock.rs` keep their state, keys and marks, and their drawing moves, unchanged, into child modules `run/draw.rs`, `inspect/draw.rs` and `dock/draw.rs` (`use super::*`, one more `impl` block each). Nothing is renamed and no line of drawing changes, so no snapshot changes and the later tasks' diffs show the look alone.

**Files**

- Modify `crates/planrun-tui/src/dock.rs`
- Create `crates/planrun-tui/src/dock/draw.rs`
- Modify `crates/planrun-tui/src/inspect.rs`
- Create `crates/planrun-tui/src/inspect/draw.rs`
- Modify `crates/planrun-tui/src/run.rs`
- Create `crates/planrun-tui/src/run/draw.rs`

Over 300 lines, so they come as exact diffs: `crates/planrun-tui/src/inspect.rs`, `crates/planrun-tui/src/run.rs`.

**Step 1 — write the files**

File `crates/planrun-tui/src/dock.rs` (full contents):

```rust
//! The decision dock (docs/tui-design.md §6.D, decisions D85, D86): a question opens over the
//! console's region and leaves the navigator and CHANGES visible. One layout per
//! [`QuestionKind`], matched exhaustively, so the compiler finds a question the TUI does not
//! show. The answers are `Question.choices` and `Question.typed`, every one the runner offers and
//! no other; a typed question takes the whole word and enter, never a single key (D74).

use std::sync::mpsc::Sender;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

use planrun_exec::done::Seen;
use planrun_exec::expect::Mismatch;
use planrun_exec::journal::At;
use planrun_exec::shell::RunStatus;
use planrun_exec::ui::{Choice, Question, QuestionKind, Reply};
use planrun_model::{Action, ActionKind, Plan, Shell};

use crate::draw::{Pen, fill};
use crate::glyph::{Glyph, Glyphs};
use crate::inspect::class_name;
use crate::keys::Key;
use crate::text;
use crate::theme::{Token, bold, fg, on};

mod draw;

/// One line of the dock's body: styled pieces.
type Spans = Vec<(String, Style)>;

/// An open question.
pub struct Dock {
    /// The question.
    pub question: Question,
    reply: Option<Sender<Reply>>,
    /// The typed answer so far.
    pub input: String,
    /// A typed word that is not one of the answers was entered.
    pub refused: Option<String>,
    /// The first body line shown.
    pub top: usize,
    /// The question is about a Commit: `q` needs pressing twice (the P5→P6 handover's item 8:
    /// quitting after the commit was made loses it for resume).
    pub guard_quit: bool,
    /// `q` was pressed once.
    pub armed: bool,
}

impl Dock {
    /// The dock for `question`, answered on `reply`.
    pub fn new(question: Question, reply: Sender<Reply>) -> Dock {
        Dock {
            question,
            reply: Some(reply),
            input: String::new(),
            refused: None,
            top: 0,
            guard_quit: false,
            armed: false,
        }
    }

    /// Sends `reply` to the runner; the dock is done.
    pub fn answer(&mut self, reply: Reply) {
        if let Some(tx) = self.reply.take() {
            let _ = tx.send(reply);
        }
    }

    /// Whether it was answered.
    pub fn answered(&self) -> bool {
        self.reply.is_none()
    }

    /// A key: the reply when it answers the question. A typed question gets the word on enter;
    /// a word it does not accept is shown as refused and nothing is sent (D74: it would ask
    /// again).
    pub fn key(&mut self, key: Key) -> Option<Reply> {
        if let Some(words) = self.question.typed {
            match key {
                Key::Char(c) => {
                    self.input.push(c);
                    self.refused = None;
                }
                Key::Backspace => {
                    self.input.pop();
                }
                Key::Enter => {
                    let word = std::mem::take(&mut self.input);
                    if words.contains(&word.as_str()) {
                        return Some(Reply::Typed(word));
                    }
                    self.refused = Some(word);
                }
                Key::Down => self.top += 1,
                Key::Up => self.top = self.top.saturating_sub(1),
                _ => {}
            }
            return None;
        }
        let pressed = match key {
            Key::Enter => "",
            Key::Char('q') if self.guard_quit && !self.armed && self.offers(Choice::Quit) => {
                self.armed = true;
                return None;
            }
            Key::Char(c) => return self.choice(&c.to_string()),
            Key::Down => {
                self.top += 1;
                return None;
            }
            Key::Up => {
                self.top = self.top.saturating_sub(1);
                return None;
            }
            _ => return None,
        };
        self.choice(pressed)
    }

    fn offers(&self, choice: Choice) -> bool {
        self.question.choices.contains(&choice)
    }

    fn choice(&self, key: &str) -> Option<Reply> {
        self.question
            .choices
            .iter()
            .find(|c| c.key() == key)
            .map(|c| Reply::Choice(*c))
    }

    /// The keys the footer shows: the answers, then `tab`.
    pub fn footer(&self) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = match self.question.typed {
            Some(words) => words
                .iter()
                .map(|w| {
                    (
                        format!("{w}{}", Glyphs::unicode().get(Glyph::Enter)),
                        word_meaning(&self.question.kind, w).to_owned(),
                    )
                })
                .collect(),
            None => self
                .question
                .choices
                .iter()
                .map(|c| (key_name(*c).to_owned(), c.label().to_owned()))
                .collect(),
        };
        out.push(("tab".into(), "look around".into()));
        out
    }
}

/// The key a choice is pressed with, as the dock names it.
pub fn key_name(c: Choice) -> &'static str {
    match c.key() {
        "" => "enter",
        k => k,
    }
}

/// What a typed word does, for the answer row.
fn word_meaning(kind: &QuestionKind, word: &str) -> &'static str {
    match (kind, word) {
        (QuestionKind::Gate { .. }, "yes") => "open the gate",
        (QuestionKind::AcceptDone { .. }, "yes") => "accept as done",
        (_, "yes") => "run it",
        (_, "skip") => "skip this script",
        (_, "quit") => "stop the run",
        _ => "",
    }
}
```

File `crates/planrun-tui/src/dock/draw.rs` (full contents):

```rust
//! Drawing the decision dock: its band, the body per `QuestionKind` (D86) and the answers
//! (docs/tui-design.md §6.D). The state it answers lives in the parent module.

use super::*;

impl Dock {
    /// The band's title: glyph, words, colour.
    fn title(&self) -> (Glyph, &'static str, &'static str) {
        match &self.question.kind {
            QuestionKind::Run { .. } => (Glyph::Waiting, "DECISION", "script"),
            QuestionKind::TypedYes { .. } => (
                Glyph::Waiting,
                "DECISION",
                "Destructive script · typed answer",
            ),
            QuestionKind::Mismatch { dead: true, .. } => (
                Glyph::Warning,
                "SESSION ENDED",
                "the session is gone; no accept",
            ),
            QuestionKind::Mismatch { .. } => {
                (Glyph::Warning, "MISMATCH", "expected output did not match")
            }
            QuestionKind::Confirm { .. } => (
                Glyph::Waiting,
                "CONFIRM",
                "the plan says it in words; you judge",
            ),
            QuestionKind::Session { .. } => (
                Glyph::Waiting,
                "NEW SESSION",
                "acknowledged even with --auto",
            ),
            QuestionKind::Manual => (Glyph::Manual, "MANUAL", "the plan asks you to do this"),
            QuestionKind::Unscoped => (
                Glyph::Waiting,
                "OUTSIDE SCOPE",
                "a file action outside the task's files",
            ),
            QuestionKind::Dirt { .. } => (
                Glyph::Waiting,
                "OTHER CHANGES",
                "outside the task's paths, before the commit",
            ),
            QuestionKind::Gate { .. } => (Glyph::Waiting, "COMMIT GATE", "closed · typed answer"),
            QuestionKind::Outside { .. } => (
                Glyph::Waiting,
                "WORKING DIRECTORY",
                "outside the repository",
            ),
            QuestionKind::Changed { .. } => (
                Glyph::Waiting,
                "CHANGED SINCE PREPARE",
                "something else writes the tree",
            ),
            QuestionKind::Again { .. } => (
                Glyph::Waiting,
                "RAN BEFORE THE INTERRUPTION",
                "run again or keep",
            ),
            QuestionKind::HeadMoved { .. } => {
                (Glyph::Warning, "HEAD MOVED", "while an action was running")
            }
            QuestionKind::Unknown { .. } => (
                Glyph::Waiting,
                "UNKNOWN STEP STATE",
                "neither as before nor as planned",
            ),
            QuestionKind::AcceptDone { .. } => (
                Glyph::Waiting,
                "ACCEPT AS DONE",
                "overrides the disk check · typed answer",
            ),
            QuestionKind::ResumeDirt { .. } => (
                Glyph::Waiting,
                "YOUR CHANGES",
                "a remaining file action writes over them",
            ),
        }
    }

    /// The body: what the run found (the payload), then the plan's text where it matters, then
    /// the runner's own words.
    fn body(&self, plan: &Plan, g: Glyphs) -> Vec<Spans> {
        let q = &self.question;
        let action = q.at.and_then(|at| {
            plan.tasks
                .get(at.task)?
                .steps
                .get(at.step)?
                .actions
                .get(at.action)
        });
        let mut out: Vec<Spans> = Vec::new();
        let row = |label: &str, text: String, color: Token| -> Spans {
            vec![
                (text::pad(label, 9, "…"), fg(Token::Fg3)),
                (text, fg(color)),
            ]
        };
        match &q.kind {
            QuestionKind::Run { decision } => {
                let why = match decision {
                    planrun_exec::policy::Decision::Ask(c) => {
                        format!("{} is not in --auto", class_name(*c))
                    }
                    other => format!("{other:?}"),
                };
                out.push(row("why", why, Token::Fg2));
                out.push(Vec::new());
                out.extend(block(plan, action));
            }
            QuestionKind::TypedYes { reasons } => {
                out.push(row(
                    "why",
                    format!("Destructive: {}", reasons.join("; ")),
                    Token::Err,
                ));
                out.push(Vec::new());
                out.extend(block(plan, action));
                out.push(Vec::new());
                let shell = action.and_then(script_shell).map_or("pwsh", shell_name);
                out.push(row(
                    "if yes",
                    format!("runs in the {shell} session; journaled as your approval"),
                    Token::Fg2,
                ));
                out.push(row(
                    "if skip",
                    "the block is journaled as skipped by you".to_owned(),
                    Token::Fg2,
                ));
                out.push(row(
                    "if quit",
                    "the run stops before this block; resume asks again".to_owned(),
                    Token::Fg2,
                ));
            }
            QuestionKind::Mismatch {
                status,
                mismatches,
                output,
                aligned,
                commit,
                dead,
            } => {
                out.push(row(
                    "ended",
                    status_text(status),
                    if *dead { Token::Err } else { Token::Fg2 },
                ));
                for m in mismatches {
                    if let Mismatch::Exit { expected, got } = m {
                        out.push(row(
                            "exit",
                            format!("expected {expected:?}, got {}", status_text(got)),
                            Token::Err,
                        ));
                    }
                }
                if !aligned.is_empty() {
                    out.push(Vec::new());
                    out.push(vec![
                        (
                            text::pad("EXPECTED lines, in order", 42, "…"),
                            bold(Token::Fg3),
                        ),
                        ("GOT".into(), bold(Token::Fg3)),
                    ]);
                    let expected = action
                        .and_then(|a| expected_lines(plan, a))
                        .unwrap_or_default();
                    for al in aligned {
                        let want = expected.get(al.number - 1).cloned().unwrap_or_default();
                        let (glyph, color) = if al.output.is_some() {
                            (Glyph::Done, Token::Ok)
                        } else {
                            (Glyph::Failed, Token::Err)
                        };
                        let got = al
                            .output
                            .and_then(|i| output.get(i))
                            .map_or(String::new(), |l| l.text.trim_end_matches('\r').to_owned());
                        let mut line: Spans = vec![
                            (format!("{} ", g.get(glyph)), bold(color)),
                            (text::pad(&want, 40, g.get(Glyph::Ellipsis)), fg(Token::Fg)),
                        ];
                        match al.output {
                            Some(i) => {
                                line.push((
                                    text::pad(&got, 28, g.get(Glyph::Ellipsis)),
                                    fg(Token::Fg2),
                                ));
                                line.push((
                                    format!("{} {}", g.get(Glyph::Aligned), i + 1),
                                    fg(Token::Fg3),
                                ));
                            }
                            None => line.push((
                                format!("{} not found", g.get(Glyph::Left)),
                                fg(Token::Err),
                            )),
                        }
                        out.push(line);
                    }
                }
                if let Some(problem) = commit {
                    out.push(row("commit", problem.clone(), Token::Err));
                }
                if *dead {
                    out.push(row("dead", "accepting would send the commit into a session without its variables (D75)".to_owned(), Token::Fg2));
                }
            }
            QuestionKind::Confirm { reasons, errored } => {
                let words: Vec<String> = reasons
                    .iter()
                    .map(|r| format!("{r:?}").to_lowercase())
                    .collect();
                out.push(row(
                    "checked",
                    "the exit status and any summary lines held".to_owned(),
                    Token::Ok,
                ));
                out.push(row("asks", words.join(", "), Token::Fg2));
                if *errored {
                    out.push(row(
                        "errored",
                        "pwsh recorded an error".to_owned(),
                        Token::Warn,
                    ));
                }
                if let Some(prose) = action.and_then(|a| expectation_prose(plan, a)) {
                    out.push(Vec::new());
                    out.push(vec![("the plan says".into(), bold(Token::Fg3))]);
                    out.extend(quote(&prose));
                }
            }
            QuestionKind::Session { why, earlier } => {
                out.push(row("why", why.clone(), Token::Fg2));
                out.push(row(
                    "gone",
                    "variables, functions and the directory of earlier blocks".to_owned(),
                    Token::Fg2,
                ));
                if !earlier.is_empty() {
                    out.push(row("earlier", earlier.join(", "), Token::Meta));
                }
            }
            QuestionKind::Manual => {
                let text = action.map(|a| match &a.kind {
                    ActionKind::Manual { text, .. } => plan.text(text).to_owned(),
                    _ => String::new(),
                });
                out.extend(quote(&text.unwrap_or_default()));
            }
            QuestionKind::Unscoped => {
                if let Some(a) = action
                    && let Some(path) = planrun_exec::handler::file_path(&a.kind)
                {
                    out.push(row("path", path.to_string(), Token::Fg));
                    out.push(row(
                        "origin",
                        format!("{:?}", a.path_origin).to_lowercase(),
                        Token::Fg2,
                    ));
                    let line = plan.source.line_col(a.span.start).line;
                    out.push(row("plan", format!("line {line}"), Token::Meta));
                }
            }
            QuestionKind::Dirt { paths } => {
                for p in paths {
                    out.push(vec![
                        (format!("{} ", p.code), fg(Token::Warn)),
                        (p.path.clone(), fg(Token::Fg)),
                    ]);
                }
            }
            QuestionKind::Outside { shell, cwd } => {
                out.push(row("shell", shell_name(*shell).to_owned(), Token::Fg2));
                out.push(row("cwd", cwd.display().to_string(), Token::Warn));
            }
            QuestionKind::Gate { reasons } => {
                for r in reasons {
                    out.push(vec![
                        (format!("{} ", g.get(Glyph::Failed)), bold(Token::Err)),
                        (r.clone(), fg(Token::Fg)),
                    ]);
                }
            }
            QuestionKind::Changed { paths } | QuestionKind::ResumeDirt { paths } => {
                for p in paths {
                    out.push(vec![
                        (format!("{} ", g.get(Glyph::Warning)), bold(Token::Warn)),
                        (p.to_string(), fg(Token::Fg)),
                    ]);
                }
            }
            QuestionKind::Again { running } => {
                let what = if *running {
                    "was running when planrun was interrupted"
                } else {
                    "ran before the interruption"
                };
                out.push(row("it", what.to_owned(), Token::Fg2));
            }
            QuestionKind::Unknown {
                step,
                paths,
                restorable,
            } => {
                out.push(row("step", place(step), Token::Meta));
                for (path, seen) in paths {
                    let (word, color) = match seen {
                        Seen::Post => ("as planned", Token::Ok),
                        Seen::Pre => ("as before", Token::Fg2),
                        Seen::Neither => ("neither", Token::Warn),
                    };
                    out.push(vec![
                        (text::pad(&path.to_string(), 40, "…"), fg(Token::Fg)),
                        (word.into(), fg(color)),
                    ]);
                }
                let r = if *restorable {
                    "every pre-image is there: restore is offered"
                } else {
                    "a pre-image is gone: no restore (D57)"
                };
                out.push(row("restore", r.to_owned(), Token::Fg2));
            }
            QuestionKind::AcceptDone { step } => {
                out.push(row("step", place(step), Token::Meta));
                out.push(row(
                    "means",
                    "its paths count as written, without the disk check".to_owned(),
                    Token::Fg2,
                ));
            }
            QuestionKind::HeadMoved {
                action,
                recorded,
                now,
            } => {
                out.push(row("action", place(action), Token::Meta));
                out.push(row("recorded", head_text(recorded), Token::Meta));
                out.push(row("now", head_text(now), Token::Meta));
            }
        }
        if !q.text.is_empty() {
            out.push(Vec::new());
            for line in &q.text {
                out.push(vec![(line.clone(), fg(Token::Fg2))]);
            }
        }
        out
    }

    /// Draws the dock over `area`.
    pub fn draw(&self, buf: &mut Buffer, area: Rect, plan: &Plan, focused: bool, g: Glyphs) {
        fill(
            buf,
            Rect::new(area.x, area.y, area.width, 1),
            on(Token::Fg, Token::Bg1),
        );
        let (glyph, title, detail) = self.title();
        let mut pen = Pen::new(buf, area.x, area.y, area.right(), g);
        pen.glyph(Glyph::Band, on(Token::Warn, Token::Bg1)).gap(1);
        let title_style = if focused {
            bold(Token::Warn)
        } else {
            fg(Token::Warn)
        };
        pen.glyph(glyph, title_style.bg(Token::Bg1.color())).gap(1);
        pen.text(title, title_style.bg(Token::Bg1.color())).gap(2);
        pen.text(detail, on(Token::Fg2, Token::Bg1));
        if let Some(at) = self.question.at
            && let Some(task) = plan.tasks.get(at.task)
        {
            let step = task
                .steps
                .get(at.step)
                .and_then(|s| s.number)
                .map_or_else(String::new, |n| format!(" {} step {n}", g.get(Glyph::Dot)));
            Pen::new(buf, area.x, area.y, area.right().saturating_sub(1), g).right(
                &format!("{}{step}", task.id.raw),
                on(Token::Fg3, Token::Bg1),
            );
        }
        let answers_h = 3;
        let body_area = Rect::new(
            area.x + 2,
            area.y + 2,
            area.width.saturating_sub(3),
            area.height.saturating_sub(2 + answers_h),
        );
        let body = self.body(plan, g);
        for (i, line) in body
            .iter()
            .skip(self.top)
            .take(usize::from(body_area.height))
            .enumerate()
        {
            let mut pen = Pen::new(
                buf,
                body_area.x,
                body_area.y + u16::try_from(i).unwrap_or(0),
                body_area.right(),
                g,
            );
            for (s, style) in line {
                pen.text(s, *style);
            }
        }
        let y = area.bottom().saturating_sub(answers_h);
        self.draw_answers(
            buf,
            Rect::new(area.x + 2, y, area.width.saturating_sub(3), answers_h),
            g,
        );
    }

    fn draw_answers(&self, buf: &mut Buffer, area: Rect, g: Glyphs) {
        let mut pen = Pen::new(buf, area.x, area.y, area.right(), g);
        match self.question.typed {
            Some(words) => {
                pen.text("answer  ", fg(Token::Fg3));
                let field = format!("{}{}", self.input, g.get(Glyph::Caret));
                pen.cell(&field, 12, bold(Token::Fg).bg(Token::Bg2.color()))
                    .gap(2);
                for w in words {
                    pen.text(w, bold(Token::Fg)).gap(1);
                    pen.text(word_meaning(&self.question.kind, w), fg(Token::Fg2))
                        .gap(3);
                }
                let note = match &self.refused {
                    Some(w) => (
                        format!("`{w}` is not one of the answers: type the whole word, then enter"),
                        fg(Token::Warn),
                    ),
                    None => (
                        "typed: the whole word, then enter; a single key never answers".to_owned(),
                        fg(Token::Fg3),
                    ),
                };
                Pen::new(buf, area.x, area.y + 1, area.right(), g).text(&note.0, note.1);
            }
            None => {
                for (i, c) in self.question.choices.iter().enumerate() {
                    if i > 0 {
                        pen.gap(3);
                    }
                    pen.chip(key_name(*c), c.label(), Token::Bg0);
                }
                if self.armed {
                    Pen::new(buf, area.x, area.y + 1, area.right(), g).text(
                        "q again quits; if the commit was made, quitting loses it for resume: answer y",
                        fg(Token::Warn),
                    );
                }
            }
        }
    }
}

/// The action's script block, numbered.
fn block(plan: &Plan, action: Option<&Action>) -> Vec<Spans> {
    let Some(script) = action.and_then(|a| match &a.kind {
        ActionKind::RunScript(s) | ActionKind::Commit(s) => Some(s),
        _ => None,
    }) else {
        return Vec::new();
    };
    plan.text(&script.body)
        .lines()
        .enumerate()
        .map(|(i, l)| {
            vec![
                (format!("{:>3}  ", i + 1), fg(Token::Fg3)),
                (l.to_owned(), fg(Token::Fg)),
            ]
        })
        .collect()
}

fn quote(text: &str) -> Vec<Spans> {
    text.lines()
        .map(|l| {
            vec![
                ("│ ".to_owned(), fg(Token::Warn)),
                (l.to_owned(), fg(Token::Fg)),
            ]
        })
        .collect()
}

fn script_shell(action: &Action) -> Option<Shell> {
    match &action.kind {
        ActionKind::RunScript(s) | ActionKind::Commit(s) => Some(s.shell),
        _ => None,
    }
}

fn shell_name(shell: Shell) -> &'static str {
    match shell {
        Shell::Pwsh => "pwsh",
        Shell::Bash => "bash",
    }
}

fn expected_lines(plan: &Plan, action: &Action) -> Option<Vec<String>> {
    let script = match &action.kind {
        ActionKind::RunScript(s) | ActionKind::Commit(s) => s,
        _ => return None,
    };
    let lines = script.expect.as_ref()?.lines.as_ref()?;
    Some(plan.text(lines).lines().map(str::to_owned).collect())
}

fn expectation_prose(plan: &Plan, action: &Action) -> Option<String> {
    let script = match &action.kind {
        ActionKind::RunScript(s) | ActionKind::Commit(s) => s,
        _ => return None,
    };
    let prose = script.expect.as_ref()?.prose.as_ref()?;
    Some(plan.text(prose).to_owned())
}

fn status_text(status: &RunStatus) -> String {
    match status {
        RunStatus::Exited(code) => format!("exit {code}"),
        RunStatus::Threw => "a terminating error".to_owned(),
        RunStatus::SessionEnded(Some(code)) => format!("the session ended (exit {code})"),
        RunStatus::SessionEnded(None) => "the session ended".to_owned(),
        RunStatus::TimedOut => "timed out".to_owned(),
        RunStatus::Broken(why) => format!("the session broke: {why}"),
    }
}

fn place(at: &At) -> String {
    format!("{} step {} action {}", at.task, at.step + 1, at.action + 1)
}

fn head_text(head: &planrun_exec::git::Head) -> String {
    let commit = head
        .commit
        .as_deref()
        .map_or("(none)", |c| &c[..c.len().min(7)]);
    match &head.reference {
        Some(r) => format!("{commit} on {r}"),
        None => commit.to_owned(),
    }
}
```

File `crates/planrun-tui/src/inspect.rs` (exact diff; save the block as `$env:TEMP\p8-t1-crates-planrun-tui-src-inspect-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/inspect.rs b/crates/planrun-tui/src/inspect.rs
index 4d4f7fc..7a906fa 100644
--- a/crates/planrun-tui/src/inspect.rs
+++ b/crates/planrun-tui/src/inspect.rs
@@ -25,6 +25,8 @@ use crate::keys::Key;
 use crate::theme::{Token, bold, fg, on};
 use crate::tree::{self, Mark, Node, Tree};
 
+mod draw;
+
 /// The panel with focus.
 #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
 pub enum Focus {
@@ -382,441 +384,6 @@ impl Inspect {
             ("esc".into(), "plans".into()),
         ]
     }
-
-    /// Draws the plan view in `area`.
-    pub fn draw(&self, buf: &mut Buffer, area: Rect, rel: &str, g: Glyphs) {
-        let plan = self.plan();
-        let nav = Rect::new(area.x, area.y, tree::WIDTH, area.height);
-        let n = plan.tasks.len();
-        let title = format!("{n} task{}", if n == 1 { "" } else { "s" });
-        self.tree.draw(
-            buf,
-            nav,
-            plan,
-            &title,
-            self.focus == Focus::Tree,
-            &|node| self.mark(node),
-            g,
-        );
-        let right = Rect::new(
-            area.x + tree::WIDTH,
-            area.y,
-            area.width - tree::WIDTH,
-            area.height,
-        );
-        let upper_h = right.height * 55 / 100;
-        let upper = Rect::new(right.x, right.y, right.width, upper_h);
-        let lower = Rect::new(
-            right.x,
-            right.y + upper_h,
-            right.width,
-            right.height - upper_h,
-        );
-        self.draw_action(buf, upper, rel, g);
-        if self.picking {
-            self.draw_picker(buf, lower, g);
-        } else {
-            self.draw_dry(buf, lower, g);
-        }
-    }
-
-    fn draw_action(&self, buf: &mut Buffer, area: Rect, rel: &str, g: Glyphs) {
-        let plan = self.plan();
-        let Some(node) = self.tree.current(plan) else {
-            band(buf, area, false, "ACTION", "", g);
-            return;
-        };
-        let line = |span: planrun_model::Span| plan.source.line_col(span.start).line;
-        let (title, detail, place) = match node {
-            Node::Task(t) => (
-                "TASK",
-                plan.tasks[t].id.raw.to_string(),
-                line(plan.tasks[t].span),
-            ),
-            Node::Step(t, s) => (
-                "STEP",
-                step_name(plan, t, s, g),
-                line(plan.tasks[t].steps[s].span),
-            ),
-            Node::Action(t, s, a) => {
-                let step = &plan.tasks[t].steps[s];
-                let number = step
-                    .number
-                    .map_or_else(|| g.get(Glyph::Dot).to_owned(), |n| n.to_string());
-                let detail = format!("{} of {} in step {number}", a + 1, step.actions.len());
-                ("ACTION", detail, line(step.actions[a].span))
-            }
-        };
-        band(buf, area, self.focus == Focus::Action, title, &detail, g);
-        Pen::new(buf, area.x, area.y, area.right().saturating_sub(1), g)
-            .right(&format!("{rel}:{place}"), on(Token::Fg3, Token::Bg1));
-        let body = Rect::new(
-            area.x + 2,
-            area.y + 2,
-            area.width.saturating_sub(3),
-            area.height.saturating_sub(2),
-        );
-        match node {
-            Node::Action(t, s, a) => self.draw_action_body(buf, body, t, s, a, g),
-            Node::Step(t, s) => self.draw_step_body(buf, body, t, s, g),
-            Node::Task(t) => self.draw_task_body(buf, body, t, g),
-        }
-    }
-
-    fn draw_action_body(
-        &self,
-        buf: &mut Buffer,
-        area: Rect,
-        t: usize,
-        s: usize,
-        a: usize,
-        g: Glyphs,
-    ) {
-        let plan = self.plan();
-        let task = &plan.tasks[t];
-        let action = &task.steps[s].actions[a];
-        let right = area.right();
-        let mut y = area.y;
-        let mut pen = Pen::new(buf, area.x, y, right, g);
-        pen.glyph(tree::kind_glyph(action), bold(tree::kind_color(action)))
-            .gap(1);
-        pen.text(kind_name(action), bold(Token::Fg));
-        if let Some(path) = planrun_exec::handler::file_path(&action.kind) {
-            pen.gap(2).text(&path.to_string(), bold(Token::Fg));
-        }
-        y += 2;
-        let label = |buf: &mut Buffer, y: u16, name: &str| -> u16 {
-            let mut pen = Pen::new(buf, area.x, y, right, g);
-            pen.cell(name, 9, fg(Token::Fg3));
-            pen.x
-        };
-        let decision = self.decision(t, s, a);
-        let x = label(buf, y, "class");
-        let (class_text, class_color) = class_line(plan, task, action);
-        Pen::new(buf, x, y, right, g).text(&class_text, fg(class_color));
-        y += 1;
-        let x = label(buf, y, "policy");
-        Pen::new(buf, x, y, right, g).text(&policy_line(action, decision), fg(Token::Fg2));
-        y += 1;
-        let x = label(buf, y, "dry run");
-        let mut pen = Pen::new(buf, x, y, right, g);
-        match self.report(t, s, a) {
-            Some(report) => verdict(&mut pen, &report.outcome, g),
-            None => {
-                pen.glyph(Glyph::Background, fg(Token::Fg2))
-                    .text(" running", fg(Token::Fg2));
-            }
-        }
-        y += 2;
-        let rest = Rect::new(
-            area.x.saturating_sub(1),
-            y,
-            area.width + 1,
-            area.bottom().saturating_sub(y),
-        );
-        if rest.height == 0 {
-            return;
-        }
-        if let Some(diff) = diff::planned(plan, &action.kind) {
-            self.draw_diff(buf, rest, &diff, g);
-            return;
-        }
-        let body = match &action.kind {
-            ActionKind::RunScript(script) | ActionKind::Commit(script) => plan.text(&script.body),
-            ActionKind::Manual { text, .. } | ActionKind::Note { text } => plan.text(text),
-            _ => "",
-        };
-        for (i, l) in body
-            .lines()
-            .skip(self.action_top)
-            .take(usize::from(rest.height))
-            .enumerate()
-        {
-            let y = rest.y + u16::try_from(i).unwrap_or(0);
-            let mut pen = Pen::new(buf, rest.x + 1, y, rest.right(), g);
-            pen.text(
-                &crate::text::right(&(i + 1 + self.action_top).to_string(), 4),
-                fg(Token::Fg3),
-            );
-            pen.gap(2).text(l, fg(Token::Fg));
-        }
-    }
-
-    fn draw_diff(&self, buf: &mut Buffer, area: Rect, diff: &FileDiff, g: Glyphs) {
-        diff::header(buf, area, diff, ("PLANNED", Token::Fg2), "", g);
-        let rows = Rect::new(
-            area.x,
-            area.y + 1,
-            area.width,
-            area.height.saturating_sub(1),
-        );
-        diff::draw_rows(buf, rows, &diff.rows, self.action_top, g);
-    }
-
-    fn draw_step_body(&self, buf: &mut Buffer, area: Rect, t: usize, s: usize, g: Glyphs) {
-        let plan = self.plan();
-        let step = &plan.tasks[t].steps[s];
-        let mut y = area.y;
-        let title = step.title.as_ref().map_or("", |t| plan.text(t));
-        Pen::new(buf, area.x, y, area.right(), g).text(title, bold(Token::Fg));
-        y += 2;
-        for (a, action) in step.actions.iter().enumerate() {
-            if y >= area.bottom() {
-                break;
-            }
-            let mark = self.mark(Node::Action(t, s, a));
-            let mut pen = Pen::new(buf, area.x, y, area.right(), g);
-            pen.glyph(mark.glyph, bold(mark.color)).gap(1);
-            pen.glyph(tree::kind_glyph(action), bold(tree::kind_color(action)))
-                .gap(1);
-            pen.cell(&tree::label(plan, action), 48, fg(Token::Fg2))
-                .gap(1);
-            pen.text(&mark.tag, fg(mark.tag_color));
-            y += 1;
-        }
-    }
-
-    fn draw_task_body(&self, buf: &mut Buffer, area: Rect, t: usize, g: Glyphs) {
-        let plan = self.plan();
-        let task = &plan.tasks[t];
-        let mut y = area.y;
-        Pen::new(buf, area.x, y, area.right(), g).text(plan.text(&task.title), bold(Token::Fg));
-        y += 2;
-        Pen::new(buf, area.x, y, area.right(), g).text("FILES", bold(Token::Fg3));
-        y += 1;
-        if task.manifest.entries.is_empty() {
-            Pen::new(buf, area.x, y, area.right(), g)
-                .text("no manifest: every file action asks (D50)", fg(Token::Fg2));
-            y += 1;
-        }
-        for entry in &task.manifest.entries {
-            if y >= area.bottom() {
-                return;
-            }
-            let mut pen = Pen::new(buf, area.x, y, area.right(), g);
-            pen.cell(
-                &format!("{:?}", entry.change).to_lowercase(),
-                10,
-                fg(Token::Fg3),
-            );
-            pen.text(&entry.path.to_string(), fg(Token::Fg));
-            if entry.origin == PathOrigin::Bare {
-                pen.gap(2).text("bare: never in scope", fg(Token::Warn));
-            }
-            y += 1;
-        }
-        let Some(report) = self.dry.value().and_then(|d| d.tasks.get(t)) else {
-            return;
-        };
-        y += 1;
-        for f in &report.manifest {
-            if y >= area.bottom() {
-                return;
-            }
-            let (glyph, color) = finding_mark(f);
-            let mut pen = Pen::new(buf, area.x, y, area.right(), g);
-            pen.glyph(glyph, bold(color))
-                .gap(1)
-                .text(f.code, fg(Token::Fg))
-                .gap(2)
-                .text(&f.message, fg(Token::Fg2));
-            y += 1;
-        }
-    }
-
-    fn draw_dry(&self, buf: &mut Buffer, area: Rect, g: Glyphs) {
-        band(
-            buf,
-            area,
-            self.focus == Focus::DryRun,
-            "DRY RUN",
-            &format!(
-                "advisory {} preflight decides at run time",
-                g.get(Glyph::Dot)
-            ),
-            g,
-        );
-        let Some(dry) = self.dry.value() else {
-            let text = match &self.dry {
-                Bg::Failed(e) | Bg::Unavailable(e) => e.clone(),
-                _ => format!("{} running", g.get(Glyph::Background)),
-            };
-            Pen::new(buf, area.x + 2, area.y + 1, area.right(), g).text(&text, fg(Token::Fg2));
-            return;
-        };
-        let (exit, color) = if dry.has_errors() {
-            ("exit 1", Token::Err)
-        } else {
-            ("exit 0", Token::Ok)
-        };
-        Pen::new(buf, area.x, area.y, area.right().saturating_sub(1), g)
-            .right(exit, on(color, Token::Bg1));
-        let lines = self.dry_lines(dry, g);
-        for (i, line) in lines
-            .iter()
-            .skip(self.dry_top)
-            .take(usize::from(area.height.saturating_sub(1)))
-            .enumerate()
-        {
-            let y = area.y + 1 + u16::try_from(i).unwrap_or(0);
-            let mut pen = Pen::new(buf, area.x + 2, y, area.right(), g);
-            pen.glyph(line.glyph, bold(line.color)).gap(1);
-            pen.cell(&line.task, 7, fg(Token::Meta));
-            pen.cell(&line.place, 11, fg(Token::Fg3));
-            pen.text(&line.text, fg(line.text_color));
-        }
-    }
-
-    fn dry_lines(&self, dry: &DryRun, g: Glyphs) -> Vec<DryLine> {
-        let plan = self.plan();
-        let mut lines = Vec::new();
-        for f in &dry.start {
-            let (glyph, color) = finding_mark(f);
-            lines.push(DryLine {
-                glyph,
-                color,
-                task: String::new(),
-                place: f.code.to_owned(),
-                text: f.message.clone(),
-                text_color: Token::Fg2,
-            });
-        }
-        if dry.start.is_empty() {
-            lines.push(DryLine {
-                glyph: Glyph::Done,
-                color: Token::Ok,
-                task: String::new(),
-                place: "dirt".to_owned(),
-                text: "none in the paths the plan touches".to_owned(),
-                text_color: Token::Fg2,
-            });
-        }
-        for report in &dry.tasks {
-            let task = &plan.tasks[report.task];
-            for f in &report.manifest {
-                let (glyph, color) = finding_mark(f);
-                lines.push(DryLine {
-                    glyph,
-                    color,
-                    task: task.id.raw.to_string(),
-                    place: "manifest".to_owned(),
-                    text: f.message.clone(),
-                    text_color: color,
-                });
-            }
-            for r in &report.actions {
-                if matches!(r.action.kind, ActionKind::Note { .. }) {
-                    continue;
-                }
-                let step = &task.steps[r.step];
-                let number = step
-                    .number
-                    .map_or_else(|| g.get(Glyph::Dot).to_owned(), |n| n.to_string());
-                let a = step
-                    .actions
-                    .iter()
-                    .position(|x| x.span == r.action.span)
-                    .unwrap_or(0);
-                let decision = self.decision(report.task, r.step, a);
-                let (glyph, color) = if matches!(decision, Decision::Skip(_)) {
-                    (Glyph::Skipped, Token::Fg3)
-                } else {
-                    self.status(report.task, r.step, a)
-                };
-                let glyph = if matches!(r.action.kind, ActionKind::Manual { .. }) {
-                    Glyph::Manual
-                } else {
-                    glyph
-                };
-                let color = if glyph == Glyph::Manual {
-                    Token::Warn
-                } else {
-                    color
-                };
-                let (what, text_color) = dry_text(&r.outcome, decision);
-                lines.push(DryLine {
-                    glyph,
-                    color,
-                    task: task.id.raw.to_string(),
-                    place: format!("step {number}"),
-                    text: format!(
-                        "{} {}  {what}",
-                        g.get(tree::kind_glyph(&r.action)),
-                        crate::text::fit(&tree::label(plan, &r.action), 28, g.get(Glyph::Ellipsis))
-                    ),
-                    text_color,
-                });
-            }
-        }
-        lines
-    }
-
-    fn draw_picker(&self, buf: &mut Buffer, area: Rect, g: Glyphs) {
-        band(
-            buf,
-            area,
-            true,
-            "POLICY",
-            "assumed for the tags above, and for R",
-            g,
-        );
-        let mut y = area.y + 2;
-        let rows = [
-            ("r", "read", self.assumed.auto.contains(&PolicyClass::Read)),
-            (
-                "b",
-                "build",
-                self.assumed.auto.contains(&PolicyClass::Build),
-            ),
-            (
-                "m",
-                "modify",
-                self.assumed.auto.contains(&PolicyClass::Modify),
-            ),
-            ("e", "run expected failures", self.assumed.expected),
-        ];
-        for (key, name, on_) in rows {
-            let mut pen = Pen::new(buf, area.x + 2, y, area.right(), g);
-            pen.chip(key, "", Token::Bg0).gap(1);
-            let (glyph, color) = if on_ {
-                (Glyph::Done, Token::Act)
-            } else {
-                (Glyph::Pending, Token::Fg3)
-            };
-            pen.glyph(glyph, bold(color))
-                .gap(1)
-                .text(name, fg(Token::Fg));
-            if key != "e" {
-                pen.gap(2).text("runs without asking", fg(Token::Fg3));
-            }
-            y += 1;
-        }
-        y += 1;
-        Pen::new(buf, area.x + 2, y, area.right(), g).text(
-            "Destructive scripts always need a typed yes (D69).",
-            fg(Token::Fg2),
-        );
-        Pen::new(buf, area.x + 2, y + 1, area.right(), g).text(
-            &format!(
-                "--auto {}",
-                if self.assumed.auto.is_empty() {
-                    "(none)".to_owned()
-                } else {
-                    self.assumed.auto_words()
-                }
-            ),
-            fg(Token::Meta),
-        );
-    }
-}
-
-struct DryLine {
-    glyph: Glyph,
-    color: Token,
-    task: String,
-    place: String,
-    text: String,
-    text_color: Token,
 }
 
 fn counts(dry: &DryRun) -> (usize, usize, usize) {
@@ -956,53 +523,6 @@ fn policy_line(action: &Action, decision: Decision) -> String {
     what
 }
 
-fn verdict(pen: &mut Pen<'_>, outcome: &Outcome, _g: Glyphs) {
-    match outcome {
-        Outcome::Ok(effect) => {
-            pen.glyph(Glyph::Done, fg(Token::Ok)).gap(1).text(
-                &format!("{effect} {} simulates cleanly", _g.get(Glyph::Dot)),
-                fg(Token::Fg2),
-            );
-        }
-        Outcome::WouldAsk(effect) => {
-            pen.glyph(Glyph::Dot, fg(Token::Fg3)).gap(1).text(
-                &format!("{effect} {} would ask (unscoped)", _g.get(Glyph::Dot)),
-                fg(Token::Fg2),
-            );
-        }
-        Outcome::Failed(f) => {
-            pen.glyph(Glyph::Failed, fg(Token::Err))
-                .gap(1)
-                .text(&format!("{}: {}", f.code, f.message), fg(Token::Err));
-        }
-        Outcome::Depends(f) => {
-            pen.glyph(Glyph::Warning, fg(Token::Warn))
-                .gap(1)
-                .text(&f.message, fg(Token::Warn));
-        }
-        Outcome::NotRun => {
-            pen.glyph(Glyph::Dot, fg(Token::Fg3))
-                .gap(1)
-                .text("not run in a dry run", fg(Token::Fg2));
-        }
-        Outcome::NotChecked => {
-            pen.glyph(Glyph::Dot, fg(Token::Fg3))
-                .gap(1)
-                .text("not checked: its script did not run", fg(Token::Fg2));
-        }
-        Outcome::Waits => {
-            pen.glyph(Glyph::Dot, fg(Token::Fg3))
-                .gap(1)
-                .text("waits for you", fg(Token::Fg2));
-        }
-        Outcome::Shown => {
-            pen.glyph(Glyph::Dot, fg(Token::Fg3))
-                .gap(1)
-                .text("shown", fg(Token::Fg2));
-        }
-    }
-}
-
 fn dry_text(outcome: &Outcome, decision: Decision) -> (String, Token) {
     if let Decision::Skip(_) = decision {
         return ("skipped: expected failure".into(), Token::Fg2);
```

```powershell
git apply --whitespace=nowarn "$env:TEMP\p8-t1-crates-planrun-tui-src-inspect-rs.patch"
Remove-Item "$env:TEMP\p8-t1-crates-planrun-tui-src-inspect-rs.patch"
```

File `crates/planrun-tui/src/inspect/draw.rs` (full contents):

```rust
//! Drawing the plan view in Inspect mode: the navigator, ACTION and DRY RUN, and the policy
//! picker (docs/tui-design.md §6.B). The state it draws lives in the parent module.

use super::*;

impl Inspect {
    /// Draws the plan view in `area`.
    pub fn draw(&self, buf: &mut Buffer, area: Rect, rel: &str, g: Glyphs) {
        let plan = self.plan();
        let nav = Rect::new(area.x, area.y, tree::WIDTH, area.height);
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
        let right = Rect::new(
            area.x + tree::WIDTH,
            area.y,
            area.width - tree::WIDTH,
            area.height,
        );
        let upper_h = right.height * 55 / 100;
        let upper = Rect::new(right.x, right.y, right.width, upper_h);
        let lower = Rect::new(
            right.x,
            right.y + upper_h,
            right.width,
            right.height - upper_h,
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
            band(buf, area, false, "ACTION", "", g);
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
        band(buf, area, self.focus == Focus::Action, title, &detail, g);
        Pen::new(buf, area.x, area.y, area.right().saturating_sub(1), g)
            .right(&format!("{rel}:{place}"), on(Token::Fg3, Token::Bg1));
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
        let (class_text, class_color) = class_line(plan, task, action);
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
            Pen::new(buf, area.x + 2, area.y + 1, area.right(), g).text(&text, fg(Token::Fg2));
            return;
        };
        let (exit, color) = if dry.has_errors() {
            ("exit 1", Token::Err)
        } else {
            ("exit 0", Token::Ok)
        };
        Pen::new(buf, area.x, area.y, area.right().saturating_sub(1), g)
            .right(exit, on(color, Token::Bg1));
        let lines = self.dry_lines(dry, g);
        for (i, line) in lines
            .iter()
            .skip(self.dry_top)
            .take(usize::from(area.height.saturating_sub(1)))
            .enumerate()
        {
            let y = area.y + 1 + u16::try_from(i).unwrap_or(0);
            let mut pen = Pen::new(buf, area.x + 2, y, area.right(), g);
            pen.glyph(line.glyph, bold(line.color)).gap(1);
            pen.cell(&line.task, 7, fg(Token::Meta));
            pen.cell(&line.place, 11, fg(Token::Fg3));
            pen.text(&line.text, fg(line.text_color));
        }
    }

    fn dry_lines(&self, dry: &DryRun, g: Glyphs) -> Vec<DryLine> {
        let plan = self.plan();
        let mut lines = Vec::new();
        for f in &dry.start {
            let (glyph, color) = finding_mark(f);
            lines.push(DryLine {
                glyph,
                color,
                task: String::new(),
                place: f.code.to_owned(),
                text: f.message.clone(),
                text_color: Token::Fg2,
            });
        }
        if dry.start.is_empty() {
            lines.push(DryLine {
                glyph: Glyph::Done,
                color: Token::Ok,
                task: String::new(),
                place: "dirt".to_owned(),
                text: "none in the paths the plan touches".to_owned(),
                text_color: Token::Fg2,
            });
        }
        for report in &dry.tasks {
            let task = &plan.tasks[report.task];
            for f in &report.manifest {
                let (glyph, color) = finding_mark(f);
                lines.push(DryLine {
                    glyph,
                    color,
                    task: task.id.raw.to_string(),
                    place: "manifest".to_owned(),
                    text: f.message.clone(),
                    text_color: color,
                });
            }
            for r in &report.actions {
                if matches!(r.action.kind, ActionKind::Note { .. }) {
                    continue;
                }
                let step = &task.steps[r.step];
                let number = step
                    .number
                    .map_or_else(|| g.get(Glyph::Dot).to_owned(), |n| n.to_string());
                let a = step
                    .actions
                    .iter()
                    .position(|x| x.span == r.action.span)
                    .unwrap_or(0);
                let decision = self.decision(report.task, r.step, a);
                let (glyph, color) = if matches!(decision, Decision::Skip(_)) {
                    (Glyph::Skipped, Token::Fg3)
                } else {
                    self.status(report.task, r.step, a)
                };
                let glyph = if matches!(r.action.kind, ActionKind::Manual { .. }) {
                    Glyph::Manual
                } else {
                    glyph
                };
                let color = if glyph == Glyph::Manual {
                    Token::Warn
                } else {
                    color
                };
                let (what, text_color) = dry_text(&r.outcome, decision);
                lines.push(DryLine {
                    glyph,
                    color,
                    task: task.id.raw.to_string(),
                    place: format!("step {number}"),
                    text: format!(
                        "{} {}  {what}",
                        g.get(tree::kind_glyph(&r.action)),
                        crate::text::fit(&tree::label(plan, &r.action), 28, g.get(Glyph::Ellipsis))
                    ),
                    text_color,
                });
            }
        }
        lines
    }

    fn draw_picker(&self, buf: &mut Buffer, area: Rect, g: Glyphs) {
        band(
            buf,
            area,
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
            pen.chip(key, "", Token::Bg0).gap(1);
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

struct DryLine {
    glyph: Glyph,
    color: Token,
    task: String,
    place: String,
    text: String,
    text_color: Token,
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
```

File `crates/planrun-tui/src/run.rs` (exact diff; save the block as `$env:TEMP\p8-t1-crates-planrun-tui-src-run-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/run.rs b/crates/planrun-tui/src/run.rs
index e92634a..0a0be80 100644
--- a/crates/planrun-tui/src/run.rs
+++ b/crates/planrun-tui/src/run.rs
@@ -29,6 +29,8 @@ use crate::text;
 use crate::theme::{Token, bold, fg, on};
 use crate::tree::{self, Mark, Node, Tree};
 
+mod draw;
+
 /// A console line's label (§6.B/C).
 #[derive(Debug, Clone, Copy, PartialEq, Eq)]
 pub enum Label {
@@ -902,335 +904,6 @@ impl Run {
             ("ctrl+c".into(), "interrupt…".into()),
         ]
     }
-
-    /// Draws the run view in `area`.
-    pub fn draw(&self, buf: &mut Buffer, area: Rect, g: Glyphs) {
-        let plan = self.plan();
-        let nav = Rect::new(area.x, area.y, tree::WIDTH, area.height);
-        let n = plan.tasks.len();
-        let at = self.current.map_or(0, |t| t + 1);
-        let title = format!("task {at} of {n}");
-        self.tree.draw(
-            buf,
-            nav,
-            plan,
-            &title,
-            self.focus == 0,
-            &|node| self.mark(node),
-            g,
-        );
-        let right = Rect::new(
-            area.x + tree::WIDTH,
-            area.y,
-            area.width - tree::WIDTH,
-            area.height,
-        );
-        let upper_h = right.height * 55 / 100;
-        let upper = Rect::new(right.x, right.y, right.width, upper_h);
-        let lower = Rect::new(
-            right.x,
-            right.y + upper_h,
-            right.width,
-            right.height - upper_h,
-        );
-        match &self.inspector {
-            Inspector::Changes => self.draw_changes(buf, upper, g),
-            Inspector::Action(p) => self.draw_viewed(buf, upper, *p, g),
-            Inspector::Tree(files, untracked) => {
-                self.draw_tree_diff(buf, upper, files, untracked, g)
-            }
-        }
-        match &self.dock {
-            _ if self.ending => draw_end(buf, lower, g),
-            Some(dock) => dock.draw(buf, lower, plan, self.focus == 2, g),
-            None => self.draw_console(buf, lower, g),
-        }
-    }
-
-    /// `[v]`: the action in full, its planned diff or its block; the dock stays open (D90).
-    fn draw_viewed(&self, buf: &mut Buffer, area: Rect, p: (usize, usize, usize), g: Glyphs) {
-        let plan = self.plan();
-        let Some(action) = self.action(p) else {
-            return;
-        };
-        let line = plan.source.line_col(action.span.start).line;
-        band(
-            buf,
-            area,
-            self.focus == 1,
-            "ACTION",
-            &format!("line {line} of the plan"),
-            g,
-        );
-        let mut pen = Pen::new(buf, area.x + 2, area.y + 1, area.right(), g);
-        pen.glyph(tree::kind_glyph(action), bold(tree::kind_color(action)))
-            .gap(1);
-        pen.text(&tree::label(plan, action), bold(Token::Fg));
-        let rest = Rect::new(
-            area.x + 1,
-            area.y + 2,
-            area.width - 1,
-            area.height.saturating_sub(2),
-        );
-        if let Some(diff) = diff::planned(plan, &action.kind) {
-            diff::header(buf, rest, &diff, ("PLANNED", Token::Fg2), "", g);
-            let rows = Rect::new(
-                rest.x,
-                rest.y + 1,
-                rest.width,
-                rest.height.saturating_sub(1),
-            );
-            diff::draw_rows(buf, rows, &diff.rows, 0, g);
-            return;
-        }
-        let body = match &action.kind {
-            ActionKind::RunScript(s) | ActionKind::Commit(s) => plan.text(&s.body),
-            ActionKind::Manual { text, .. } | ActionKind::Note { text } => plan.text(text),
-            _ => "",
-        };
-        for (i, l) in body.lines().take(usize::from(rest.height)).enumerate() {
-            let mut pen = Pen::new(
-                buf,
-                rest.x + 1,
-                rest.y + u16::try_from(i).unwrap_or(0),
-                rest.right(),
-                g,
-            );
-            pen.text(&text::right(&(i + 1).to_string(), 4), fg(Token::Fg3))
-                .gap(2)
-                .text(l, fg(Token::Fg));
-        }
-    }
-
-    /// `[d]`: the working tree against HEAD, and the untracked files.
-    fn draw_tree_diff(
-        &self,
-        buf: &mut Buffer,
-        area: Rect,
-        files: &[FileDiff],
-        untracked: &[String],
-        g: Glyphs,
-    ) {
-        band(
-            buf,
-            area,
-            self.focus == 1,
-            "DIFF",
-            "git diff HEAD, and the untracked files",
-            g,
-        );
-        let mut y = area.y + 1;
-        for file in files {
-            if y + 1 >= area.bottom() {
-                return;
-            }
-            let header = Rect::new(area.x + 1, y, area.width - 1, 1);
-            diff::header(buf, header, file, ("WORKING TREE", Token::Act), "", g);
-            let n = u16::try_from(file.rows.len())
-                .unwrap_or(u16::MAX)
-                .min(area.bottom() - y - 1);
-            diff::draw_rows(
-                buf,
-                Rect::new(area.x + 1, y + 1, area.width - 1, n),
-                &file.rows,
-                0,
-                g,
-            );
-            y += n + 1;
-        }
-        for path in untracked {
-            if y >= area.bottom() {
-                return;
-            }
-            Pen::new(buf, area.x + 2, y, area.right(), g)
-                .text("?? ", fg(Token::Warn))
-                .text(path, fg(Token::Fg));
-            y += 1;
-        }
-        if files.is_empty() && untracked.is_empty() {
-            Pen::new(buf, area.x + 2, y, area.right(), g)
-                .text("no changes against HEAD", fg(Token::Fg2));
-        }
-    }
-
-    fn draw_changes(&self, buf: &mut Buffer, area: Rect, g: Glyphs) {
-        let task = self
-            .current
-            .map(|t| self.plan().tasks[t].id.raw.to_string());
-        let n = self.changes.len();
-        let detail = match &task {
-            Some(id) => format!(
-                "task {id} {} {n} file{}",
-                g.get(Glyph::Dot),
-                if n == 1 { "" } else { "s" }
-            ),
-            None => String::new(),
-        };
-        band(buf, area, self.focus == 1, "CHANGES", &detail, g);
-        if n == 0 {
-            return;
-        }
-        let shown: Vec<FileDiff> = self
-            .changes
-            .iter()
-            .map(|planned| {
-                self.on_disk
-                    .iter()
-                    .find(|d| d.path == planned.path)
-                    .cloned()
-                    .unwrap_or_else(|| planned.clone())
-            })
-            .collect();
-        let mut pen = Pen::new(buf, area.x + 2, area.y + 1, area.right(), g);
-        for (i, f) in shown.iter().enumerate() {
-            let (add, del) = f.counts();
-            let style = if i == self.file {
-                bold(Token::Fg)
-            } else {
-                fg(Token::Fg2)
-            };
-            pen.text(&f.path, style).gap(1);
-            if add > 0 {
-                pen.text(&format!("+{add}"), fg(Token::Fg2)).gap(1);
-            }
-            if del > 0 {
-                pen.text(&format!("{}{del}", g.get(Glyph::Delete)), fg(Token::Fg2))
-                    .gap(1);
-            }
-            pen.gap(2);
-        }
-        hrule(buf, area.x + 1, area.right(), area.y + 2, g);
-        let file = &shown[self.file.min(n - 1)];
-        let header = Rect::new(
-            area.x + 1,
-            area.y + 3,
-            area.width - 1,
-            area.height.saturating_sub(3),
-        );
-        let chip = self.chip(&file.path);
-        let detail = match chip.0 {
-            "APPLIED" => "on disk, not committed",
-            "COMMITTED" => "in HEAD",
-            _ => "not written yet",
-        };
-        diff::header(buf, header, file, chip, detail, g);
-        let rows = Rect::new(
-            header.x,
-            header.y + 1,
-            header.width,
-            header.height.saturating_sub(1),
-        );
-        diff::draw_rows(buf, rows, &file.rows, 0, g);
-    }
-
-    fn draw_console(&self, buf: &mut Buffer, area: Rect, g: Glyphs) {
-        band(buf, area, self.focus == 2, "CONSOLE", "", g);
-        let mut pen = Pen::new(buf, area.x + 13, area.y, area.right(), g);
-        for (i, name) in ["all", "events", "output", "verify", "warnings"]
-            .iter()
-            .enumerate()
-        {
-            let on_ = usize::from(self.filter) == i + 1;
-            let style = if on_ {
-                bold(Token::Act).bg(Token::Bg1.color())
-            } else {
-                on(Token::Fg3, Token::Bg1)
-            };
-            pen.text(name, style).gap(3);
-        }
-        let follow = if self.follow {
-            format!("{} following", g.get(Glyph::Follow))
-        } else {
-            "f follows".to_owned()
-        };
-        Pen::new(buf, area.x, area.y, area.right().saturating_sub(1), g)
-            .right(&follow, on(Token::Fg3, Token::Bg1));
-        let lines = self.shown();
-        let live = self.active() && self.dock.is_none();
-        let height = usize::from(area.height.saturating_sub(1 + u16::from(live)));
-        let end = if self.follow {
-            lines.len()
-        } else {
-            (self.scroll + 1).min(lines.len())
-        };
-        let start = end.saturating_sub(height);
-        for (i, line) in lines[start..end].iter().enumerate() {
-            let y = area.y + 1 + u16::try_from(i).unwrap_or(0);
-            let mut pen = Pen::new(buf, area.x + 2, y, area.right(), g);
-            pen.text(&clock(line.at), fg(Token::Fg3));
-            if line.label == Label::Err {
-                pen.glyph(Glyph::Select, fg(Token::Warn));
-            } else {
-                pen.gap(1);
-            }
-            pen.cell(line.label.word(), 8, line.label.style());
-            let color = if line.warning {
-                Token::Warn
-            } else if line.label == Label::Run {
-                Token::Act
-            } else {
-                Token::Fg
-            };
-            pen.text(&line.text, fg(color));
-        }
-        if live {
-            let y = area.y + 1 + u16::try_from(end - start).unwrap_or(0);
-            let running = self
-                .acts
-                .values()
-                .filter_map(|a| match a {
-                    Act::Running(s) => Some(*s),
-                    _ => None,
-                })
-                .max();
-            let mut pen = Pen::new(buf, area.x + 2, y, area.right(), g);
-            pen.glyph(Glyph::Spin(self.frame), bold(Token::Act)).gap(1);
-            let what = match running {
-                Some(_) => "running".to_owned(),
-                None => "working".to_owned(),
-            };
-            pen.text(
-                &format!("{what} {} {}", g.get(Glyph::Dot), self.assumed.describe()),
-                fg(Token::Fg2),
-            );
-        }
-    }
-}
-
-/// The Ctrl-C confirm (D91): planrun ends as an interrupt ends it; resume goes on.
-fn draw_end(buf: &mut Buffer, area: Rect, g: Glyphs) {
-    crate::draw::fill(
-        buf,
-        Rect::new(area.x, area.y, area.width, 1),
-        on(Token::Fg, Token::Bg1),
-    );
-    let mut pen = Pen::new(buf, area.x, area.y, area.right(), g);
-    pen.glyph(Glyph::Band, on(Token::Warn, Token::Bg1)).gap(1);
-    pen.glyph(Glyph::Waiting, bold(Token::Warn).bg(Token::Bg1.color()))
-        .gap(1);
-    pen.text("END PLANRUN", bold(Token::Warn).bg(Token::Bg1.color()))
-        .gap(2);
-    pen.text("ctrl+c", on(Token::Fg2, Token::Bg1));
-    let lines = [
-        "planrun ends now, as an interrupt ends it: every session's process tree is killed,",
-        "the running block stops mid-way, and no run-end is written.",
-        "`planrun resume` (or History, F4) goes on from the journal.",
-    ];
-    for (i, l) in lines.iter().enumerate() {
-        Pen::new(
-            buf,
-            area.x + 2,
-            area.y + 2 + u16::try_from(i).unwrap_or(0),
-            area.right(),
-            g,
-        )
-        .text(l, fg(Token::Fg2));
-    }
-    let y = area.bottom().saturating_sub(3);
-    let mut pen = Pen::new(buf, area.x + 2, y, area.right(), g);
-    pen.chip("y", "end planrun now", Token::Bg0)
-        .gap(3)
-        .chip("n", "keep running", Token::Bg0);
 }
 
 fn outcome_word(outcome: Outcome) -> &'static str {
```

```powershell
git apply --whitespace=nowarn "$env:TEMP\p8-t1-crates-planrun-tui-src-run-rs.patch"
Remove-Item "$env:TEMP\p8-t1-crates-planrun-tui-src-run-rs.patch"
```

File `crates/planrun-tui/src/run/draw.rs` (full contents):

```rust
//! Drawing the run view: the navigator, CHANGES or the viewed action, and the console or the
//! dock (docs/tui-design.md §6.C). The state it draws lives in the parent module.

use super::*;

impl Run {
    /// Draws the run view in `area`.
    pub fn draw(&self, buf: &mut Buffer, area: Rect, g: Glyphs) {
        let plan = self.plan();
        let nav = Rect::new(area.x, area.y, tree::WIDTH, area.height);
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
        let right = Rect::new(
            area.x + tree::WIDTH,
            area.y,
            area.width - tree::WIDTH,
            area.height,
        );
        let upper_h = right.height * 55 / 100;
        let upper = Rect::new(right.x, right.y, right.width, upper_h);
        let lower = Rect::new(
            right.x,
            right.y + upper_h,
            right.width,
            right.height - upper_h,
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
            self.focus == 1,
            "ACTION",
            &format!("line {line} of the plan"),
            g,
        );
        let mut pen = Pen::new(buf, area.x + 2, area.y + 1, area.right(), g);
        pen.glyph(tree::kind_glyph(action), bold(tree::kind_color(action)))
            .gap(1);
        pen.text(&tree::label(plan, action), bold(Token::Fg));
        let rest = Rect::new(
            area.x + 1,
            area.y + 2,
            area.width - 1,
            area.height.saturating_sub(2),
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
            self.focus == 1,
            "DIFF",
            "git diff HEAD, and the untracked files",
            g,
        );
        let mut y = area.y + 1;
        for file in files {
            if y + 1 >= area.bottom() {
                return;
            }
            let header = Rect::new(area.x + 1, y, area.width - 1, 1);
            diff::header(buf, header, file, ("WORKING TREE", Token::Act), "", g);
            let n = u16::try_from(file.rows.len())
                .unwrap_or(u16::MAX)
                .min(area.bottom() - y - 1);
            diff::draw_rows(
                buf,
                Rect::new(area.x + 1, y + 1, area.width - 1, n),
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
            Pen::new(buf, area.x + 2, y, area.right(), g)
                .text("?? ", fg(Token::Warn))
                .text(path, fg(Token::Fg));
            y += 1;
        }
        if files.is_empty() && untracked.is_empty() {
            Pen::new(buf, area.x + 2, y, area.right(), g)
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
        band(buf, area, self.focus == 1, "CHANGES", &detail, g);
        if n == 0 {
            return;
        }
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
        let mut pen = Pen::new(buf, area.x + 2, area.y + 1, area.right(), g);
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
        hrule(buf, area.x + 1, area.right(), area.y + 2, g);
        let file = &shown[self.file.min(n - 1)];
        let header = Rect::new(
            area.x + 1,
            area.y + 3,
            area.width - 1,
            area.height.saturating_sub(3),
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
        band(buf, area, self.focus == 2, "CONSOLE", "", g);
        let mut pen = Pen::new(buf, area.x + 13, area.y, area.right(), g);
        for (i, name) in ["all", "events", "output", "verify", "warnings"]
            .iter()
            .enumerate()
        {
            let on_ = usize::from(self.filter) == i + 1;
            let style = if on_ {
                bold(Token::Act).bg(Token::Bg1.color())
            } else {
                on(Token::Fg3, Token::Bg1)
            };
            pen.text(name, style).gap(3);
        }
        let follow = if self.follow {
            format!("{} following", g.get(Glyph::Follow))
        } else {
            "f follows".to_owned()
        };
        Pen::new(buf, area.x, area.y, area.right().saturating_sub(1), g)
            .right(&follow, on(Token::Fg3, Token::Bg1));
        let lines = self.shown();
        let live = self.active() && self.dock.is_none();
        let height = usize::from(area.height.saturating_sub(1 + u16::from(live)));
        let end = if self.follow {
            lines.len()
        } else {
            (self.scroll + 1).min(lines.len())
        };
        let start = end.saturating_sub(height);
        for (i, line) in lines[start..end].iter().enumerate() {
            let y = area.y + 1 + u16::try_from(i).unwrap_or(0);
            let mut pen = Pen::new(buf, area.x + 2, y, area.right(), g);
            pen.text(&clock(line.at), fg(Token::Fg3));
            if line.label == Label::Err {
                pen.glyph(Glyph::Select, fg(Token::Warn));
            } else {
                pen.gap(1);
            }
            pen.cell(line.label.word(), 8, line.label.style());
            let color = if line.warning {
                Token::Warn
            } else if line.label == Label::Run {
                Token::Act
            } else {
                Token::Fg
            };
            pen.text(&line.text, fg(color));
        }
        if live {
            let y = area.y + 1 + u16::try_from(end - start).unwrap_or(0);
            let running = self
                .acts
                .values()
                .filter_map(|a| match a {
                    Act::Running(s) => Some(*s),
                    _ => None,
                })
                .max();
            let mut pen = Pen::new(buf, area.x + 2, y, area.right(), g);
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

/// The Ctrl-C confirm (D91): planrun ends as an interrupt ends it; resume goes on.
fn draw_end(buf: &mut Buffer, area: Rect, g: Glyphs) {
    crate::draw::fill(
        buf,
        Rect::new(area.x, area.y, area.width, 1),
        on(Token::Fg, Token::Bg1),
    );
    let mut pen = Pen::new(buf, area.x, area.y, area.right(), g);
    pen.glyph(Glyph::Band, on(Token::Warn, Token::Bg1)).gap(1);
    pen.glyph(Glyph::Waiting, bold(Token::Warn).bg(Token::Bg1.color()))
        .gap(1);
    pen.text("END PLANRUN", bold(Token::Warn).bg(Token::Bg1.color()))
        .gap(2);
    pen.text("ctrl+c", on(Token::Fg2, Token::Bg1));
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
            area.right(),
            g,
        )
        .text(l, fg(Token::Fg2));
    }
    let y = area.bottom().saturating_sub(3);
    let mut pen = Pen::new(buf, area.x + 2, y, area.right(), g);
    pen.chip("y", "end planrun now", Token::Bg0)
        .gap(3)
        .chip("n", "keep running", Token::Bg0);
}
```

**Step 2 — verify**

Targeted: the TUI's tests, the five snapshots unchanged:

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; cargo test -p planrun-tui
```

Expected (exit code 0; summary lines):

```text
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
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
  git add -- crates/planrun-tui/src/dock.rs crates/planrun-tui/src/dock/draw.rs crates/planrun-tui/src/inspect.rs crates/planrun-tui/src/inspect/draw.rs crates/planrun-tui/src/run.rs crates/planrun-tui/src/run/draw.rs
  $verified = [ordered]@{
      'crates/planrun-tui/src/dock.rs' = 'd6aa375d73099080ebce5e5935e0c7adc7277cac'
      'crates/planrun-tui/src/dock/draw.rs' = '85f55995b852c3a6f89c091fa72dbd1b4b211699'
      'crates/planrun-tui/src/inspect.rs' = '7a906fac85f914c803a004ca7de9b3015e8627a9'
      'crates/planrun-tui/src/inspect/draw.rs' = 'ed19964a7966b69c5ed015186612466e993d05db'
      'crates/planrun-tui/src/run.rs' = '0a0be808734fdb5db681036ca0008201aa6853d4'
      'crates/planrun-tui/src/run/draw.rs' = '9733fca384154fd640dfffe261932cb3951e345e'
  }
  $differ = @($verified.Keys | Where-Object { (git rev-parse ":$_") -ne $verified[$_] })
  if ($differ.Count -eq 0) { git commit -m "P8-T1: split run, inspect and dock into state and drawing" }
  else { "staged files differ from the verified tree: $($differ -join ', ')" }
} else { "the gate failed (exit code $gate): fix the task before committing" }
git status --porcelain
```

Expected: the commit, then no output from `git status --porcelain`. A line naming files instead of the commit means those files differ from the verified tree.

### P8-T2: surfaces and gaps instead of hairlines

**Goal:** D98's surfaces. `theme::Token` gains `side`, `sideband`, `well`, `wellband` and `gut`, with their 256 indices pinned by a test so that adjacent regions never share one. `draw::band` takes a `Surface` and fills the whole panel (the band on the surface's band colour, text on it sets no background); `draw::plan_regions` lays out the plan view with a gut column and a gut row where the hairlines were; `draw::body` is a panel's body with one padding column each side and the blank row under the band. `Pen::chip` loses its band parameter. The navigator is on `side`, the inspector, Plans and History on `bg0` with `bg1` bands, the console, the dry run, the picker, the dock and the Ctrl-C confirm on `well`. Every snapshot changes: the `│` column becomes `gut`, the right side moves down one row, the backgrounds are the new tokens.

**Files**

- Modify `crates/planrun-tui/src/chrome.rs`
- Modify `crates/planrun-tui/src/dock/draw.rs`
- Modify `crates/planrun-tui/src/draw.rs`
- Modify `crates/planrun-tui/src/history.rs`
- Modify `crates/planrun-tui/src/inspect/draw.rs`
- Modify `crates/planrun-tui/src/plans.rs`
- Modify `crates/planrun-tui/src/preview.rs`
- Modify `crates/planrun-tui/src/run/draw.rs`
- Modify `crates/planrun-tui/src/theme.rs`
- Modify `crates/planrun-tui/src/tree.rs`
- Modify `crates/planrun-tui/tests/snapshots/inspect__inspect_shows_the_selected_patch_its_verdict_and_the_dry_run.snap`
- Modify `crates/planrun-tui/tests/snapshots/palette__the_palette_lists_the_registry_and_runs_the_chosen_command.snap`
- Modify `crates/planrun-tui/tests/snapshots/plans__the_plans_view_lists_every_file_with_its_check_and_run.snap`
- Modify `crates/planrun-tui/tests/snapshots/plans__without_a_directory_the_plans_view_lists_the_discovered_plans.snap`

Over 300 lines, so they come as exact diffs: `crates/planrun-tui/src/dock/draw.rs`, `crates/planrun-tui/src/history.rs`, `crates/planrun-tui/src/inspect/draw.rs`, `crates/planrun-tui/src/plans.rs`, `crates/planrun-tui/src/preview.rs`, `crates/planrun-tui/src/run/draw.rs`.

**Step 1 — write the files**

File `crates/planrun-tui/src/chrome.rs` (full contents):

```rust
//! The shell every view shares (docs/tui-design.md §3): the header band with the crumbs and the
//! state on the right, the footer's contextual keys (from 30 rows up) and its navigation line
//! with the target, the plans directory and the update indicator pinned bottom-right.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

use crate::draw::{Pen, fill};
use crate::glyph::{Glyph, Glyphs};
use crate::jobs::{Context, UpdateState};
use crate::text;
use crate::theme::{Token, bold, on};

/// The smallest terminal v1 lays out (§11): below it the TUI says so.
pub const MIN: (u16, u16) = (100, 30);

/// The views F2–F4 switch between, and F1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    /// F1.
    Help,
    /// F2.
    Plans,
    /// F3.
    Plan,
    /// F4.
    History,
}

/// The header: ` PLANRUN  crumb › crumb › current`, and `right` ending one cell before the edge.
pub fn header(
    buf: &mut Buffer,
    area: Rect,
    crumbs: &[String],
    right: &[(String, Style)],
    g: Glyphs,
) {
    let row = Rect::new(area.x, area.y, area.width, 1);
    fill(buf, row, on(Token::Fg, Token::Bg1));
    let right_w: usize = right.iter().map(|(s, _)| text::width(s)).sum();
    let crumbs_end = area
        .right()
        .saturating_sub(u16::try_from(right_w).unwrap_or(u16::MAX) + 2);
    let mut pen = Pen::new(buf, area.x + 1, area.y, crumbs_end, g);
    pen.text("PLANRUN", bold(Token::Fg).bg(Token::Bg1.color()))
        .gap(2);
    for (i, crumb) in crumbs.iter().enumerate() {
        if i > 0 {
            pen.text(
                &format!(" {} ", g.get(Glyph::Crumb)),
                on(Token::Fg3, Token::Bg1),
            );
        }
        let style = if i + 1 == crumbs.len() {
            bold(Token::Fg).bg(Token::Bg1.color())
        } else {
            on(Token::Fg2, Token::Bg1)
        };
        pen.text(crumb, style);
    }
    let start = area
        .right()
        .saturating_sub(u16::try_from(right_w).unwrap_or(0) + 1);
    let mut pen = Pen::new(buf, start, area.y, area.right().saturating_sub(1), g);
    for (s, style) in right {
        pen.text(s, *style);
    }
}

/// The contextual keys: chips on bg1, three cells apart.
pub fn keys(buf: &mut Buffer, area: Rect, y: u16, keys: &[(String, String)], g: Glyphs) {
    let row = Rect::new(area.x, y, area.width, 1);
    fill(buf, row, on(Token::Fg, Token::Bg1));
    let mut pen = Pen::new(buf, area.x + 1, y, area.right(), g);
    for (i, (key, label)) in keys.iter().enumerate() {
        if i > 0 {
            pen.gap(3);
        }
        pen.chip(key, label);
    }
}

/// The navigation line: F1–F4 (the active one in act on bg2), the target and the plans
/// directory, and the update indicator, never green or red.
pub fn nav(
    buf: &mut Buffer,
    area: Rect,
    y: u16,
    active: Nav,
    ctx: &Context,
    update: &UpdateState,
    g: Glyphs,
) {
    let row = Rect::new(area.x, y, area.width, 1);
    fill(buf, row, on(Token::Fg, Token::Bg1));
    let (indicator, style) = indicator(update, &ctx.version, g);
    let end = area
        .right()
        .saturating_sub(u16::try_from(text::width(&indicator)).unwrap_or(0) + 2);
    let mut pen = Pen::new(buf, area.x + 1, y, end, g);
    let tabs = [
        (Nav::Help, "F1 Help"),
        (Nav::Plans, "F2 Plans"),
        (Nav::Plan, "F3 Plan"),
        (Nav::History, "F4 History"),
    ];
    for (i, (nav, label)) in tabs.iter().enumerate() {
        if i > 0 {
            pen.gap(1);
        }
        let style = if *nav == active {
            bold(Token::Act).bg(Token::Bg2.color())
        } else {
            on(Token::Fg3, Token::Bg1)
        };
        pen.text(&format!(" {label} "), style);
    }
    pen.gap(4);
    pen.text("target ", on(Token::Fg3, Token::Bg1))
        .text(&ctx.target, on(Token::Fg2, Token::Bg1))
        .text(
            &format!("  {}  plans ", g.get(Glyph::Dot)),
            on(Token::Fg3, Token::Bg1),
        )
        .text(&ctx.plans_label, on(Token::Fg2, Token::Bg1));
    let mut pen = Pen::new(buf, end, y, area.right().saturating_sub(1), g);
    pen.right(&indicator, style);
}

fn indicator(update: &UpdateState, version: &str, g: Glyphs) -> (String, Style) {
    match update {
        UpdateState::Unchecked | UpdateState::Current => {
            (format!("planrun {version}"), on(Token::Fg3, Token::Bg1))
        }
        UpdateState::Available(v) => (
            format!("{} {v} available", g.get(Glyph::Up)),
            on(Token::Meta, Token::Bg1),
        ),
        UpdateState::Failed => ("update check failed".to_owned(), on(Token::Fg3, Token::Bg1)),
    }
}

/// The notice below 100 × 30 (§11): the run, if any, goes on underneath.
pub fn too_small(buf: &mut Buffer, area: Rect, g: Glyphs) {
    let lines = [
        "terminal too small".to_owned(),
        format!("needs {} {} {}", MIN.0, "×", MIN.1),
        format!("now {} {} {}", area.width, "×", area.height),
    ];
    let top = area.y + area.height / 2 - 1;
    for (i, line) in lines.iter().enumerate() {
        let w = u16::try_from(text::width(line)).unwrap_or(0);
        let x = area.x + area.width.saturating_sub(w) / 2;
        let style = if i == 0 {
            bold(Token::Fg)
        } else {
            on(Token::Fg3, Token::Bg0)
        };
        let mut pen = Pen::new(buf, x, top + u16::try_from(i).unwrap_or(0), area.right(), g);
        pen.text(line, style);
    }
}
```

File `crates/planrun-tui/src/dock/draw.rs` (exact diff; save the block as `$env:TEMP\p8-t2-crates-planrun-tui-src-dock-draw-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/dock/draw.rs b/crates/planrun-tui/src/dock/draw.rs
index 85f5599..dedfb7c 100644
--- a/crates/planrun-tui/src/dock/draw.rs
+++ b/crates/planrun-tui/src/dock/draw.rs
@@ -2,6 +2,7 @@
 //! (docs/tui-design.md §6.D). The state it answers lives in the parent module.
 
 use super::*;
+use crate::draw::Surface;
 
 impl Dock {
     /// The band's title: glyph, words, colour.
@@ -354,24 +355,26 @@ impl Dock {
         out
     }
 
-    /// Draws the dock over `area`.
+    /// Draws the dock over `area`, on the console's surface (D98).
     pub fn draw(&self, buf: &mut Buffer, area: Rect, plan: &Plan, focused: bool, g: Glyphs) {
+        let surface = Surface::Well;
+        fill(buf, area, on(Token::Fg, surface.bg()));
         fill(
             buf,
             Rect::new(area.x, area.y, area.width, 1),
-            on(Token::Fg, Token::Bg1),
+            on(Token::Fg, surface.band()),
         );
         let (glyph, title, detail) = self.title();
         let mut pen = Pen::new(buf, area.x, area.y, area.right(), g);
-        pen.glyph(Glyph::Band, on(Token::Warn, Token::Bg1)).gap(1);
+        pen.glyph(Glyph::Band, fg(Token::Warn)).gap(1);
         let title_style = if focused {
             bold(Token::Warn)
         } else {
             fg(Token::Warn)
         };
-        pen.glyph(glyph, title_style.bg(Token::Bg1.color())).gap(1);
-        pen.text(title, title_style.bg(Token::Bg1.color())).gap(2);
-        pen.text(detail, on(Token::Fg2, Token::Bg1));
+        pen.glyph(glyph, title_style).gap(1);
+        pen.text(title, title_style).gap(2);
+        pen.text(detail, fg(Token::Fg2));
         if let Some(at) = self.question.at
             && let Some(task) = plan.tasks.get(at.task)
         {
@@ -380,10 +383,8 @@ impl Dock {
                 .get(at.step)
                 .and_then(|s| s.number)
                 .map_or_else(String::new, |n| format!(" {} step {n}", g.get(Glyph::Dot)));
-            Pen::new(buf, area.x, area.y, area.right().saturating_sub(1), g).right(
-                &format!("{}{step}", task.id.raw),
-                on(Token::Fg3, Token::Bg1),
-            );
+            Pen::new(buf, area.x, area.y, area.right().saturating_sub(1), g)
+                .right(&format!("{}{step}", task.id.raw), fg(Token::Fg3));
         }
         let answers_h = 3;
         let body_area = Rect::new(
@@ -448,7 +449,7 @@ impl Dock {
                     if i > 0 {
                         pen.gap(3);
                     }
-                    pen.chip(key_name(*c), c.label(), Token::Bg0);
+                    pen.chip(key_name(*c), c.label());
                 }
                 if self.armed {
                     Pen::new(buf, area.x, area.y + 1, area.right(), g).text(
```

```powershell
git apply --whitespace=nowarn "$env:TEMP\p8-t2-crates-planrun-tui-src-dock-draw-rs.patch"
Remove-Item "$env:TEMP\p8-t2-crates-planrun-tui-src-dock-draw-rs.patch"
```

File `crates/planrun-tui/src/draw.rs` (full contents):

```rust
//! Painting on the cell grid: a pen that writes styled text left to right on one row, key chips,
//! surfaces with their bands, the gaps between them, and section rules. Every view draws through
//! these, so the spacing rules live in one place (D98: regions are surfaces, not hairlines).

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

use crate::glyph::{Glyph, Glyphs};
use crate::text;
use crate::theme::{Token, bold, fg, on};

/// Writes styled text along one row, from `x` up to `right` (exclusive); text past `right` is
/// cut with an ellipsis.
pub struct Pen<'b> {
    buf: &'b mut Buffer,
    /// The next column.
    pub x: u16,
    y: u16,
    right: u16,
    glyphs: Glyphs,
}

impl<'b> Pen<'b> {
    /// A pen at (`x`, `y`) that stops before `right`.
    pub fn new(buf: &'b mut Buffer, x: u16, y: u16, right: u16, glyphs: Glyphs) -> Pen<'b> {
        Pen {
            buf,
            x,
            y,
            right,
            glyphs,
        }
    }

    /// The cells left before `right`.
    pub fn room(&self) -> usize {
        usize::from(self.right.saturating_sub(self.x))
    }

    /// Writes `s` in `style`.
    pub fn text(&mut self, s: &str, style: Style) -> &mut Self {
        let room = self.room();
        if room == 0 {
            return self;
        }
        let shown = text::fit(s, room, self.glyphs.get(Glyph::Ellipsis));
        let w = text::width(&shown);
        self.buf.set_stringn(self.x, self.y, &shown, room, style);
        self.x += u16::try_from(w).unwrap_or(u16::MAX);
        self
    }

    /// Writes `glyph` in `style`.
    pub fn glyph(&mut self, glyph: Glyph, style: Style) -> &mut Self {
        let s = self.glyphs.get(glyph);
        self.text(s, style)
    }

    /// Skips `n` cells.
    pub fn gap(&mut self, n: u16) -> &mut Self {
        self.x = (self.x + n).min(self.right);
        self
    }

    /// Moves to column `x` (never backwards).
    pub fn to(&mut self, x: u16) -> &mut Self {
        self.x = self.x.max(x).min(self.right);
        self
    }

    /// Writes `s` so that it ends at `right` (or right after what is already written).
    pub fn right(&mut self, s: &str, style: Style) -> &mut Self {
        let w = u16::try_from(text::width(s)).unwrap_or(u16::MAX);
        let at = self.right.saturating_sub(w).max(self.x);
        self.x = at;
        self.text(s, style)
    }

    /// Writes `s` padded or cut to exactly `cells` cells.
    pub fn cell(&mut self, s: &str, cells: u16, style: Style) -> &mut Self {
        let start = self.x;
        self.text(
            &text::fit(s, usize::from(cells), self.glyphs.get(Glyph::Ellipsis)),
            style,
        );
        self.x = (start + cells).min(self.right);
        self
    }

    /// A key chip: ` key ` in bold on bg2, then `label` in fg2 on what is under it.
    pub fn chip(&mut self, key: &str, label: &str) -> &mut Self {
        self.text(&format!(" {key} "), bold(Token::Fg).bg(Token::Bg2.color()));
        self.text(&format!(" {label}"), fg(Token::Fg2))
    }
}

/// Fills `area` with `style` (spaces).
pub fn fill(buf: &mut Buffer, area: Rect, style: Style) {
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            if let Some(cell) = buf.cell_mut((x, y)) {
                cell.reset();
                cell.set_style(style);
            }
        }
    }
}

/// A region's surface (D98): its background and its title band's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    /// bg0, its bands bg1: the inspector, Plans and History.
    Base,
    /// The navigator.
    Side,
    /// The console, the dry run and the dock.
    Well,
}

impl Surface {
    /// The surface's background.
    pub fn bg(self) -> Token {
        match self {
            Surface::Base => Token::Bg0,
            Surface::Side => Token::Side,
            Surface::Well => Token::Well,
        }
    }

    /// Its title band's background.
    pub fn band(self) -> Token {
        match self {
            Surface::Base => Token::Bg1,
            Surface::Side => Token::SideBand,
            Surface::Well => Token::WellBand,
        }
    }
}

/// A gap between regions: `area` filled with gut.
pub fn gut(buf: &mut Buffer, area: Rect) {
    fill(buf, area, on(Token::Fg, Token::Gut));
}

/// The plan view's regions in `area`: the navigator (`width` columns, its gap included), the
/// upper and the lower right region, the gaps between them filled with gut.
pub fn plan_regions(buf: &mut Buffer, area: Rect, width: u16) -> (Rect, Rect, Rect) {
    let nav = Rect::new(area.x, area.y, width.saturating_sub(1), area.height);
    gut(buf, Rect::new(nav.right(), area.y, 1, area.height));
    let right = Rect::new(
        area.x + width,
        area.y,
        area.width.saturating_sub(width),
        area.height,
    );
    let upper_h = right.height * 55 / 100;
    let upper = Rect::new(right.x, right.y, right.width, upper_h);
    gut(buf, Rect::new(right.x, right.y + upper_h, right.width, 1));
    let lower = Rect::new(
        right.x,
        right.y + upper_h + 1,
        right.width,
        right.height.saturating_sub(upper_h + 1),
    );
    (nav, upper, lower)
}

/// A horizontal hairline on row `y` from `left` to `right` (exclusive).
pub fn hrule(buf: &mut Buffer, left: u16, right: u16, y: u16, glyphs: Glyphs) {
    let line = glyphs
        .get(Glyph::HRule)
        .repeat(usize::from(right.saturating_sub(left)));
    buf.set_string(left, y, line, fg(Token::Rule));
}

/// A section title in a panel: `TITLE ───── right`, the title bold fg3, the rule to `right`.
pub fn section(
    buf: &mut Buffer,
    area: Rect,
    y: u16,
    title: &str,
    tail: &[(String, Style)],
    glyphs: Glyphs,
) {
    let tail_w: usize = tail.iter().map(|(s, _)| text::width(s)).sum();
    let mut pen = Pen::new(buf, area.x, y, area.right(), glyphs);
    pen.text(title, bold(Token::Fg3)).gap(1);
    let rule_end = usize::from(area.right()).saturating_sub(tail_w + usize::from(!tail.is_empty()));
    let n = rule_end.saturating_sub(usize::from(pen.x));
    pen.text(&glyphs.get(Glyph::HRule).repeat(n), fg(Token::Rule));
    if !tail.is_empty() {
        pen.gap(1);
        for (s, style) in tail {
            pen.text(s, *style);
        }
    }
}

/// A panel: `area` filled with its surface, the band on its first row with `▎` and the title in
/// act bold when the panel has focus, the title in fg2 bold otherwise, then `detail` in fg3. The
/// row under the band stays blank; text drawn on the band later sets no background, so it
/// takes the band's. Returns the column after `detail`.
pub fn band(
    buf: &mut Buffer,
    area: Rect,
    surface: Surface,
    focused: bool,
    title: &str,
    detail: &str,
    glyphs: Glyphs,
) -> u16 {
    fill(buf, area, on(Token::Fg, surface.bg()));
    let row = Rect::new(area.x, area.y, area.width, 1);
    fill(buf, row, on(Token::Fg, surface.band()));
    let mut pen = Pen::new(buf, area.x, area.y, area.right(), glyphs);
    if focused {
        pen.glyph(Glyph::Focus, fg(Token::Act)).gap(1);
        pen.text(title, bold(Token::Act));
    } else {
        pen.gap(2);
        pen.text(title, bold(Token::Fg2));
    }
    pen.gap(2).text(detail, fg(Token::Fg3));
    pen.x
}

/// A panel's body below its band and the blank row, one padding column inside each side.
pub fn body(area: Rect) -> Rect {
    Rect::new(
        area.x + 1,
        area.y + 2,
        area.width.saturating_sub(2),
        area.height.saturating_sub(2),
    )
}

/// The selected row's style: bg2 under the whole row, `▌` in act at its first cell.
pub fn select_row(buf: &mut Buffer, area: Rect, y: u16, glyphs: Glyphs) {
    for x in area.left()..area.right() {
        if let Some(cell) = buf.cell_mut((x, y)) {
            cell.set_bg(Token::Bg2.color());
        }
    }
    buf.set_string(
        area.x,
        y,
        glyphs.get(Glyph::Select),
        on(Token::Act, Token::Bg2),
    );
}

/// `style` made bold.
pub fn strong(style: Style) -> Style {
    style.add_modifier(Modifier::BOLD)
}
```

File `crates/planrun-tui/src/history.rs` (exact diff; save the block as `$env:TEMP\p8-t2-crates-planrun-tui-src-history-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/history.rs b/crates/planrun-tui/src/history.rs
index 396d1d1..77e2f55 100644
--- a/crates/planrun-tui/src/history.rs
+++ b/crates/planrun-tui/src/history.rs
@@ -12,7 +12,7 @@ use ratatui::style::Style;
 use planrun_exec::journal::{self, End, Line, Record};
 use planrun_exec::runner::resume::analyse;
 
-use crate::draw::{Pen, band, section, select_row};
+use crate::draw::{Pen, Surface, band, section, select_row};
 use crate::glyph::{Glyph, Glyphs};
 use crate::keys::Key;
 use crate::plans::{MONTHS, civil, clock_utc};
@@ -247,8 +247,16 @@ impl History {
         let split = area.x + 58;
         let list = Rect::new(area.x, area.y, split - area.x, area.height);
         let detail = Rect::new(split + 1, area.y, area.right() - split - 1, area.height);
-        crate::draw::vrule(buf, split, area.y, area.bottom(), g);
-        band(buf, list, true, "RUNS", "newest first, dates in UTC", g);
+        crate::draw::gut(buf, Rect::new(split, area.y, 1, area.height));
+        band(
+            buf,
+            list,
+            Surface::Base,
+            true,
+            "RUNS",
+            "newest first, dates in UTC",
+            g,
+        );
         let runs = match &self.runs {
             None => {
                 Pen::new(buf, list.x + 2, list.y + 2, list.right(), g).text(
@@ -354,8 +362,7 @@ fn draw_run(
 }
 
 fn draw_detail(buf: &mut Buffer, area: Rect, run: &RunEntry, live: Option<Option<u32>>, g: Glyphs) {
-    let band_area = Rect::new(area.x, area.y, area.width, 1);
-    band(buf, band_area, false, "RUN", &run.name(), g);
+    band(buf, area, Surface::Base, false, "RUN", &run.name(), g);
     let x = area.x + 1;
     let right = area.right().saturating_sub(1);
     let mut y = area.y + 2;
```

```powershell
git apply --whitespace=nowarn "$env:TEMP\p8-t2-crates-planrun-tui-src-history-rs.patch"
Remove-Item "$env:TEMP\p8-t2-crates-planrun-tui-src-history-rs.patch"
```

File `crates/planrun-tui/src/inspect/draw.rs` (exact diff; save the block as `$env:TEMP\p8-t2-crates-planrun-tui-src-inspect-draw-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/inspect/draw.rs b/crates/planrun-tui/src/inspect/draw.rs
index ed19964..c5b7447 100644
--- a/crates/planrun-tui/src/inspect/draw.rs
+++ b/crates/planrun-tui/src/inspect/draw.rs
@@ -2,12 +2,13 @@
 //! picker (docs/tui-design.md §6.B). The state it draws lives in the parent module.
 
 use super::*;
+use crate::draw::{Surface, plan_regions};
 
 impl Inspect {
     /// Draws the plan view in `area`.
     pub fn draw(&self, buf: &mut Buffer, area: Rect, rel: &str, g: Glyphs) {
         let plan = self.plan();
-        let nav = Rect::new(area.x, area.y, tree::WIDTH, area.height);
+        let (nav, upper, lower) = plan_regions(buf, area, tree::WIDTH);
         let n = plan.tasks.len();
         let title = format!("{n} task{}", if n == 1 { "" } else { "s" });
         self.tree.draw(
@@ -19,20 +20,6 @@ impl Inspect {
             &|node| self.mark(node),
             g,
         );
-        let right = Rect::new(
-            area.x + tree::WIDTH,
-            area.y,
-            area.width - tree::WIDTH,
-            area.height,
-        );
-        let upper_h = right.height * 55 / 100;
-        let upper = Rect::new(right.x, right.y, right.width, upper_h);
-        let lower = Rect::new(
-            right.x,
-            right.y + upper_h,
-            right.width,
-            right.height - upper_h,
-        );
         self.draw_action(buf, upper, rel, g);
         if self.picking {
             self.draw_picker(buf, lower, g);
@@ -44,7 +31,7 @@ impl Inspect {
     fn draw_action(&self, buf: &mut Buffer, area: Rect, rel: &str, g: Glyphs) {
         let plan = self.plan();
         let Some(node) = self.tree.current(plan) else {
-            band(buf, area, false, "ACTION", "", g);
+            band(buf, area, Surface::Base, false, "ACTION", "", g);
             return;
         };
         let line = |span: planrun_model::Span| plan.source.line_col(span.start).line;
@@ -68,9 +55,17 @@ impl Inspect {
                 ("ACTION", detail, line(step.actions[a].span))
             }
         };
-        band(buf, area, self.focus == Focus::Action, title, &detail, g);
+        band(
+            buf,
+            area,
+            Surface::Base,
+            self.focus == Focus::Action,
+            title,
+            &detail,
+            g,
+        );
         Pen::new(buf, area.x, area.y, area.right().saturating_sub(1), g)
-            .right(&format!("{rel}:{place}"), on(Token::Fg3, Token::Bg1));
+            .right(&format!("{rel}:{place}"), fg(Token::Fg3));
         let body = Rect::new(
             area.x + 2,
             area.y + 2,
@@ -249,6 +244,7 @@ impl Inspect {
         band(
             buf,
             area,
+            Surface::Well,
             self.focus == Focus::DryRun,
             "DRY RUN",
             &format!(
@@ -262,7 +258,7 @@ impl Inspect {
                 Bg::Failed(e) | Bg::Unavailable(e) => e.clone(),
                 _ => format!("{} running", g.get(Glyph::Background)),
             };
-            Pen::new(buf, area.x + 2, area.y + 1, area.right(), g).text(&text, fg(Token::Fg2));
+            Pen::new(buf, area.x + 2, area.y + 2, area.right(), g).text(&text, fg(Token::Fg2));
             return;
         };
         let (exit, color) = if dry.has_errors() {
@@ -270,17 +266,16 @@ impl Inspect {
         } else {
             ("exit 0", Token::Ok)
         };
-        Pen::new(buf, area.x, area.y, area.right().saturating_sub(1), g)
-            .right(exit, on(color, Token::Bg1));
+        Pen::new(buf, area.x, area.y, area.right().saturating_sub(1), g).right(exit, fg(color));
         let lines = self.dry_lines(dry, g);
         for (i, line) in lines
             .iter()
             .skip(self.dry_top)
-            .take(usize::from(area.height.saturating_sub(1)))
+            .take(usize::from(area.height.saturating_sub(2)))
             .enumerate()
         {
-            let y = area.y + 1 + u16::try_from(i).unwrap_or(0);
-            let mut pen = Pen::new(buf, area.x + 2, y, area.right(), g);
+            let y = area.y + 2 + u16::try_from(i).unwrap_or(0);
+            let mut pen = Pen::new(buf, area.x + 2, y, area.right().saturating_sub(1), g);
             pen.glyph(line.glyph, bold(line.color)).gap(1);
             pen.cell(&line.task, 7, fg(Token::Meta));
             pen.cell(&line.place, 11, fg(Token::Fg3));
@@ -376,6 +371,7 @@ impl Inspect {
         band(
             buf,
             area,
+            Surface::Well,
             true,
             "POLICY",
             "assumed for the tags above, and for R",
@@ -398,7 +394,7 @@ impl Inspect {
         ];
         for (key, name, on_) in rows {
             let mut pen = Pen::new(buf, area.x + 2, y, area.right(), g);
-            pen.chip(key, "", Token::Bg0).gap(1);
+            pen.chip(key, "").gap(1);
             let (glyph, color) = if on_ {
                 (Glyph::Done, Token::Act)
             } else {
```

```powershell
git apply --whitespace=nowarn "$env:TEMP\p8-t2-crates-planrun-tui-src-inspect-draw-rs.patch"
Remove-Item "$env:TEMP\p8-t2-crates-planrun-tui-src-inspect-draw-rs.patch"
```

File `crates/planrun-tui/src/plans.rs` (exact diff; save the block as `$env:TEMP\p8-t2-crates-planrun-tui-src-plans-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/plans.rs b/crates/planrun-tui/src/plans.rs
index db5e8a8..66a72ea 100644
--- a/crates/planrun-tui/src/plans.rs
+++ b/crates/planrun-tui/src/plans.rs
@@ -13,7 +13,7 @@ use ratatui::style::Style;
 use planrun_model::ActionKind;
 use planrun_parse::{Parsed, TaskCoverage};
 
-use crate::draw::{Pen, band, hrule, section, select_row};
+use crate::draw::{Pen, Surface, band, hrule, section, select_row};
 use crate::glyph::{Glyph, Glyphs};
 use crate::jobs::{Bg, Job, PlanFile, RunState, Stamp};
 use crate::keys::Key;
@@ -273,7 +273,7 @@ impl Plans {
         let split = area.right().saturating_sub(DETAIL);
         let table = Rect::new(area.x, area.y, split - area.x, area.height);
         let detail = Rect::new(split + 2, area.y, area.right() - split - 2, area.height);
-        crate::draw::vrule(buf, split, area.y, area.bottom(), g);
+        crate::draw::gut(buf, Rect::new(split, area.y, 1, area.height));
         self.draw_table(buf, table, labels, g);
         self.draw_detail(buf, detail, labels, g);
     }
@@ -285,7 +285,7 @@ impl Plans {
             if count == 1 { "" } else { "s" },
             labels.plans
         );
-        band(buf, area, true, "PLANS", &what, g);
+        band(buf, area, Surface::Base, true, "PLANS", &what, g);
         let mut pen = Pen::new(buf, area.x, area.y, area.right().saturating_sub(1), g);
         match (&self.filter, self.editing) {
             (Some(f), true) => pen.right(
@@ -400,8 +400,8 @@ impl Plans {
 
     fn draw_detail(&self, buf: &mut Buffer, area: Rect, labels: &Labels, g: Glyphs) {
         let name = self.current().map_or("", |e| e.name.as_str());
-        let band_area = Rect::new(area.x - 1, area.y, area.width + 1, 1);
-        band(buf, band_area, false, "PLAN", name, g);
+        let band_area = Rect::new(area.x - 1, area.y, area.width + 1, area.height);
+        band(buf, band_area, Surface::Base, false, "PLAN", name, g);
         let Some(entry) = self.current() else {
             return;
         };
@@ -473,11 +473,7 @@ impl Plans {
         Pen::new(buf, area.x, y + 2, right, g)
             .text("before each task, and in every dry run", fg(Token::Fg2));
         if parsed.is_some() && y + 4 < area.bottom() {
-            Pen::new(buf, area.x, y + 4, right, g).chip(
-                "enter",
-                "inspect with a dry run",
-                Token::Bg0,
-            );
+            Pen::new(buf, area.x, y + 4, right, g).chip("enter", "inspect with a dry run");
         }
     }
 
```

```powershell
git apply --whitespace=nowarn "$env:TEMP\p8-t2-crates-planrun-tui-src-plans-rs.patch"
Remove-Item "$env:TEMP\p8-t2-crates-planrun-tui-src-plans-rs.patch"
```

File `crates/planrun-tui/src/preview.rs` (exact diff; save the block as `$env:TEMP\p8-t2-crates-planrun-tui-src-preview-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/preview.rs b/crates/planrun-tui/src/preview.rs
index 562f668..544b63f 100644
--- a/crates/planrun-tui/src/preview.rs
+++ b/crates/planrun-tui/src/preview.rs
@@ -262,7 +262,6 @@ impl ResumeView {
         pen.chip(
             "enter",
             "start resume: takes the lock and checks everything again; questions come in the dock",
-            Token::Bg0,
         );
         Pen::new(buf, x, y + 3, right, g).text("This preview explains what resume (D14, D77) will find; it holds no answers and decides nothing.", fg(Token::Fg3));
     }
```

```powershell
git apply --whitespace=nowarn "$env:TEMP\p8-t2-crates-planrun-tui-src-preview-rs.patch"
Remove-Item "$env:TEMP\p8-t2-crates-planrun-tui-src-preview-rs.patch"
```

File `crates/planrun-tui/src/run/draw.rs` (exact diff; save the block as `$env:TEMP\p8-t2-crates-planrun-tui-src-run-draw-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/run/draw.rs b/crates/planrun-tui/src/run/draw.rs
index 9733fca..1634f30 100644
--- a/crates/planrun-tui/src/run/draw.rs
+++ b/crates/planrun-tui/src/run/draw.rs
@@ -2,12 +2,13 @@
 //! dock (docs/tui-design.md §6.C). The state it draws lives in the parent module.
 
 use super::*;
+use crate::draw::{Surface, body, fill, plan_regions};
 
 impl Run {
     /// Draws the run view in `area`.
     pub fn draw(&self, buf: &mut Buffer, area: Rect, g: Glyphs) {
         let plan = self.plan();
-        let nav = Rect::new(area.x, area.y, tree::WIDTH, area.height);
+        let (nav, upper, lower) = plan_regions(buf, area, tree::WIDTH);
         let n = plan.tasks.len();
         let at = self.current.map_or(0, |t| t + 1);
         let title = format!("task {at} of {n}");
@@ -20,20 +21,6 @@ impl Run {
             &|node| self.mark(node),
             g,
         );
-        let right = Rect::new(
-            area.x + tree::WIDTH,
-            area.y,
-            area.width - tree::WIDTH,
-            area.height,
-        );
-        let upper_h = right.height * 55 / 100;
-        let upper = Rect::new(right.x, right.y, right.width, upper_h);
-        let lower = Rect::new(
-            right.x,
-            right.y + upper_h,
-            right.width,
-            right.height - upper_h,
-        );
         match &self.inspector {
             Inspector::Changes => self.draw_changes(buf, upper, g),
             Inspector::Action(p) => self.draw_viewed(buf, upper, *p, g),
@@ -58,20 +45,22 @@ impl Run {
         band(
             buf,
             area,
+            Surface::Base,
             self.focus == 1,
             "ACTION",
             &format!("line {line} of the plan"),
             g,
         );
-        let mut pen = Pen::new(buf, area.x + 2, area.y + 1, area.right(), g);
+        let inner = body(area);
+        let mut pen = Pen::new(buf, inner.x + 1, inner.y, inner.right(), g);
         pen.glyph(tree::kind_glyph(action), bold(tree::kind_color(action)))
             .gap(1);
         pen.text(&tree::label(plan, action), bold(Token::Fg));
         let rest = Rect::new(
-            area.x + 1,
-            area.y + 2,
-            area.width - 1,
-            area.height.saturating_sub(2),
+            inner.x,
+            inner.y + 1,
+            inner.width,
+            inner.height.saturating_sub(1),
         );
         if let Some(diff) = diff::planned(plan, &action.kind) {
             diff::header(buf, rest, &diff, ("PLANNED", Token::Fg2), "", g);
@@ -115,24 +104,26 @@ impl Run {
         band(
             buf,
             area,
+            Surface::Base,
             self.focus == 1,
             "DIFF",
             "git diff HEAD, and the untracked files",
             g,
         );
-        let mut y = area.y + 1;
+        let area = body(area);
+        let mut y = area.y;
         for file in files {
             if y + 1 >= area.bottom() {
                 return;
             }
-            let header = Rect::new(area.x + 1, y, area.width - 1, 1);
+            let header = Rect::new(area.x, y, area.width, 1);
             diff::header(buf, header, file, ("WORKING TREE", Token::Act), "", g);
             let n = u16::try_from(file.rows.len())
                 .unwrap_or(u16::MAX)
                 .min(area.bottom() - y - 1);
             diff::draw_rows(
                 buf,
-                Rect::new(area.x + 1, y + 1, area.width - 1, n),
+                Rect::new(area.x, y + 1, area.width, n),
                 &file.rows,
                 0,
                 g,
@@ -143,13 +134,13 @@ impl Run {
             if y >= area.bottom() {
                 return;
             }
-            Pen::new(buf, area.x + 2, y, area.right(), g)
+            Pen::new(buf, area.x + 1, y, area.right(), g)
                 .text("?? ", fg(Token::Warn))
                 .text(path, fg(Token::Fg));
             y += 1;
         }
         if files.is_empty() && untracked.is_empty() {
-            Pen::new(buf, area.x + 2, y, area.right(), g)
+            Pen::new(buf, area.x + 1, y, area.right(), g)
                 .text("no changes against HEAD", fg(Token::Fg2));
         }
     }
@@ -167,10 +158,19 @@ impl Run {
             ),
             None => String::new(),
         };
-        band(buf, area, self.focus == 1, "CHANGES", &detail, g);
+        band(
+            buf,
+            area,
+            Surface::Base,
+            self.focus == 1,
+            "CHANGES",
+            &detail,
+            g,
+        );
         if n == 0 {
             return;
         }
+        let area = body(area);
         let shown: Vec<FileDiff> = self
             .changes
             .iter()
@@ -182,7 +182,7 @@ impl Run {
                     .unwrap_or_else(|| planned.clone())
             })
             .collect();
-        let mut pen = Pen::new(buf, area.x + 2, area.y + 1, area.right(), g);
+        let mut pen = Pen::new(buf, area.x + 1, area.y, area.right(), g);
         for (i, f) in shown.iter().enumerate() {
             let (add, del) = f.counts();
             let style = if i == self.file {
@@ -200,13 +200,13 @@ impl Run {
             }
             pen.gap(2);
         }
-        hrule(buf, area.x + 1, area.right(), area.y + 2, g);
+        hrule(buf, area.x, area.right(), area.y + 1, g);
         let file = &shown[self.file.min(n - 1)];
         let header = Rect::new(
-            area.x + 1,
-            area.y + 3,
-            area.width - 1,
-            area.height.saturating_sub(3),
+            area.x,
+            area.y + 2,
+            area.width,
+            area.height.saturating_sub(2),
         );
         let chip = self.chip(&file.path);
         let detail = match chip.0 {
@@ -225,7 +225,7 @@ impl Run {
     }
 
     fn draw_console(&self, buf: &mut Buffer, area: Rect, g: Glyphs) {
-        band(buf, area, self.focus == 2, "CONSOLE", "", g);
+        band(buf, area, Surface::Well, self.focus == 2, "CONSOLE", "", g);
         let mut pen = Pen::new(buf, area.x + 13, area.y, area.right(), g);
         for (i, name) in ["all", "events", "output", "verify", "warnings"]
             .iter()
@@ -233,9 +233,9 @@ impl Run {
         {
             let on_ = usize::from(self.filter) == i + 1;
             let style = if on_ {
-                bold(Token::Act).bg(Token::Bg1.color())
+                bold(Token::Act)
             } else {
-                on(Token::Fg3, Token::Bg1)
+                fg(Token::Fg3)
             };
             pen.text(name, style).gap(3);
         }
@@ -245,10 +245,11 @@ impl Run {
             "f follows".to_owned()
         };
         Pen::new(buf, area.x, area.y, area.right().saturating_sub(1), g)
-            .right(&follow, on(Token::Fg3, Token::Bg1));
+            .right(&follow, fg(Token::Fg3));
+        let area = body(area);
         let lines = self.shown();
         let live = self.active() && self.dock.is_none();
-        let height = usize::from(area.height.saturating_sub(1 + u16::from(live)));
+        let height = usize::from(area.height.saturating_sub(u16::from(live)));
         let end = if self.follow {
             lines.len()
         } else {
@@ -256,8 +257,8 @@ impl Run {
         };
         let start = end.saturating_sub(height);
         for (i, line) in lines[start..end].iter().enumerate() {
-            let y = area.y + 1 + u16::try_from(i).unwrap_or(0);
-            let mut pen = Pen::new(buf, area.x + 2, y, area.right(), g);
+            let y = area.y + u16::try_from(i).unwrap_or(0);
+            let mut pen = Pen::new(buf, area.x + 1, y, area.right(), g);
             pen.text(&clock(line.at), fg(Token::Fg3));
             if line.label == Label::Err {
                 pen.glyph(Glyph::Select, fg(Token::Warn));
@@ -275,7 +276,7 @@ impl Run {
             pen.text(&line.text, fg(color));
         }
         if live {
-            let y = area.y + 1 + u16::try_from(end - start).unwrap_or(0);
+            let y = area.y + u16::try_from(end - start).unwrap_or(0);
             let running = self
                 .acts
                 .values()
@@ -284,7 +285,7 @@ impl Run {
                     _ => None,
                 })
                 .max();
-            let mut pen = Pen::new(buf, area.x + 2, y, area.right(), g);
+            let mut pen = Pen::new(buf, area.x + 1, y, area.right(), g);
             pen.glyph(Glyph::Spin(self.frame), bold(Token::Act)).gap(1);
             let what = match running {
                 Some(_) => "running".to_owned(),
@@ -300,18 +301,18 @@ impl Run {
 
 /// The Ctrl-C confirm (D91): planrun ends as an interrupt ends it; resume goes on.
 fn draw_end(buf: &mut Buffer, area: Rect, g: Glyphs) {
-    crate::draw::fill(
+    let surface = Surface::Well;
+    fill(buf, area, on(Token::Fg, surface.bg()));
+    fill(
         buf,
         Rect::new(area.x, area.y, area.width, 1),
-        on(Token::Fg, Token::Bg1),
+        on(Token::Fg, surface.band()),
     );
     let mut pen = Pen::new(buf, area.x, area.y, area.right(), g);
-    pen.glyph(Glyph::Band, on(Token::Warn, Token::Bg1)).gap(1);
-    pen.glyph(Glyph::Waiting, bold(Token::Warn).bg(Token::Bg1.color()))
-        .gap(1);
-    pen.text("END PLANRUN", bold(Token::Warn).bg(Token::Bg1.color()))
-        .gap(2);
-    pen.text("ctrl+c", on(Token::Fg2, Token::Bg1));
+    pen.glyph(Glyph::Band, fg(Token::Warn)).gap(1);
+    pen.glyph(Glyph::Waiting, bold(Token::Warn)).gap(1);
+    pen.text("END PLANRUN", bold(Token::Warn)).gap(2);
+    pen.text("ctrl+c", fg(Token::Fg2));
     let lines = [
         "planrun ends now, as an interrupt ends it: every session's process tree is killed,",
         "the running block stops mid-way, and no run-end is written.",
@@ -322,14 +323,14 @@ fn draw_end(buf: &mut Buffer, area: Rect, g: Glyphs) {
             buf,
             area.x + 2,
             area.y + 2 + u16::try_from(i).unwrap_or(0),
-            area.right(),
+            area.right().saturating_sub(1),
             g,
         )
         .text(l, fg(Token::Fg2));
     }
     let y = area.bottom().saturating_sub(3);
     let mut pen = Pen::new(buf, area.x + 2, y, area.right(), g);
-    pen.chip("y", "end planrun now", Token::Bg0)
+    pen.chip("y", "end planrun now")
         .gap(3)
-        .chip("n", "keep running", Token::Bg0);
+        .chip("n", "keep running");
 }
```

```powershell
git apply --whitespace=nowarn "$env:TEMP\p8-t2-crates-planrun-tui-src-run-draw-rs.patch"
Remove-Item "$env:TEMP\p8-t2-crates-planrun-tui-src-run-draw-rs.patch"
```

File `crates/planrun-tui/src/theme.rs` (full contents):

```rust
//! The colour tokens (docs/tui-design.md §4, decisions D89, D98). v1 renders 24-bit colour only;
//! each token keeps its 256-colour index for the fallback that comes later. Regions are told
//! apart by their surface (`bg0`, `side`, `well`), each with its title band, and the gaps
//! between them are `gut` (D98).
//!
//! The rules: green only after verification, amber only when planrun waits for you (or for a
//! warning), red for failure and the Destructive class, blue for focus and the running action,
//! purple for identifiers. Bold and reverse are the only modifiers.

use ratatui::style::{Color, Modifier, Style};

/// One colour token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Token {
    /// App background, the surface of the inspector and of the Plans and History panels.
    Bg0,
    /// Header, footer, the title bands on bg0.
    Bg1,
    /// Selection, key chips, inputs, overlays.
    Bg2,
    /// Section rules, the console's task separators and output gutter.
    Rule,
    /// The overlay frame.
    Border,
    /// Primary text.
    Fg,
    /// Secondary text.
    Fg2,
    /// Tertiary text: line numbers, timestamps.
    Fg3,
    /// Verified, done.
    Ok,
    /// planrun waits for you; warnings.
    Warn,
    /// Failure, error, the Destructive class.
    Err,
    /// Focus, the running action.
    Act,
    /// Hashes, ids, versions, absorbed blocks.
    Meta,
    /// A diff's added row.
    AddBg,
    /// A diff's deleted row.
    DelBg,
    /// The navigator's surface.
    Side,
    /// The title band on `side`.
    SideBand,
    /// The console's, the dry run's and the dock's surface.
    Well,
    /// The title band on `well`.
    WellBand,
    /// The gaps between regions.
    Gut,
}

impl Token {
    /// Every token, in the design's order.
    pub const ALL: [Token; 20] = [
        Token::Bg0,
        Token::Bg1,
        Token::Bg2,
        Token::Rule,
        Token::Border,
        Token::Fg,
        Token::Fg2,
        Token::Fg3,
        Token::Ok,
        Token::Warn,
        Token::Err,
        Token::Act,
        Token::Meta,
        Token::AddBg,
        Token::DelBg,
        Token::Side,
        Token::SideBand,
        Token::Well,
        Token::WellBand,
        Token::Gut,
    ];

    /// Its 24-bit value.
    pub fn rgb(self) -> (u8, u8, u8) {
        match self {
            Token::Bg0 => (0x11, 0x18, 0x20),
            Token::Bg1 => (0x19, 0x23, 0x2E),
            Token::Bg2 => (0x26, 0x34, 0x42),
            Token::Rule => (0x2E, 0x3D, 0x4C),
            Token::Border => (0x52, 0x65, 0x79),
            Token::Fg => (0xD8, 0xE1, 0xE9),
            Token::Fg2 => (0x91, 0xA3, 0xB5),
            Token::Fg3 => (0x6C, 0x80, 0x94),
            Token::Ok => (0x69, 0xB9, 0x95),
            Token::Warn => (0xD9, 0xA8, 0x5F),
            Token::Err => (0xD8, 0x75, 0x75),
            Token::Act => (0x75, 0xA9, 0xD5),
            Token::Meta => (0xB6, 0x9B, 0xD9),
            Token::AddBg => (0x1B, 0x32, 0x29),
            Token::DelBg => (0x3A, 0x22, 0x28),
            Token::Side => (0x16, 0x20, 0x2A),
            Token::SideBand => (0x1E, 0x29, 0x35),
            Token::Well => (0x0C, 0x11, 0x17),
            Token::WellBand => (0x15, 0x1D, 0x26),
            Token::Gut => (0x08, 0x0C, 0x10),
        }
    }

    /// Its index in the 256-colour palette, for the fallback mode (not used in v1). Adjacent
    /// regions never share one (D98).
    pub fn index256(self) -> u8 {
        match self {
            Token::Gut => 232,
            Token::Well => 233,
            Token::Bg0 | Token::WellBand => 234,
            Token::Bg1 | Token::AddBg | Token::Side => 235,
            Token::Bg2 | Token::DelBg | Token::SideBand => 236,
            Token::Rule => 237,
            Token::Border => 60,
            Token::Fg => 254,
            Token::Fg2 => 109,
            Token::Fg3 => 66,
            Token::Ok => 72,
            Token::Warn => 179,
            Token::Err => 174,
            Token::Act => 110,
            Token::Meta => 140,
        }
    }

    /// Its name in the design (`bg0`, `fg2`, …).
    pub fn name(self) -> &'static str {
        match self {
            Token::Bg0 => "bg0",
            Token::Bg1 => "bg1",
            Token::Bg2 => "bg2",
            Token::Rule => "rule",
            Token::Border => "border",
            Token::Fg => "fg",
            Token::Fg2 => "fg2",
            Token::Fg3 => "fg3",
            Token::Ok => "ok",
            Token::Warn => "warn",
            Token::Err => "err",
            Token::Act => "act",
            Token::Meta => "meta",
            Token::AddBg => "addbg",
            Token::DelBg => "delbg",
            Token::Side => "side",
            Token::SideBand => "sideband",
            Token::Well => "well",
            Token::WellBand => "wellband",
            Token::Gut => "gut",
        }
    }

    /// The ratatui colour.
    pub fn color(self) -> Color {
        let (r, g, b) = self.rgb();
        Color::Rgb(r, g, b)
    }

    /// The token whose colour is `color`, if any.
    pub fn of(color: Color) -> Option<Token> {
        Token::ALL.into_iter().find(|t| t.color() == color)
    }
}

/// Text in `fg` on the background of whatever is under it.
pub fn fg(fg: Token) -> Style {
    Style::new().fg(fg.color())
}

/// Text in `fg` on `bg`.
pub fn on(fg: Token, bg: Token) -> Style {
    Style::new().fg(fg.color()).bg(bg.color())
}

/// Bold text in `fg`.
pub fn bold(fg: Token) -> Style {
    Style::new().fg(fg.color()).add_modifier(Modifier::BOLD)
}

/// The app's background with primary text.
pub fn base() -> Style {
    on(Token::Fg, Token::Bg0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_token_has_its_own_colour_and_name() {
        for (i, a) in Token::ALL.iter().enumerate() {
            for b in &Token::ALL[i + 1..] {
                assert_ne!(a.rgb(), b.rgb(), "{} and {}", a.name(), b.name());
                assert_ne!(a.name(), b.name());
            }
            assert_eq!(Token::of(a.color()), Some(*a));
        }
    }

    #[test]
    fn the_256_indices_are_the_design_s() {
        let indices: Vec<u8> = Token::ALL.iter().map(|t| t.index256()).collect();
        assert_eq!(
            indices,
            [
                234, 235, 236, 237, 60, 254, 109, 66, 72, 179, 174, 110, 140, 235, 236, 235, 236,
                233, 234, 232
            ]
        );
    }

    #[test]
    fn adjacent_regions_never_share_a_256_index() {
        let pairs = [
            (Token::Gut, Token::Bg0),
            (Token::Gut, Token::Side),
            (Token::Gut, Token::Well),
            (Token::Gut, Token::Bg1),
            (Token::Gut, Token::SideBand),
            (Token::Gut, Token::WellBand),
            (Token::Side, Token::SideBand),
            (Token::Bg0, Token::Bg1),
            (Token::Well, Token::WellBand),
            (Token::Bg1, Token::SideBand),
        ];
        for (a, b) in pairs {
            assert_ne!(a.index256(), b.index256(), "{} and {}", a.name(), b.name());
        }
    }
}
```

File `crates/planrun-tui/src/tree.rs` (full contents):

```rust
//! The navigator (docs/tui-design.md §6.B/C, decision D87): Task → Step → Action, 36 columns. A
//! row is a status glyph, a kind glyph, a label and a tag; tasks fold. The mode decides each
//! row's status and tag: Inspect from the dry run and the assumed policy, Run from the journal.

use std::collections::BTreeSet;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

use planrun_model::{Action, ActionKind, Plan};

use crate::draw::{Pen, Surface, band, select_row};
use crate::glyph::{Glyph, Glyphs};
use crate::keys::Key;
use crate::text;
use crate::theme::{Token, bold, fg};

/// The navigator's width, the gut column after it included (D98).
pub const WIDTH: u16 = 37;

/// Where a row points.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Node {
    /// A task, by position.
    Task(usize),
    /// A step of a task.
    Step(usize, usize),
    /// An action of a step.
    Action(usize, usize, usize),
}

impl Node {
    /// The task's position.
    pub fn task(self) -> usize {
        match self {
            Node::Task(t) | Node::Step(t, _) | Node::Action(t, _, _) => t,
        }
    }
}

/// What a mode says about a row: its status glyph and colour, and its tag and colour.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    /// The status glyph.
    pub glyph: Glyph,
    /// Its colour.
    pub color: Token,
    /// The tag on the right (`auto`, `0.1s`, a hash).
    pub tag: String,
    /// Its colour.
    pub tag_color: Token,
}

impl Mark {
    /// A mark without a tag.
    pub fn plain(glyph: Glyph, color: Token) -> Mark {
        Mark {
            glyph,
            color,
            tag: String::new(),
            tag_color: Token::Fg3,
        }
    }
}

/// The navigator's state: the folded tasks and the selected row.
#[derive(Debug, Clone, Default)]
pub struct Tree {
    /// Folded tasks, by position.
    pub folded: BTreeSet<usize>,
    /// The selected node.
    pub selected: Option<Node>,
}

impl Tree {
    /// The visible nodes of `plan`, in order. Notes are shown in their step's panel, not as
    /// rows, and a step of notes only has no row.
    pub fn rows(&self, plan: &Plan) -> Vec<Node> {
        let mut rows = Vec::new();
        for (t, task) in plan.tasks.iter().enumerate() {
            rows.push(Node::Task(t));
            if self.folded.contains(&t) {
                continue;
            }
            for (s, step) in task.steps.iter().enumerate() {
                let shown: Vec<usize> = (0..step.actions.len())
                    .filter(|&a| !matches!(step.actions[a].kind, ActionKind::Note { .. }))
                    .collect();
                if shown.is_empty() {
                    continue;
                }
                rows.push(Node::Step(t, s));
                rows.extend(shown.into_iter().map(|a| Node::Action(t, s, a)));
            }
        }
        rows
    }

    /// The selected node, or the first row.
    pub fn current(&self, plan: &Plan) -> Option<Node> {
        let rows = self.rows(plan);
        match self.selected {
            Some(n) if rows.contains(&n) => Some(n),
            Some(n) => rows
                .iter()
                .rev()
                .find(|r| **r <= n)
                .copied()
                .or(rows.first().copied()),
            None => rows.first().copied(),
        }
    }

    /// Selects `node`, unfolding its task.
    pub fn select(&mut self, node: Node) {
        self.folded.remove(&node.task());
        self.selected = Some(node);
    }

    /// Moves, folds and unfolds; false when the key is not the navigator's.
    pub fn key(&mut self, key: Key, plan: &Plan) -> bool {
        let rows = self.rows(plan);
        let Some(current) = self.current(plan) else {
            return false;
        };
        let at = rows.iter().position(|r| *r == current).unwrap_or(0);
        let last = rows.len().saturating_sub(1);
        let next = match key {
            Key::Up | Key::Char('k') => rows[at.saturating_sub(1)],
            Key::Down | Key::Char('j') => rows[(at + 1).min(last)],
            Key::PageUp => rows[at.saturating_sub(10)],
            Key::PageDown => rows[(at + 10).min(last)],
            Key::Home => rows[0],
            Key::End => rows[last],
            Key::Left | Key::Char('h') => {
                let t = current.task();
                if current == Node::Task(t) {
                    self.folded.insert(t);
                }
                Node::Task(t)
            }
            Key::Right | Key::Char('l') => {
                self.folded.remove(&current.task());
                current
            }
            Key::Enter => {
                if let Node::Task(t) = current
                    && !self.folded.remove(&t)
                {
                    self.folded.insert(t);
                }
                current
            }
            _ => return false,
        };
        self.selected = Some(next);
        true
    }

    /// Draws the navigator in `area`; `mark` gives each row's status and tag.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        buf: &mut Buffer,
        area: Rect,
        plan: &Plan,
        title: &str,
        focused: bool,
        mark: &dyn Fn(Node) -> Mark,
        g: Glyphs,
    ) {
        band(buf, area, Surface::Side, focused, "PLAN", title, g);
        let rows = self.rows(plan);
        let current = self.current(plan);
        let height = usize::from(area.height.saturating_sub(2));
        let at = current
            .and_then(|c| rows.iter().position(|r| *r == c))
            .unwrap_or(0);
        let top = (at + 1).saturating_sub(height);
        for (i, node) in rows.iter().enumerate().skip(top).take(height) {
            let y = area.y + 2 + u16::try_from(i - top).unwrap_or(0);
            let selected = Some(*node) == current;
            if selected {
                select_row(buf, area, y, g);
            }
            draw_row(
                buf,
                area,
                y,
                plan,
                *node,
                &mark(*node),
                self.folded.contains(&node.task()),
                selected,
                g,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_row(
    buf: &mut Buffer,
    area: Rect,
    y: u16,
    plan: &Plan,
    node: Node,
    mark: &Mark,
    folded: bool,
    selected: bool,
    g: Glyphs,
) {
    let bg = if selected { Token::Bg2 } else { Token::Side };
    let on = |t: Token| -> Style { fg(t).bg(bg.color()) };
    let tag_w = u16::try_from(text::width(&mark.tag)).unwrap_or(0);
    let label_end = area.right().saturating_sub(tag_w + 2);
    let mut pen = Pen::new(buf, area.x + 1, y, label_end, g);
    pen.glyph(mark.glyph, bold(mark.color).bg(bg.color()))
        .gap(1);
    match node {
        Node::Task(t) => {
            let task = &plan.tasks[t];
            let fold = if folded { Glyph::Closed } else { Glyph::Open };
            pen.glyph(fold, bold(Token::Fg3).bg(bg.color())).gap(1);
            let style = bold(Token::Fg).bg(bg.color());
            pen.text(
                &format!("{} {}", task.id.raw, plan.text(&task.title)),
                style,
            );
        }
        Node::Step(t, s) => {
            let step = &plan.tasks[t].steps[s];
            pen.gap(2);
            let number = step
                .number
                .map_or_else(|| g.get(Glyph::Dot).to_owned(), |n| n.to_string());
            let title = step.title.as_ref().map_or("", |t| plan.text(t));
            pen.text(&number, bold(Token::Fg3).bg(bg.color())).gap(1);
            pen.text(title, on(Token::Fg2));
        }
        Node::Action(t, s, a) => {
            let action = &plan.tasks[t].steps[s].actions[a];
            pen.gap(4);
            pen.glyph(kind_glyph(action), bold(kind_color(action)).bg(bg.color()))
                .gap(1);
            pen.text(&label(plan, action), on(Token::Fg2));
        }
    }
    let mut pen = Pen::new(buf, label_end, y, area.right().saturating_sub(1), g);
    pen.right(&mark.tag, on(mark.tag_color));
}

/// The kind glyph of an action.
pub fn kind_glyph(action: &Action) -> Glyph {
    match &action.kind {
        ActionKind::WriteFile { .. } => Glyph::Write,
        ActionKind::ApplyPatch { .. } => Glyph::Patch,
        ActionKind::ReplaceExact { .. } => Glyph::Replace,
        ActionKind::Delete { .. } => Glyph::Delete,
        ActionKind::Generated { .. } => Glyph::Generated,
        ActionKind::RunScript(_) => Glyph::Script,
        ActionKind::Commit(_) => Glyph::Commit,
        ActionKind::Note { .. } => Glyph::Note,
        ActionKind::Manual { .. } => Glyph::Manual,
    }
}

/// The kind glyph's colour: fg2, amber for a Manual.
pub fn kind_color(action: &Action) -> Token {
    match action.kind {
        ActionKind::Manual { .. } => Token::Warn,
        _ => Token::Fg2,
    }
}

/// An action's label: its path, a script's first line, `commit`, a Manual's or Note's first
/// words.
pub fn label(plan: &Plan, action: &Action) -> String {
    match &action.kind {
        ActionKind::WriteFile { path, .. }
        | ActionKind::ApplyPatch { path, .. }
        | ActionKind::ReplaceExact { path, .. }
        | ActionKind::Delete { path, .. }
        | ActionKind::Generated { path } => path.to_string(),
        ActionKind::RunScript(s) => first_line(plan.text(&s.body)),
        ActionKind::Commit(_) => "commit".to_owned(),
        ActionKind::Note { text } | ActionKind::Manual { text, .. } => first_line(plan.text(text)),
    }
}

/// The first non-blank line of `s`, trimmed.
pub fn first_line(s: &str) -> String {
    s.lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("")
        .to_owned()
}
```

File `crates/planrun-tui/tests/snapshots/inspect__inspect_shows_the_selected_patch_its_verdict_and_the_dry_run.snap` (full contents):

```text
---
source: crates/planrun-tui/tests/inspect.rs
expression: screen(&mut core)
---
 0  PLANRUN  greeter › assay-style.md › P1-T1 › ± src/lib.rs                      INSPECT   policy default  dry run ✓ 4 ok
   0-0 fg/bg1, 1-7 fg/bg1 b, 8-9 fg/bg1, 10-16 fg2/bg1, 17-19 fg3/bg1, 20-33 fg2/bg1, 34-36 fg3/bg1, 37-41 fg2/bg1, 42-44 fg3/bg1, 45-56 fg/bg1 b, 57-77 fg/bg1, 78-86 meta/bg1 b, 87-95 fg3/bg1, 96-102 fg/bg1 b, 103-112 fg3/bg1, 113-114 ok/bg1, 115-118 fg2/bg1, 119-119 fg/bg1
 1 ▎ PLAN  2 tasks                        ACTION  2 of 2 in step 1                                       assay-style.md:54
   0-0 act/sideband, 1-1 fg/sideband, 2-5 act/sideband b, 6-7 fg/sideband, 8-14 fg3/sideband, 15-35 fg/sideband, 36-36 fg/gut, 37-38 fg/bg1, 39-44 fg2/bg1 b, 45-46 fg/bg1, 47-62 fg3/bg1, 63-101 fg/bg1, 102-118 fg3/bg1, 119-119 fg/bg1
 2 
   0-35 fg/side, 36-36 fg/gut
 3  ✓ ▾ P1-T1 the greet module            ± APPLY PATCH  src/lib.rs
   0-0 fg/side, 1-1 ok/side b, 2-2 fg/side, 3-3 fg3/side b, 4-4 fg/side, 5-26 fg/side b, 27-35 fg/side, 36-36 fg/gut, 39-39 fg2/bg0 b, 41-51 fg/bg0 b, 54-63 fg/bg0 b
 4  ✓   1 write the files
   0-0 fg/side, 1-1 ok/side b, 2-4 fg/side, 5-5 fg3/side b, 6-6 fg/side, 7-21 fg2/side, 22-35 fg/side, 36-36 fg/gut
 5  ✓     + src/greet.rs          auto    class    Modify · in task scope (manifest: modify src/lib.rs)
   0-0 fg/side, 1-1 ok/side b, 2-6 fg/side, 7-7 fg2/side b, 8-8 fg/side, 9-20 fg2/side, 21-30 fg/side, 31-34 fg3/side, 35-35 fg/side, 36-36 fg/gut, 39-43 fg3/bg0, 48-99 fg2/bg0
 6 ▌✓     ± src/lib.rs            auto    policy   runs without asking: a file action inside the task's scope
   0-0 act/bg2, 1-1 ok/bg2 b, 2-6 fg/bg2, 7-7 fg2/bg2 b, 8-8 fg/bg2, 9-18 fg2/bg2, 19-30 fg/bg2, 31-34 fg3/bg2, 35-35 fg/bg2, 36-36 fg/gut, 39-44 fg3/bg0, 48-105 fg2/bg0
 7  ·   2 verify                          dry run  ✓ aa80cf1 → 97bd92a · simulates cleanly
   0-0 fg/side, 1-1 fg3/side b, 2-4 fg/side, 5-5 fg3/side b, 6-6 fg/side, 7-12 fg2/side, 13-35 fg/side, 36-36 fg/gut, 39-45 fg3/bg0, 48-48 ok/bg0, 50-86 fg2/bg0
 8  ·     $ cargo test greet       ask
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg2/side b, 8-8 fg/side, 9-24 fg2/side, 25-31 fg/side, 32-34 fg2/side, 35-35 fg/side, 36-36 fg/gut
 9  ·     $ cargo test; $gate = $… ask    src/lib.rs  +2 −1     PLANNED                                          unified
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg2/side b, 8-8 fg/side, 9-30 fg2/side, 31-31 fg/side, 32-34 fg2/side, 35-35 fg/side, 36-36 fg/gut, 38-38 fg/bg1, 39-48 fg/bg1 b, 49-50 fg/bg1, 51-55 fg2/bg1, 56-59 fg/bg1, 60-68 fg2/bg2 b, 69-109 fg/bg1, 110-116 fg3/bg1, 117-118 fg/bg1
10  ·   3 commit                                    @@ -1,8 +1,9 @@
   0-0 fg/side, 1-1 fg3/side b, 2-4 fg/side, 5-5 fg3/side b, 6-6 fg/side, 7-12 fg2/side, 13-35 fg/side, 36-36 fg/gut, 49-63 fg3/bg0
11  ·     ⊙ commit                gate       1    1   //! A tiny fixture crate for the planrun corpus.
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg2/side b, 8-8 fg/side, 9-14 fg2/side, 15-30 fg/side, 31-34 fg2/side, 35-35 fg/side, 36-36 fg/gut, 39-42 fg3/bg0, 44-47 fg3/bg0, 49-49 fg3/bg0, 51-98 fg2/bg0
12  ✓ ▾ P1-T2 re-export greeting, re…        2    2
   0-0 fg/side, 1-1 ok/side b, 2-2 fg/side, 3-3 fg3/side b, 4-4 fg/side, 5-33 fg/side b, 34-35 fg/side, 36-36 fg/gut, 39-42 fg3/bg0, 44-47 fg3/bg0, 49-49 fg3/bg0
13  ·   ·                                         3 + pub mod greet;
   0-0 fg/side, 1-1 fg3/side b, 2-4 fg/side, 5-5 fg3/side b, 6-35 fg/side, 36-36 fg/gut, 38-38 fg/addbg, 39-42 fg3/addbg, 43-43 fg/addbg, 44-47 fg3/addbg, 48-48 fg/addbg, 49-49 ok/addbg b, 50-118 fg/addbg
14  ·     ∗ docs/modules.txt      auto       3    4   pub mod old;
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg2/side b, 8-8 fg/side, 9-24 fg2/side, 25-30 fg/side, 31-34 fg3/side, 35-35 fg/side, 36-36 fg/gut, 39-42 fg3/bg0, 44-47 fg3/bg0, 49-49 fg3/bg0, 51-62 fg2/bg0
15  ✓   1 write the files                    4    5
   0-0 fg/side, 1-1 ok/side b, 2-4 fg/side, 5-5 fg3/side b, 6-6 fg/side, 7-21 fg2/side, 22-35 fg/side, 36-36 fg/gut, 39-42 fg3/bg0, 44-47 fg3/bg0, 49-49 fg3/bg0
16  ✓     ± src/lib.rs            auto       5    6   /// The greeting for `name`.
   0-0 fg/side, 1-1 ok/side b, 2-6 fg/side, 7-7 fg2/side b, 8-8 fg/side, 9-18 fg2/side, 19-30 fg/side, 31-34 fg3/side, 35-35 fg/side, 36-36 fg/gut, 39-42 fg3/bg0, 44-47 fg3/bg0, 49-49 fg3/bg0, 51-78 fg2/bg0
17  ✓     − src/old.rs            auto       6    7   pub fn greeting(name: &str) -> String {
   0-0 fg/side, 1-1 ok/side b, 2-6 fg/side, 7-7 fg2/side b, 8-8 fg/side, 9-18 fg2/side, 19-30 fg/side, 31-34 fg3/side, 35-35 fg/side, 36-36 fg/gut, 39-42 fg3/bg0, 44-47 fg3/bg0, 49-49 fg3/bg0, 51-89 fg2/bg0
18  ·     ∗ docs/modules.txt      auto       7      -     old::legacy_greeting(name)
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg2/side b, 8-8 fg/side, 9-24 fg2/side, 25-30 fg/side, 31-34 fg3/side, 35-35 fg/side, 36-36 fg/gut, 38-38 fg/delbg, 39-42 fg3/delbg, 43-43 fg/delbg, 44-47 fg3/delbg, 48-48 fg/delbg, 49-49 err/delbg b, 50-118 fg/delbg
19  ·   2 verify
   0-0 fg/side, 1-1 fg3/side b, 2-4 fg/side, 5-5 fg3/side b, 6-6 fg/side, 7-12 fg2/side, 13-35 fg/side, 36-119 fg/gut
20  ·     $ New-Item -ItemType Di… ask    DRY RUN  advisory · preflight decides at run time                         exit 0
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg2/side b, 8-8 fg/side, 9-30 fg2/side, 31-31 fg/side, 32-34 fg2/side, 35-35 fg/side, 36-36 fg/gut, 37-38 fg/wellband, 39-45 fg2/wellband b, 46-47 fg/wellband, 48-87 fg3/wellband, 88-112 fg/wellband, 113-118 ok/wellband, 119-119 fg/wellband
21  ·     $ cargo test; $gate = $… ask
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg2/side b, 8-8 fg/side, 9-30 fg2/side, 31-31 fg/side, 32-34 fg2/side, 35-35 fg/side, 36-36 fg/gut, 37-119 fg/well
22  ·   3 commit                          ✓        dirt       none in the paths the plan touches
   0-0 fg/side, 1-1 fg3/side b, 2-4 fg/side, 5-5 fg3/side b, 6-6 fg/side, 7-12 fg2/side, 13-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 ok/well b, 40-47 fg/well, 48-51 fg3/well, 52-58 fg/well, 59-92 fg2/well, 93-119 fg/well
23  ·     ⊙ commit                gate    ✓ P1-T1  step 1     + src/greet.rs  create, simulates
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg2/side b, 8-8 fg/side, 9-14 fg2/side, 15-30 fg/side, 31-34 fg2/side, 35-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 ok/well b, 40-40 fg/well, 41-45 meta/well, 46-47 fg/well, 48-53 fg3/well, 54-58 fg/well, 59-91 fg2/well, 92-119 fg/well
24                                        ✓ P1-T1  step 1     ± src/lib.rs  aa80cf1 → 97bd92a, simulates
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 ok/well b, 40-40 fg/well, 41-45 meta/well, 46-47 fg/well, 48-53 fg3/well, 54-58 fg/well, 59-100 fg2/well, 101-119 fg/well
25                                        · P1-T1  step 2     $ cargo test greet  would ask (Build)
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 fg3/well b, 40-40 fg/well, 41-45 meta/well, 46-47 fg/well, 48-53 fg3/well, 54-58 fg/well, 59-95 fg2/well, 96-119 fg/well
26                                        · P1-T1  step 2     $ cargo test; $gate = $LASTEX…  would ask (Build)
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 fg3/well b, 40-40 fg/well, 41-45 meta/well, 46-47 fg/well, 48-53 fg3/well, 54-58 fg/well, 59-107 fg2/well, 108-119 fg/well
27                                        · P1-T1  step 3     ⊙ commit  would ask (Modify)
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 fg3/well b, 40-40 fg/well, 41-45 meta/well, 46-47 fg/well, 48-53 fg3/well, 54-58 fg/well, 59-86 fg2/well, 87-119 fg/well
28                                        · P1-T2  step ·     ∗ docs/modules.txt  not checked
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 fg3/well b, 40-40 fg/well, 41-45 meta/well, 46-47 fg/well, 48-53 fg3/well, 54-58 fg/well, 59-89 fg2/well, 90-119 fg/well
29                                        ✓ P1-T2  step 1     ± src/lib.rs  97bd92a → 6b269fc, simulates
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 ok/well b, 40-40 fg/well, 41-45 meta/well, 46-47 fg/well, 48-53 fg3/well, 54-58 fg/well, 59-100 fg2/well, 101-119 fg/well
30                                        ✓ P1-T2  step 1     − src/old.rs  delete, simulates
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 ok/well b, 40-40 fg/well, 41-45 meta/well, 46-47 fg/well, 48-53 fg3/well, 54-58 fg/well, 59-89 fg2/well, 90-119 fg/well
31                                        · P1-T2  step 1     ∗ docs/modules.txt  not checked
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 fg3/well b, 40-40 fg/well, 41-45 meta/well, 46-47 fg/well, 48-53 fg3/well, 54-58 fg/well, 59-89 fg2/well, 90-119 fg/well
32                                        · P1-T2  step 2     $ New-Item -ItemType Director…  would ask (Modify)
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 fg3/well b, 40-40 fg/well, 41-45 meta/well, 46-47 fg/well, 48-53 fg3/well, 54-58 fg/well, 59-108 fg2/well, 109-119 fg/well
33                                        · P1-T2  step 2     $ cargo test; $gate = $LASTEX…  would ask (Build)
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 fg3/well b, 40-40 fg/well, 41-45 meta/well, 46-47 fg/well, 48-53 fg3/well, 54-58 fg/well, 59-107 fg2/well, 108-119 fg/well
34   R  run with this policy    shift+R  from this task    a  policy…    enter  fold    tab  panel    esc  plans
   0-0 fg/bg1, 1-3 fg/bg2 b, 4-24 fg2/bg1, 25-27 fg/bg1, 28-36 fg/bg2 b, 37-51 fg2/bg1, 52-54 fg/bg1, 55-57 fg/bg2 b, 58-65 fg2/bg1, 66-68 fg/bg1, 69-75 fg/bg2 b, 76-80 fg2/bg1, 81-83 fg/bg1, 84-88 fg/bg2 b, 89-94 fg2/bg1, 95-97 fg/bg1, 98-102 fg/bg2 b, 103-108 fg2/bg1, 109-119 fg/bg1
35   F1 Help   F2 Plans   F3 Plan   F4 History     target C:\src\greeter  ·  plans ./plans                   planrun 0.1.0
   0-0 fg/bg1, 1-9 fg3/bg1, 10-10 fg/bg1, 11-20 fg3/bg1, 21-21 fg/bg1, 22-30 act/bg2 b, 31-31 fg/bg1, 32-43 fg3/bg1, 44-47 fg/bg1, 48-54 fg3/bg1, 55-68 fg2/bg1, 69-79 fg3/bg1, 80-86 fg2/bg1, 87-105 fg/bg1, 106-118 fg3/bg1, 119-119 fg/bg1
```

File `crates/planrun-tui/tests/snapshots/palette__the_palette_lists_the_registry_and_runs_the_chosen_command.snap` (full contents):

```text
---
source: crates/planrun-tui/tests/palette.rs
expression: screen(&mut core)
---
 0  PLANRUN  greeter › plans                                                                                        ○ idle
   0-0 fg/bg1, 1-7 fg/bg1 b, 8-9 fg/bg1, 10-16 fg2/bg1, 17-19 fg3/bg1, 20-24 fg/bg1 b, 25-112 fg/bg1, 113-114 fg3/bg1, 115-118 fg2/bg1, 119-119 fg/bg1
 1 ▎ PLANS  5 files in ./plans                                    / filter    PLAN  README.md
   0-71 fg3/bg1, 72-72 fg3/gut, 73-119 fg3/bg1
 2 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
 3   PLAN                     FORMAT       TASKS CHECK       RUN             README.md · 17 lines · 12:34
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
 4 ▌ README.md
   0-14 fg3/bg2, 15-104 fg/bg2, 105-119 fg3/bg0
 5   assay-style.m  › insp ass▏                                                                    1 of 10  a plan · 12:34
   0-14 fg3/bg0, 15-16 fg/bg2, 17-17 act/bg2 b, 18-18 fg/bg2, 19-26 fg/bg2 b, 27-27 act/bg2, 28-95 fg/bg2, 96-102 fg3/bg2, 103-104 fg/bg2, 105-119 fg3/bg0
 6   before-after-──────────────────────────────────────────────────────────────────────────────────────────
   0-14 fg3/bg0, 15-104 rule/bg2, 105-119 fg3/bg0
 7   devready-styl  PLANS                                                                                   n (no detecti…
   0-14 fg3/bg0, 15-16 fg/bg2, 17-21 fg3/bg2 b, 22-104 fg/bg2, 105-119 fg3/bg0
 8   superpowers-s▌   Inspect assay-style.md                                                         enter
   0-14 fg3/bg0, 15-15 act/bg1, 16-18 fg/bg1, 19-22 act/bg1 b, 23-25 fg/bg1, 26-29 act/bg1 b, 30-97 fg/bg1, 98-102 fg3/bg1, 103-104 fg/bg1, 105-119 fg3/bg0
 9                                                                                                          ──── ○ not run
   0-14 fg3/bg0, 15-104 fg/bg2, 105-119 fg3/bg0
10                                                                                                          this plan
   0-14 fg3/bg0, 15-104 fg/bg2, 105-119 fg3/bg0
11 
   0-14 fg3/bg0, 15-104 fg/bg2, 105-119 fg3/bg0
12                                                                                                          ──────────────
   0-14 fg3/bg0, 15-104 fg/bg2, 105-119 fg3/bg0
13                                                                                                          ns right
   0-14 fg3/bg0, 15-104 fg/bg2, 105-119 fg3/bg0
14                                                                                                          dry run
   0-14 fg3/bg0, 15-104 fg/bg2, 105-119 fg3/bg0
15 
   0-14 fg3/bg0, 15-104 fg/bg2, 105-119 fg3/bg0
16 
   0-14 fg3/bg0, 15-104 fg/bg2, 105-119 fg3/bg0
17                  commands come from a registry; each view adds its own
   0-14 fg3/bg0, 15-16 fg/bg2, 17-69 fg3/bg2, 70-104 fg/bg2, 105-119 fg3/bg0
18 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
19 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
20 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
21 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
22 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
23 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
24 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
25 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
26 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
27 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
28 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
29 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
30  ──────────────────────────────────────────────────────────────────────
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
31   check ✓ valid  ! warnings  ✕ errors  ◌ checking  grey ✓ stale
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
32   background checks on start and on file change · c re-checks
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
33 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
34   ↑↓  select    enter  run command    esc  close
   0-0 fg/bg1, 1-4 fg/bg2 b, 5-11 fg2/bg1, 12-14 fg/bg1, 15-21 fg/bg2 b, 22-33 fg2/bg1, 34-36 fg/bg1, 37-41 fg/bg2 b, 42-47 fg2/bg1, 48-119 fg/bg1
35   F1 Help   F2 Plans   F3 Plan   F4 History     target C:\src\greeter  ·  plans ./plans                   planrun 0.1.0
   0-0 fg/bg1, 1-9 fg3/bg1, 10-10 fg/bg1, 11-20 act/bg2 b, 21-21 fg/bg1, 22-30 fg3/bg1, 31-31 fg/bg1, 32-43 fg3/bg1, 44-47 fg/bg1, 48-54 fg3/bg1, 55-68 fg2/bg1, 69-79 fg3/bg1, 80-86 fg2/bg1, 87-105 fg/bg1, 106-118 fg3/bg1, 119-119 fg/bg1
```

File `crates/planrun-tui/tests/snapshots/plans__the_plans_view_lists_every_file_with_its_check_and_run.snap` (full contents):

```text
---
source: crates/planrun-tui/tests/plans.rs
expression: screen(&mut core)
---
 0  PLANRUN  greeter › plans                                                                                        ○ idle
   0-0 fg/bg1, 1-7 fg/bg1 b, 8-9 fg/bg1, 10-16 fg2/bg1, 17-19 fg3/bg1, 20-24 fg/bg1 b, 25-112 fg/bg1, 113-114 fg3/bg1, 115-118 fg2/bg1, 119-119 fg/bg1
 1 ▎ PLANS  5 files in ./plans                                    / filter    PLAN  assay-style.md
   0-0 act/bg1, 1-1 fg/bg1, 2-6 act/bg1 b, 7-8 fg/bg1, 9-26 fg3/bg1, 27-62 fg/bg1, 63-70 fg3/bg1, 71-71 fg/bg1, 72-72 fg/gut, 73-74 fg/bg1, 75-78 fg2/bg1 b, 79-80 fg/bg1, 81-94 fg3/bg1, 95-119 fg/bg1
 2 
   72-72 fg/gut
 3   PLAN                     FORMAT       TASKS CHECK       RUN             Greeter Plan — Part 1: the greet module
   2-5 fg3/bg0 b, 27-32 fg3/bg0 b, 40-44 fg3/bg0 b, 46-50 fg3/bg0 b, 58-60 fg3/bg0 b, 72-72 fg/gut, 74-112 fg/bg0 b
 4   README.md                ─               ─  not a plan  ─               assay · 2 tasks · 8 steps · 12 actions
   27-27 fg2/bg0, 40-43 fg2/bg0, 46-55 fg2/bg0, 58-58 fg3/bg0, 72-72 fg/gut, 74-111 fg2/bg0
 5 ▌ assay-style.md           assay           2  ✓ valid     ○ not run       assay-style.md · 214 lines · 12:34
   0-0 act/bg2, 1-1 fg/bg2, 2-15 fg/bg2 b, 16-26 fg/bg2, 27-31 fg2/bg2, 32-39 fg/bg2, 40-43 fg2/bg2, 44-45 fg/bg2, 46-46 ok/bg2, 47-47 fg/bg2, 48-52 fg2/bg2, 53-57 fg/bg2, 58-58 fg3/bg2, 59-59 fg/bg2, 60-66 fg3/bg2, 67-71 fg/bg2, 72-72 fg/gut, 74-107 fg3/bg0
 6   before-after-style.md    before-after    4  ✓ valid     ○ not run
   27-38 fg2/bg0, 40-43 fg2/bg0, 46-46 ok/bg0, 48-52 fg2/bg0, 58-58 fg3/bg0, 60-66 fg3/bg0, 72-72 fg/gut
 7   devready-style.md        devready        5  ✓ 1 warn    ○ not run       OUTLINE ──────────────────────────── coverage
   27-34 fg2/bg0, 40-43 fg2/bg0, 46-46 ok/bg0, 48-53 warn/bg0, 58-58 fg3/bg0, 60-66 fg3/bg0, 72-72 fg/gut, 74-80 fg3/bg0 b, 82-109 rule/bg0, 111-118 fg3/bg0
 8   superpowers-style.md     superpowers     2  ✓ valid     ○ not run       P1-T1  the greet module      ██████████▪▒▒░░░
   27-37 fg2/bg0, 40-43 fg2/bg0, 46-46 ok/bg0, 48-52 fg2/bg0, 58-58 fg3/bg0, 60-66 fg3/bg0, 72-72 fg/gut, 74-78 meta/bg0, 103-112 fg2/bg0, 113-113 meta/bg0, 114-118 fg3/bg0
 9                                                                           P1-T2  re-export greeting, … █████████▪▒▒▒░░░
   72-72 fg/gut, 74-78 meta/bg0, 103-111 fg2/bg0, 112-112 meta/bg0, 113-118 fg3/bg0
10                                                                           █ action ▪ absorbed ▒ manifest ░ note █ manual
   72-72 fg/gut, 74-74 fg2/bg0, 75-82 fg3/bg0, 83-83 meta/bg0, 84-111 fg3/bg0, 112-112 warn/bg0, 113-119 fg3/bg0
11 
   72-72 fg/gut
12                                                                           CHECK ─────────────────────── ✓ valid · 12:34
   72-72 fg/gut, 74-78 fg3/bg0 b, 80-102 rule/bg0, 104-105 ok/bg0, 106-110 fg2/bg0, 111-118 fg3/bg0
13 
   72-72 fg/gut
14                                                                           STATUS ──────────────────────────── ○ not run
   72-72 fg/gut, 74-79 fg3/bg0 b, 81-108 rule/bg0, 110-111 fg3/bg0, 112-118 fg2/bg0
15                                                                           no journal in .git/planrun for this plan
   72-72 fg/gut, 74-113 fg2/bg0
16 
   72-72 fg/gut
17                                                                           PREFLIGHT ───────────────────────────────────
   72-72 fg/gut, 74-82 fg3/bg0 b, 84-118 rule/bg0
18                                                                           never a background check: it runs right
   72-72 fg/gut, 74-112 fg2/bg0
19                                                                           before each task, and in every dry run
   72-72 fg/gut, 74-111 fg2/bg0
20 
   72-72 fg/gut
21                                                                            enter  inspect with a dry run
   72-72 fg/gut, 74-80 fg/bg2 b, 81-103 fg2/bg0
22 
   72-72 fg/gut
23 
   72-72 fg/gut
24 
   72-72 fg/gut
25 
   72-72 fg/gut
26 
   72-72 fg/gut
27 
   72-72 fg/gut
28 
   72-72 fg/gut
29 
   72-72 fg/gut
30  ──────────────────────────────────────────────────────────────────────
   1-70 rule/bg0, 72-72 fg/gut
31   check ✓ valid  ! warnings  ✕ errors  ◌ checking  grey ✓ stale
   2-7 fg3/bg0, 8-8 ok/bg0, 9-16 fg3/bg0, 17-17 warn/bg0, 18-28 fg3/bg0, 29-29 err/bg0, 30-38 fg3/bg0, 39-39 fg2/bg0, 40-62 fg3/bg0, 72-72 fg/gut
32   background checks on start and on file change · c re-checks
   2-49 fg3/bg0, 50-50 fg2/bg0 b, 51-60 fg3/bg0, 72-72 fg/gut
33 
   72-72 fg/gut
34   enter  inspect    R  run…    c  re-check    /  filter    ctrl+k  commands    ?  help
   0-0 fg/bg1, 1-7 fg/bg2 b, 8-15 fg2/bg1, 16-18 fg/bg1, 19-21 fg/bg2 b, 22-26 fg2/bg1, 27-29 fg/bg1, 30-32 fg/bg2 b, 33-41 fg2/bg1, 42-44 fg/bg1, 45-47 fg/bg2 b, 48-54 fg2/bg1, 55-57 fg/bg1, 58-65 fg/bg2 b, 66-74 fg2/bg1, 75-77 fg/bg1, 78-80 fg/bg2 b, 81-85 fg2/bg1, 86-119 fg/bg1
35   F1 Help   F2 Plans   F3 Plan   F4 History     target C:\src\greeter  ·  plans ./plans                   planrun 0.1.0
   0-0 fg/bg1, 1-9 fg3/bg1, 10-10 fg/bg1, 11-20 act/bg2 b, 21-21 fg/bg1, 22-30 fg3/bg1, 31-31 fg/bg1, 32-43 fg3/bg1, 44-47 fg/bg1, 48-54 fg3/bg1, 55-68 fg2/bg1, 69-79 fg3/bg1, 80-86 fg2/bg1, 87-105 fg/bg1, 106-118 fg3/bg1, 119-119 fg/bg1
```

File `crates/planrun-tui/tests/snapshots/plans__without_a_directory_the_plans_view_lists_the_discovered_plans.snap` (full contents):

```text
---
source: crates/planrun-tui/tests/plans.rs
expression: screen(&mut core)
---
 0  PLANRUN  greeter › plans                                                                                        ○ idle
   0-0 fg/bg1, 1-7 fg/bg1 b, 8-9 fg/bg1, 10-16 fg2/bg1, 17-19 fg3/bg1, 20-24 fg/bg1 b, 25-112 fg/bg1, 113-114 fg3/bg1, 115-118 fg2/bg1, 119-119 fg/bg1
 1 ▎ PLANS  3 files in default globs                              / filter    PLAN  2026-01-01-p1-greet.md
   0-0 act/bg1, 1-1 fg/bg1, 2-6 act/bg1 b, 7-8 fg/bg1, 9-32 fg3/bg1, 33-62 fg/bg1, 63-70 fg3/bg1, 71-71 fg/bg1, 72-72 fg/gut, 73-74 fg/bg1, 75-78 fg2/bg1 b, 79-80 fg/bg1, 81-102 fg3/bg1, 103-119 fg/bg1
 2 
   72-72 fg/gut
 3   PLAN                     FORMAT       TASKS CHECK       RUN             Greeter Plan — Part 1: the greet module
   2-5 fg3/bg0 b, 27-32 fg3/bg0 b, 40-44 fg3/bg0 b, 46-50 fg3/bg0 b, 58-60 fg3/bg0 b, 72-72 fg/gut, 74-112 fg/bg0 b
 4 ▌ 2026-01-01-p1-greet.md   assay           2  ✓ valid     ○ not run       assay · 2 tasks · 8 steps · 12 actions
   0-0 act/bg2, 1-1 fg/bg2, 2-23 fg/bg2 b, 24-26 fg/bg2, 27-31 fg2/bg2, 32-39 fg/bg2, 40-43 fg2/bg2, 44-45 fg/bg2, 46-46 ok/bg2, 47-47 fg/bg2, 48-52 fg2/bg2, 53-57 fg/bg2, 58-58 fg3/bg2, 59-59 fg/bg2, 60-66 fg3/bg2, 67-71 fg/bg2, 72-72 fg/gut, 74-111 fg2/bg0
 5   README.md                ─               ─  not a plan  ─               docs/plans/2026-01-01-p1-greet.md · 214 line…
   27-27 fg2/bg0, 40-43 fg2/bg0, 46-55 fg2/bg0, 58-58 fg3/bg0, 72-72 fg/gut, 74-118 fg3/bg0
 6   2026-01-02-tools.md      superpowers     2  ✓ valid     ○ not run
   27-37 fg2/bg0, 40-43 fg2/bg0, 46-46 ok/bg0, 48-52 fg2/bg0, 58-58 fg3/bg0, 60-66 fg3/bg0, 72-72 fg/gut
 7                                                                           OUTLINE ──────────────────────────── coverage
   72-72 fg/gut, 74-80 fg3/bg0 b, 82-109 rule/bg0, 111-118 fg3/bg0
 8                                                                           P1-T1  the greet module      ██████████▪▒▒░░░
   72-72 fg/gut, 74-78 meta/bg0, 103-112 fg2/bg0, 113-113 meta/bg0, 114-118 fg3/bg0
 9                                                                           P1-T2  re-export greeting, … █████████▪▒▒▒░░░
   72-72 fg/gut, 74-78 meta/bg0, 103-111 fg2/bg0, 112-112 meta/bg0, 113-118 fg3/bg0
10                                                                           █ action ▪ absorbed ▒ manifest ░ note █ manual
   72-72 fg/gut, 74-74 fg2/bg0, 75-82 fg3/bg0, 83-83 meta/bg0, 84-111 fg3/bg0, 112-112 warn/bg0, 113-119 fg3/bg0
11 
   72-72 fg/gut
12                                                                           CHECK ─────────────────────── ✓ valid · 12:34
   72-72 fg/gut, 74-78 fg3/bg0 b, 80-102 rule/bg0, 104-105 ok/bg0, 106-110 fg2/bg0, 111-118 fg3/bg0
13 
   72-72 fg/gut
14                                                                           STATUS ──────────────────────────── ○ not run
   72-72 fg/gut, 74-79 fg3/bg0 b, 81-108 rule/bg0, 110-111 fg3/bg0, 112-118 fg2/bg0
15                                                                           no journal in .git/planrun for this plan
   72-72 fg/gut, 74-113 fg2/bg0
16 
   72-72 fg/gut
17                                                                           PREFLIGHT ───────────────────────────────────
   72-72 fg/gut, 74-82 fg3/bg0 b, 84-118 rule/bg0
18                                                                           never a background check: it runs right
   72-72 fg/gut, 74-112 fg2/bg0
19                                                                           before each task, and in every dry run
   72-72 fg/gut, 74-111 fg2/bg0
20 
   72-72 fg/gut
21                                                                            enter  inspect with a dry run
   72-72 fg/gut, 74-80 fg/bg2 b, 81-103 fg2/bg0
22 
   72-72 fg/gut
23 
   72-72 fg/gut
24 
   72-72 fg/gut
25 
   72-72 fg/gut
26 
   72-72 fg/gut
27 
   72-72 fg/gut
28 
   72-72 fg/gut
29 
   72-72 fg/gut
30  ──────────────────────────────────────────────────────────────────────
   1-70 rule/bg0, 72-72 fg/gut
31   check ✓ valid  ! warnings  ✕ errors  ◌ checking  grey ✓ stale
   2-7 fg3/bg0, 8-8 ok/bg0, 9-16 fg3/bg0, 17-17 warn/bg0, 18-28 fg3/bg0, 29-29 err/bg0, 30-38 fg3/bg0, 39-39 fg2/bg0, 40-62 fg3/bg0, 72-72 fg/gut
32   background checks on start and on file change · c re-checks
   2-49 fg3/bg0, 50-50 fg2/bg0 b, 51-60 fg3/bg0, 72-72 fg/gut
33 
   72-72 fg/gut
34   enter  inspect    R  run…    c  re-check    /  filter    ctrl+k  commands    ?  help
   0-0 fg/bg1, 1-7 fg/bg2 b, 8-15 fg2/bg1, 16-18 fg/bg1, 19-21 fg/bg2 b, 22-26 fg2/bg1, 27-29 fg/bg1, 30-32 fg/bg2 b, 33-41 fg2/bg1, 42-44 fg/bg1, 45-47 fg/bg2 b, 48-54 fg2/bg1, 55-57 fg/bg1, 58-65 fg/bg2 b, 66-74 fg2/bg1, 75-77 fg/bg1, 78-80 fg/bg2 b, 81-85 fg2/bg1, 86-119 fg/bg1
35   F1 Help   F2 Plans   F3 Plan   F4 History     target C:\src\greeter  ·  plans default globs             planrun 0.1.0
   0-0 fg/bg1, 1-9 fg3/bg1, 10-10 fg/bg1, 11-20 act/bg2 b, 21-21 fg/bg1, 22-30 fg3/bg1, 31-31 fg/bg1, 32-43 fg3/bg1, 44-47 fg/bg1, 48-54 fg3/bg1, 55-68 fg2/bg1, 69-79 fg3/bg1, 80-92 fg2/bg1, 93-105 fg/bg1, 106-118 fg3/bg1, 119-119 fg/bg1
```

**Step 2 — verify**

Targeted: the TUI's tests with the re-pinned snapshots and the 256-index tests:

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; cargo test -p planrun-tui
```

Expected (exit code 0; summary lines):

```text
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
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
  git add -- crates/planrun-tui/src/chrome.rs crates/planrun-tui/src/dock/draw.rs crates/planrun-tui/src/draw.rs crates/planrun-tui/src/history.rs crates/planrun-tui/src/inspect/draw.rs crates/planrun-tui/src/plans.rs crates/planrun-tui/src/preview.rs crates/planrun-tui/src/run/draw.rs crates/planrun-tui/src/theme.rs crates/planrun-tui/src/tree.rs crates/planrun-tui/tests/snapshots/inspect__inspect_shows_the_selected_patch_its_verdict_and_the_dry_run.snap crates/planrun-tui/tests/snapshots/palette__the_palette_lists_the_registry_and_runs_the_chosen_command.snap crates/planrun-tui/tests/snapshots/plans__the_plans_view_lists_every_file_with_its_check_and_run.snap crates/planrun-tui/tests/snapshots/plans__without_a_directory_the_plans_view_lists_the_discovered_plans.snap
  $verified = [ordered]@{
      'crates/planrun-tui/src/chrome.rs' = 'c64a1b70f5c2c1b08d196afd5233a15296a9f2eb'
      'crates/planrun-tui/src/dock/draw.rs' = 'dedfb7c1b859ea2c1b8ece1a702f6e9f50d355e6'
      'crates/planrun-tui/src/draw.rs' = '059754614a0456ffa8f9c4b12241975d82de28e1'
      'crates/planrun-tui/src/history.rs' = '77e2f55710886033450ec4f96ac7eab7d95a0129'
      'crates/planrun-tui/src/inspect/draw.rs' = 'c5b7447b023e57ac57106edc431f7ed55ad4952f'
      'crates/planrun-tui/src/plans.rs' = '66a72eaff29d72ec1dbf48deca81850be09d9c1a'
      'crates/planrun-tui/src/preview.rs' = '544b63f98998bafbc608e9be6663ce614b637d89'
      'crates/planrun-tui/src/run/draw.rs' = '1634f302f4862727fdfbeaa6a96c441c2da743be'
      'crates/planrun-tui/src/theme.rs' = 'dce6cfdb0b741a3a01e9e4bee9733819e3a20360'
      'crates/planrun-tui/src/tree.rs' = '62c41f7bb30971ab816d585c136f7f6b1685341f'
      'crates/planrun-tui/tests/snapshots/inspect__inspect_shows_the_selected_patch_its_verdict_and_the_dry_run.snap' = 'e85dea0e36c81bbee79006f102761357cbd5c343'
      'crates/planrun-tui/tests/snapshots/palette__the_palette_lists_the_registry_and_runs_the_chosen_command.snap' = 'e8de0b724067e7f5ba732054e083e8ccb6e3885c'
      'crates/planrun-tui/tests/snapshots/plans__the_plans_view_lists_every_file_with_its_check_and_run.snap' = '19ef58f5fb89024f9519805adf22074fc8abf7f6'
      'crates/planrun-tui/tests/snapshots/plans__without_a_directory_the_plans_view_lists_the_discovered_plans.snap' = 'b720bf99fc57fb992671d780c3e95994bbaf9639'
  }
  $differ = @($verified.Keys | Where-Object { (git rev-parse ":$_") -ne $verified[$_] })
  if ($differ.Count -eq 0) { git commit -m "P8-T2: surfaces and gaps instead of hairlines" }
  else { "staged files differ from the verified tree: $($differ -join ', ')" }
} else { "the gate failed (exit code $gate): fix the task before committing" }
git status --porcelain
```

Expected: the commit, then no output from `git status --porcelain`. A line naming files instead of the commit means those files differ from the verified tree.

### P8-T3: the navigator's hierarchy and tags

**Goal:** D98's navigator. A task's id in meta bold and its title fg bold, a step in fg2, an action in fg3 except the selected (fg bold) and the running one (fg); a Manual's `⚑` stays warn. `Tree::lines` puts a blank row before every task but the first: drawn only, `Tree::rows` and the keys are unchanged. Tags: Inspect's `tag` drops `auto` and the open gate; Inspect's task rows get the Manual count (`tree::manual_tag`); Run drops `applied` and a passed action's duration, shows the running action's elapsed time (`Run::now`, set on every tick) and `gate shut` (warn) on a pending commit once an action of its task ended failed, refused, skipped by you, accepted or missing. The inspect snapshot changes (tags, colours, the blank row); `the_assumed_policy_changes_a_script_s_tag` now expects no tag under `auto`. `run_tests.rs` tests the elapsed time and `gate shut`; `tree.rs` tests the blank row.

**Files**

- Modify `crates/planrun-tui/src/app.rs`
- Modify `crates/planrun-tui/src/inspect.rs`
- Modify `crates/planrun-tui/src/run.rs`
- Create `crates/planrun-tui/src/run_tests.rs`
- Modify `crates/planrun-tui/src/tree.rs`
- Modify `crates/planrun-tui/tests/inspect.rs`
- Modify `crates/planrun-tui/tests/snapshots/inspect__inspect_shows_the_selected_patch_its_verdict_and_the_dry_run.snap`

Over 300 lines, so they come as exact diffs: `crates/planrun-tui/src/app.rs`, `crates/planrun-tui/src/inspect.rs`, `crates/planrun-tui/src/run.rs`, `crates/planrun-tui/src/tree.rs`.

**Step 1 — write the files**

File `crates/planrun-tui/src/app.rs` (exact diff; save the block as `$env:TEMP\p8-t3-crates-planrun-tui-src-app-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/app.rs b/crates/planrun-tui/src/app.rs
index f72b1e9..ae8c65e 100644
--- a/crates/planrun-tui/src/app.rs
+++ b/crates/planrun-tui/src/app.rs
@@ -205,6 +205,7 @@ impl App {
         self.frame = u8::try_from((now / 250) % 4).unwrap_or(0);
         if let Some(run) = self.run.as_mut() {
             run.frame = self.frame;
+            run.now = now;
         }
         if now < self.next_poll {
             return Vec::new();
```

```powershell
git apply --whitespace=nowarn "$env:TEMP\p8-t3-crates-planrun-tui-src-app-rs.patch"
Remove-Item "$env:TEMP\p8-t3-crates-planrun-tui-src-app-rs.patch"
```

File `crates/planrun-tui/src/inspect.rs` (exact diff; save the block as `$env:TEMP\p8-t3-crates-planrun-tui-src-inspect-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/inspect.rs b/crates/planrun-tui/src/inspect.rs
index 7a906fa..f9b1b45 100644
--- a/crates/planrun-tui/src/inspect.rs
+++ b/crates/planrun-tui/src/inspect.rs
@@ -284,7 +284,12 @@ impl Inspect {
                     all.extend(report.manifest.iter().map(finding_mark));
                 }
                 let (glyph, color) = worst(&all);
-                Mark::plain(glyph, color)
+                Mark {
+                    glyph,
+                    color,
+                    tag: tree::manual_tag(task, Glyphs::unicode()),
+                    tag_color: Token::Warn,
+                }
             }
         }
     }
@@ -428,13 +433,14 @@ fn worst(all: &[(Glyph, Token)]) -> (Glyph, Token) {
     (Glyph::Dot, Token::Fg3)
 }
 
-/// The tag of an action in Inspect: what the policy will do.
+/// The tag of an action in Inspect: what the policy will do, when it is not `auto` (D98). A
+/// commit's gate is open before a run, so it shows no tag unless it needs a typed yes.
 pub fn tag(action: &Action, decision: Decision) -> (String, Token) {
     if matches!(action.kind, ActionKind::Commit(_)) && decision != Decision::TypedYes {
-        return ("gate".into(), Token::Fg2);
+        return (String::new(), Token::Fg3);
     }
     match decision {
-        Decision::Auto => ("auto".into(), Token::Fg3),
+        Decision::Auto => (String::new(), Token::Fg3),
         Decision::Ask(_) | Decision::AskUnscoped => ("ask".into(), Token::Fg2),
         Decision::TypedYes => ("type yes".into(), Token::Err),
         Decision::Wait => ("waits".into(), Token::Warn),
```

```powershell
git apply --whitespace=nowarn "$env:TEMP\p8-t3-crates-planrun-tui-src-inspect-rs.patch"
Remove-Item "$env:TEMP\p8-t3-crates-planrun-tui-src-inspect-rs.patch"
```

File `crates/planrun-tui/src/run.rs` (exact diff; save the block as `$env:TEMP\p8-t3-crates-planrun-tui-src-run-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/run.rs b/crates/planrun-tui/src/run.rs
index 0a0be80..9051732 100644
--- a/crates/planrun-tui/src/run.rs
+++ b/crates/planrun-tui/src/run.rs
@@ -180,6 +180,8 @@ pub struct Run {
     pub ending: bool,
     /// The spinner's frame.
     pub frame: u8,
+    /// The clock at the last tick, for the running action's elapsed time.
+    pub now: u64,
 }
 
 /// What the upper right panel shows while a run is on.
@@ -235,6 +237,7 @@ impl Run {
             inspector: Inspector::Changes,
             ending: false,
             frame: 0,
+            now,
         }
     }
 
@@ -612,21 +615,10 @@ impl Run {
                 if self.current == Some(t) {
                     return Mark::plain(Glyph::Failed, Token::Err);
                 }
-                let manual = self.plan().tasks[t]
-                    .steps
-                    .iter()
-                    .flat_map(|s| s.actions.iter())
-                    .filter(|a| matches!(a.kind, ActionKind::Manual { .. }))
-                    .count();
-                let tag = if manual > 0 {
-                    format!("{} {manual}", Glyphs::unicode().get(Glyph::Manual))
-                } else {
-                    String::new()
-                };
                 Mark {
                     glyph: Glyph::Pending,
                     color: Token::Fg3,
-                    tag,
+                    tag: tree::manual_tag(&self.plan().tasks[t], Glyphs::unicode()),
                     tag_color: Token::Warn,
                 }
             }
@@ -693,21 +685,16 @@ impl Run {
         let file = planrun_exec::handler::file_path(&action.kind).is_some()
             && !matches!(action.kind, ActionKind::Generated { .. });
         if file && self.applied(t, s, a) {
-            return Mark {
-                glyph: Glyph::Done,
-                color: Token::Ok,
-                tag: "applied".into(),
-                tag_color: Token::Fg3,
-            };
+            return Mark::plain(Glyph::Done, Token::Ok);
         }
         match self.acts.get(&(t, s, a)) {
-            Some(Act::Running(_)) => Mark {
+            Some(Act::Running(since)) => Mark {
                 glyph: Glyph::Running,
                 color: Token::Act,
-                tag: "running".into(),
+                tag: text::duration(self.now.saturating_sub(*since)),
                 tag_color: Token::Act,
             },
-            Some(Act::Ended { outcome, took }) => {
+            Some(Act::Ended { outcome, .. }) => {
                 let (glyph, color) = match outcome {
                     Outcome::Passed
                     | Outcome::Confirmed
@@ -721,7 +708,7 @@ impl Run {
                     }
                 };
                 let tag = match outcome {
-                    Outcome::Passed | Outcome::Confirmed => text::duration(*took),
+                    Outcome::Passed | Outcome::Confirmed => String::new(),
                     other => outcome_word(*other).to_owned(),
                 };
                 Mark {
@@ -738,7 +725,12 @@ impl Run {
                     &plan.source,
                     &planrun_exec::policy::DefaultClassifier,
                 );
-                let (tag, tag_color) = tag(action, decision);
+                let (tag, tag_color) =
+                    if matches!(action.kind, ActionKind::Commit(_)) && self.gate_shut(t) {
+                        ("gate shut".to_owned(), Token::Warn)
+                    } else {
+                        tag(action, decision)
+                    };
                 Mark {
                     glyph: Glyph::Pending,
                     color: Token::Fg3,
@@ -749,6 +741,26 @@ impl Run {
         }
     }
 
+    /// Whether the journal shows task `t` holding an outcome that closes its commit gate (D75):
+    /// a failed, unconfirmed, skipped-by-you or accepted action, or a missing `Generated` path,
+    /// as each action's last outcome. A Gate that ran in an ended session also closes it; the
+    /// journal does not show that here, and the runner's question still asks.
+    fn gate_shut(&self, t: usize) -> bool {
+        self.acts.range((t, 0, 0)..(t + 1, 0, 0)).any(|(_, act)| {
+            matches!(
+                act,
+                Act::Ended {
+                    outcome: Outcome::Failed
+                        | Outcome::Refused
+                        | Outcome::SkippedUser
+                        | Outcome::Accepted
+                        | Outcome::Missing,
+                    ..
+                }
+            )
+        })
+    }
+
     /// Handles `key` outside the dock; false when it is not the run view's.
     pub fn key(&mut self, key: Key) -> bool {
         match key {
@@ -927,3 +939,7 @@ pub fn clock(ms: u64) -> String {
     let s = ms / 1000;
     format!("{:02}:{:02}", s / 60, s % 60)
 }
+
+#[cfg(test)]
+#[path = "run_tests.rs"]
+mod tests;
```

```powershell
git apply --whitespace=nowarn "$env:TEMP\p8-t3-crates-planrun-tui-src-run-rs.patch"
Remove-Item "$env:TEMP\p8-t3-crates-planrun-tui-src-run-rs.patch"
```

File `crates/planrun-tui/src/run_tests.rs` (full contents):

```rust
//! The run view's own tests: the navigator's tags (D98).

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
```

File `crates/planrun-tui/src/tree.rs` (exact diff; save the block as `$env:TEMP\p8-t3-crates-planrun-tui-src-tree-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/tree.rs b/crates/planrun-tui/src/tree.rs
index 62c41f7..e5c1e04 100644
--- a/crates/planrun-tui/src/tree.rs
+++ b/crates/planrun-tui/src/tree.rs
@@ -1,6 +1,9 @@
-//! The navigator (docs/tui-design.md §6.B/C, decision D87): Task → Step → Action, 36 columns. A
-//! row is a status glyph, a kind glyph, a label and a tag; tasks fold. The mode decides each
-//! row's status and tag: Inspect from the dry run and the assumed policy, Run from the journal.
+//! The navigator (docs/tui-design.md §6.B/C, decisions D87, D98): Task → Step → Action, 36
+//! columns. A row is a status glyph, a kind glyph, a label and a tag; tasks fold, and a blank row
+//! (drawn only, never selected) separates them. Weight and colour carry the hierarchy: a task's
+//! id in meta and title in fg, both bold; a step in fg2; an action in fg3 unless it is selected
+//! or running. The mode decides each row's status and tag: Inspect from the dry run and the
+//! assumed policy, Run from the journal.
 
 use std::collections::BTreeSet;
 
@@ -46,7 +49,7 @@ pub struct Mark {
     pub glyph: Glyph,
     /// Its colour.
     pub color: Token,
-    /// The tag on the right (`auto`, `0.1s`, a hash).
+    /// The tag on the right (`ask`, `1.2s`, a hash), empty when it would add nothing (D98).
     pub tag: String,
     /// Its colour.
     pub tag_color: Token,
@@ -112,6 +115,19 @@ impl Tree {
         }
     }
 
+    /// What the navigator draws, top to bottom: the rows, with a blank line (`None`) before every
+    /// task but the first.
+    pub fn lines(&self, plan: &Plan) -> Vec<Option<Node>> {
+        let mut lines = Vec::new();
+        for node in self.rows(plan) {
+            if matches!(node, Node::Task(t) if t > 0) {
+                lines.push(None);
+            }
+            lines.push(Some(node));
+        }
+        lines
+    }
+
     /// Selects `node`, unfolding its task.
     pub fn select(&mut self, node: Node) {
         self.folded.remove(&node.task());
@@ -171,14 +187,17 @@ impl Tree {
         g: Glyphs,
     ) {
         band(buf, area, Surface::Side, focused, "PLAN", title, g);
-        let rows = self.rows(plan);
+        let lines = self.lines(plan);
         let current = self.current(plan);
         let height = usize::from(area.height.saturating_sub(2));
         let at = current
-            .and_then(|c| rows.iter().position(|r| *r == c))
+            .and_then(|c| lines.iter().position(|l| *l == Some(c)))
             .unwrap_or(0);
         let top = (at + 1).saturating_sub(height);
-        for (i, node) in rows.iter().enumerate().skip(top).take(height) {
+        for (i, line) in lines.iter().enumerate().skip(top).take(height) {
+            let Some(node) = line else {
+                continue;
+            };
             let y = area.y + 2 + u16::try_from(i - top).unwrap_or(0);
             let selected = Some(*node) == current;
             if selected {
@@ -223,11 +242,9 @@ fn draw_row(
             let task = &plan.tasks[t];
             let fold = if folded { Glyph::Closed } else { Glyph::Open };
             pen.glyph(fold, bold(Token::Fg3).bg(bg.color())).gap(1);
-            let style = bold(Token::Fg).bg(bg.color());
-            pen.text(
-                &format!("{} {}", task.id.raw, plan.text(&task.title)),
-                style,
-            );
+            pen.text(&task.id.raw, bold(Token::Meta).bg(bg.color()))
+                .gap(1);
+            pen.text(plan.text(&task.title), bold(Token::Fg).bg(bg.color()));
         }
         Node::Step(t, s) => {
             let step = &plan.tasks[t].steps[s];
@@ -236,21 +253,45 @@ fn draw_row(
                 .number
                 .map_or_else(|| g.get(Glyph::Dot).to_owned(), |n| n.to_string());
             let title = step.title.as_ref().map_or("", |t| plan.text(t));
-            pen.text(&number, bold(Token::Fg3).bg(bg.color())).gap(1);
+            pen.text(&number, on(Token::Fg2)).gap(1);
             pen.text(title, on(Token::Fg2));
         }
         Node::Action(t, s, a) => {
             let action = &plan.tasks[t].steps[s].actions[a];
+            let lit = selected || mark.glyph == Glyph::Running;
+            let color = if lit { Token::Fg } else { Token::Fg3 };
+            let style = if selected {
+                bold(color).bg(bg.color())
+            } else {
+                on(color)
+            };
+            let kind = match action.kind {
+                ActionKind::Manual { .. } => bold(Token::Warn).bg(bg.color()),
+                _ => style,
+            };
             pen.gap(4);
-            pen.glyph(kind_glyph(action), bold(kind_color(action)).bg(bg.color()))
-                .gap(1);
-            pen.text(&label(plan, action), on(Token::Fg2));
+            pen.glyph(kind_glyph(action), kind).gap(1);
+            pen.text(&label(plan, action), style);
         }
     }
     let mut pen = Pen::new(buf, label_end, y, area.right().saturating_sub(1), g);
     pen.right(&mark.tag, on(mark.tag_color));
 }
 
+/// A task's tag when it has Manual actions: `⚑ n` (D98); empty otherwise.
+pub fn manual_tag(task: &planrun_model::Task, g: Glyphs) -> String {
+    let n = task
+        .steps
+        .iter()
+        .flat_map(|s| s.actions.iter())
+        .filter(|a| matches!(a.kind, ActionKind::Manual { .. }))
+        .count();
+    if n == 0 {
+        return String::new();
+    }
+    format!("{} {n}", g.get(Glyph::Manual))
+}
+
 /// The kind glyph of an action.
 pub fn kind_glyph(action: &Action) -> Glyph {
     match &action.kind {
@@ -297,3 +338,35 @@ pub fn first_line(s: &str) -> String {
         .unwrap_or("")
         .to_owned()
 }
+
+#[cfg(test)]
+mod tests {
+    use planrun_parse::{Registry, parse_plan};
+
+    use super::*;
+
+    const PLAN: &str = include_str!("../../../tests/corpus/synthetic/assay-style.md");
+
+    fn plan() -> Plan {
+        let registry = Registry::with_builtins().unwrap_or_else(|e| panic!("{e}"));
+        parse_plan(&registry, "assay-style.md", PLAN.as_bytes(), None)
+            .unwrap_or_else(|e| panic!("{e:?}"))
+            .plan
+    }
+
+    #[test]
+    fn a_blank_line_separates_tasks_and_the_keys_never_land_on_it() {
+        let plan = plan();
+        let mut tree = Tree::default();
+        let lines = tree.lines(&plan);
+        assert_eq!(lines[0], Some(Node::Task(0)));
+        let blank = lines.iter().position(Option::is_none);
+        let second = lines.iter().position(|l| *l == Some(Node::Task(1)));
+        assert_eq!(blank.map(|b| b + 1), second);
+        assert_eq!(lines.iter().filter(|l| l.is_none()).count(), 1);
+        let last_of_first = tree.rows(&plan)[second.unwrap_or(0) - 2];
+        tree.selected = Some(last_of_first);
+        assert!(tree.key(Key::Down, &plan));
+        assert_eq!(tree.selected, Some(Node::Task(1)));
+    }
+}
```

```powershell
git apply --whitespace=nowarn "$env:TEMP\p8-t3-crates-planrun-tui-src-tree-rs.patch"
Remove-Item "$env:TEMP\p8-t3-crates-planrun-tui-src-tree-rs.patch"
```

File `crates/planrun-tui/tests/inspect.rs` (full contents):

```rust
//! The plan view in Inspect (docs/tui-design.md §6.B, D84) on the synthetic assay plan.

mod support;

use std::time::Duration;

use planrun_tui::jobs::Bg;
use planrun_tui::keys::Key;
use planrun_tui::tree::Node;
use support::{screen, setup};

/// A core with `assay-style.md` open in Inspect and its dry run done.
fn inspected(setup: &support::Setup) -> planrun_tui::driver::Core<ratatui::backend::TestBackend> {
    let mut core = setup.core();
    core.key(Key::Enter);
    let done = core.wait(Duration::from_secs(60), |app| {
        app.inspect()
            .is_some_and(|i| matches!(i.dry, Bg::Current(_)))
    });
    assert!(done, "the dry run did not finish");
    core
}

#[test]
fn inspect_shows_the_selected_patch_its_verdict_and_the_dry_run() {
    let setup = setup(&["assay-style.md"]);
    let mut core = inspected(&setup);
    for _ in 0..3 {
        core.key(Key::Down);
    }
    let node = core.app().inspect().and_then(|i| i.tree.current(i.plan()));
    assert_eq!(node, Some(Node::Action(0, 1, 1)));
    insta::assert_snapshot!(screen(&mut core));
}

#[test]
fn the_assumed_policy_changes_a_script_s_tag() {
    let setup = setup(&["assay-style.md"]);
    let mut core = inspected(&setup);
    let tag = |core: &planrun_tui::driver::Core<_>| {
        let inspect = core.app().inspect().unwrap_or_else(|| panic!("no inspect"));
        inspect.mark(Node::Action(0, 2, 1)).tag
    };
    assert_eq!(tag(&core), "ask");
    for key in [Key::Char('a'), Key::Char('b'), Key::Enter] {
        core.key(key);
    }
    assert_eq!(tag(&core), "", "auto shows no tag (D98)");
    let described = core.app().inspect().map(|i| i.assumed.describe());
    assert_eq!(described.as_deref(), Some("auto build"));
}

#[test]
fn esc_goes_back_to_plans_and_f3_returns() {
    let setup = setup(&["assay-style.md"]);
    let mut core = inspected(&setup);
    core.key(Key::Esc);
    assert!(screen(&mut core).contains("PLANS"));
    core.key(Key::F(3));
    assert!(screen(&mut core).contains("INSPECT"));
}
```

File `crates/planrun-tui/tests/snapshots/inspect__inspect_shows_the_selected_patch_its_verdict_and_the_dry_run.snap` (full contents):

```text
---
source: crates/planrun-tui/tests/inspect.rs
expression: screen(&mut core)
---
 0  PLANRUN  greeter › assay-style.md › P1-T1 › ± src/lib.rs                      INSPECT   policy default  dry run ✓ 4 ok
   0-0 fg/bg1, 1-7 fg/bg1 b, 8-9 fg/bg1, 10-16 fg2/bg1, 17-19 fg3/bg1, 20-33 fg2/bg1, 34-36 fg3/bg1, 37-41 fg2/bg1, 42-44 fg3/bg1, 45-56 fg/bg1 b, 57-77 fg/bg1, 78-86 meta/bg1 b, 87-95 fg3/bg1, 96-102 fg/bg1 b, 103-112 fg3/bg1, 113-114 ok/bg1, 115-118 fg2/bg1, 119-119 fg/bg1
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
20  ·   2 verify                          DRY RUN  advisory · preflight decides at run time                         exit 0
   0-0 fg/side, 1-1 fg3/side b, 2-4 fg/side, 5-5 fg2/side, 6-6 fg/side, 7-12 fg2/side, 13-35 fg/side, 36-36 fg/gut, 37-38 fg/wellband, 39-45 fg2/wellband b, 46-47 fg/wellband, 48-87 fg3/wellband, 88-112 fg/wellband, 113-118 ok/wellband, 119-119 fg/wellband
21  ·     $ New-Item -ItemType Di… ask
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg3/side, 8-8 fg/side, 9-30 fg3/side, 31-31 fg/side, 32-34 fg2/side, 35-35 fg/side, 36-36 fg/gut, 37-119 fg/well
22  ·     $ cargo test; $gate = $… ask    ✓        dirt       none in the paths the plan touches
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg3/side, 8-8 fg/side, 9-30 fg3/side, 31-31 fg/side, 32-34 fg2/side, 35-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 ok/well b, 40-47 fg/well, 48-51 fg3/well, 52-58 fg/well, 59-92 fg2/well, 93-119 fg/well
23  ·   3 commit                          ✓ P1-T1  step 1     + src/greet.rs  create, simulates
   0-0 fg/side, 1-1 fg3/side b, 2-4 fg/side, 5-5 fg2/side, 6-6 fg/side, 7-12 fg2/side, 13-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 ok/well b, 40-40 fg/well, 41-45 meta/well, 46-47 fg/well, 48-53 fg3/well, 54-58 fg/well, 59-91 fg2/well, 92-119 fg/well
24  ·     ⊙ commit                        ✓ P1-T1  step 1     ± src/lib.rs  aa80cf1 → 97bd92a, simulates
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg3/side, 8-8 fg/side, 9-14 fg3/side, 15-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 ok/well b, 40-40 fg/well, 41-45 meta/well, 46-47 fg/well, 48-53 fg3/well, 54-58 fg/well, 59-100 fg2/well, 101-119 fg/well
25                                        · P1-T1  step 2     $ cargo test greet  would ask (Build)
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 fg3/well b, 40-40 fg/well, 41-45 meta/well, 46-47 fg/well, 48-53 fg3/well, 54-58 fg/well, 59-95 fg2/well, 96-119 fg/well
26                                        · P1-T1  step 2     $ cargo test; $gate = $LASTEX…  would ask (Build)
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 fg3/well b, 40-40 fg/well, 41-45 meta/well, 46-47 fg/well, 48-53 fg3/well, 54-58 fg/well, 59-107 fg2/well, 108-119 fg/well
27                                        · P1-T1  step 3     ⊙ commit  would ask (Modify)
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 fg3/well b, 40-40 fg/well, 41-45 meta/well, 46-47 fg/well, 48-53 fg3/well, 54-58 fg/well, 59-86 fg2/well, 87-119 fg/well
28                                        · P1-T2  step ·     ∗ docs/modules.txt  not checked
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 fg3/well b, 40-40 fg/well, 41-45 meta/well, 46-47 fg/well, 48-53 fg3/well, 54-58 fg/well, 59-89 fg2/well, 90-119 fg/well
29                                        ✓ P1-T2  step 1     ± src/lib.rs  97bd92a → 6b269fc, simulates
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 ok/well b, 40-40 fg/well, 41-45 meta/well, 46-47 fg/well, 48-53 fg3/well, 54-58 fg/well, 59-100 fg2/well, 101-119 fg/well
30                                        ✓ P1-T2  step 1     − src/old.rs  delete, simulates
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 ok/well b, 40-40 fg/well, 41-45 meta/well, 46-47 fg/well, 48-53 fg3/well, 54-58 fg/well, 59-89 fg2/well, 90-119 fg/well
31                                        · P1-T2  step 1     ∗ docs/modules.txt  not checked
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 fg3/well b, 40-40 fg/well, 41-45 meta/well, 46-47 fg/well, 48-53 fg3/well, 54-58 fg/well, 59-89 fg2/well, 90-119 fg/well
32                                        · P1-T2  step 2     $ New-Item -ItemType Director…  would ask (Modify)
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 fg3/well b, 40-40 fg/well, 41-45 meta/well, 46-47 fg/well, 48-53 fg3/well, 54-58 fg/well, 59-108 fg2/well, 109-119 fg/well
33                                        · P1-T2  step 2     $ cargo test; $gate = $LASTEX…  would ask (Build)
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 fg3/well b, 40-40 fg/well, 41-45 meta/well, 46-47 fg/well, 48-53 fg3/well, 54-58 fg/well, 59-107 fg2/well, 108-119 fg/well
34   R  run with this policy    shift+R  from this task    a  policy…    enter  fold    tab  panel    esc  plans
   0-0 fg/bg1, 1-3 fg/bg2 b, 4-24 fg2/bg1, 25-27 fg/bg1, 28-36 fg/bg2 b, 37-51 fg2/bg1, 52-54 fg/bg1, 55-57 fg/bg2 b, 58-65 fg2/bg1, 66-68 fg/bg1, 69-75 fg/bg2 b, 76-80 fg2/bg1, 81-83 fg/bg1, 84-88 fg/bg2 b, 89-94 fg2/bg1, 95-97 fg/bg1, 98-102 fg/bg2 b, 103-108 fg2/bg1, 109-119 fg/bg1
35   F1 Help   F2 Plans   F3 Plan   F4 History     target C:\src\greeter  ·  plans ./plans                   planrun 0.1.0
   0-0 fg/bg1, 1-9 fg3/bg1, 10-10 fg/bg1, 11-20 fg3/bg1, 21-21 fg/bg1, 22-30 act/bg2 b, 31-31 fg/bg1, 32-43 fg3/bg1, 44-47 fg/bg1, 48-54 fg3/bg1, 55-68 fg2/bg1, 69-79 fg3/bg1, 80-86 fg2/bg1, 87-105 fg/bg1, 106-118 fg3/bg1, 119-119 fg/bg1
```

**Step 2 — verify**

Targeted: the TUI's tests, with the navigator's and the run view's new unit tests:

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; cargo test -p planrun-tui
```

Expected (exit code 0; summary lines):

```text
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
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
  git add -- crates/planrun-tui/src/app.rs crates/planrun-tui/src/inspect.rs crates/planrun-tui/src/run.rs crates/planrun-tui/src/run_tests.rs crates/planrun-tui/src/tree.rs crates/planrun-tui/tests/inspect.rs crates/planrun-tui/tests/snapshots/inspect__inspect_shows_the_selected_patch_its_verdict_and_the_dry_run.snap
  $verified = [ordered]@{
      'crates/planrun-tui/src/app.rs' = 'ae8c65e3043dcd00b013f2d6f2e16f96a7df5062'
      'crates/planrun-tui/src/inspect.rs' = 'f9b1b4531fe0a7f1976eb3bd413793e3ad6eccf2'
      'crates/planrun-tui/src/run.rs' = '90517329b71655e7439b44a707a6f1ac057425d3'
      'crates/planrun-tui/src/run_tests.rs' = '063c1c4b0ffc341c4b2a24c523698c7506d6de94'
      'crates/planrun-tui/src/tree.rs' = 'e5c1e04426f0443d22a3c219a04c35927e061d8d'
      'crates/planrun-tui/tests/inspect.rs' = 'c72a3ad98af61ca38949ef18c1bdc488346c154d'
      'crates/planrun-tui/tests/snapshots/inspect__inspect_shows_the_selected_patch_its_verdict_and_the_dry_run.snap' = '28e2775641fa9781366ebbd2fe41f96109f0b2d0'
  }
  $differ = @($verified.Keys | Where-Object { (git rev-parse ":$_") -ne $verified[$_] })
  if ($differ.Count -eq 0) { git commit -m "P8-T3: the navigator's hierarchy and tags" }
  else { "staged files differ from the verified tree: $($differ -join ', ')" }
} else { "the gate failed (exit code $gate): fix the task before committing" }
git status --porcelain
```

Expected: the commit, then no output from `git status --porcelain`. A line naming files instead of the commit means those files differ from the verified tree.

### P8-T4: the console grouped by task, with glyphs and t for times

**Goal:** D98's console. A `Line` carries its glyph and colour, an id shown in meta (a commit's hash) and, for a separator, its task. `TASK` lines become `── P2-T2 <title> ───` separators, ending in `✓` and the hash or `✕ stopped` once the task ended (`run::task_end`, from the run state); events show their glyph and fg2 text instead of a label (`·` prose and preflight, `±` a step's files, `✓` a step found done, `⊙` a commit, a verdict's `✓ ✕ ! ⊘`); a command is `$ …` in act; stdout sits under a `│` gutter, stderr under `▌` in warn. The filters keep their kinds. Times are hidden until `t` (`Run::times`, for the session); the band shows `t times`, the footer `t times`, help and the palette list it. No snapshot holds a run's console; `run_tests.rs` tests `t` and the separator's end.

**Files**

- Modify `crates/planrun-tui/src/app.rs`
- Modify `crates/planrun-tui/src/help.rs`
- Modify `crates/planrun-tui/src/run.rs`
- Modify `crates/planrun-tui/src/run/draw.rs`
- Modify `crates/planrun-tui/src/run_tests.rs`

Over 300 lines, so they come as exact diffs: `crates/planrun-tui/src/app.rs`, `crates/planrun-tui/src/run.rs`, `crates/planrun-tui/src/run/draw.rs`.

**Step 1 — write the files**

File `crates/planrun-tui/src/app.rs` (exact diff; save the block as `$env:TEMP\p8-t4-crates-planrun-tui-src-app-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/app.rs b/crates/planrun-tui/src/app.rs
index ae8c65e..59ced46 100644
--- a/crates/planrun-tui/src/app.rs
+++ b/crates/planrun-tui/src/app.rs
@@ -605,6 +605,12 @@ impl App {
                     Cmd::Key(Key::Char(key)),
                 ));
             }
+            out.push(command(
+                "VIEW",
+                "Console: show or hide the times".to_owned(),
+                "t",
+                Cmd::Key(Key::Char('t')),
+            ));
         }
         out.push(command(
             "VIEW",
```

```powershell
git apply --whitespace=nowarn "$env:TEMP\p8-t4-crates-planrun-tui-src-app-rs.patch"
Remove-Item "$env:TEMP\p8-t4-crates-planrun-tui-src-app-rs.patch"
```

File `crates/planrun-tui/src/help.rs` (full contents):

```rust
//! Help (F1, `?`): the keys of docs/tui-design.md §7 over the view, and the view's own keys
//! from its footer.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use crate::draw::{Pen, fill, hrule};
use crate::glyph::Glyphs;
use crate::theme::{Token, bold, on};

/// The keys, as §7 lists them.
pub const KEYS: [(&str, &str); 17] = [
    ("F1 / ?", "help"),
    ("F2 F3 F4", "Plans · Plan · History"),
    ("↑↓ j k", "move"),
    ("←→ h l", "fold and unfold"),
    ("enter", "open / inspect"),
    ("esc", "back (in a dock: nothing; answers are explicit)"),
    ("tab shift+tab", "focus the next or previous panel"),
    (
        "R / shift+R",
        "run / run from this task, with Inspect's policy",
    ),
    ("a", "Inspect: the assumed policy"),
    ("c", "check the plans again"),
    ("o", "open a shell, when a question offers it"),
    ("ctrl+c", "end planrun after a confirm in the dock (D91)"),
    (
        "f · 1–5 · t",
        "console: follow · filter · times since the run started",
    ),
    ("ctrl+k", "commands"),
    ("ctrl+p", "go to a file or an action of the plan"),
    ("q", "back; quits only from Plans with no run active"),
    (
        "typed answers",
        "the whole word, then enter; a single key never answers",
    ),
];

/// Draws help over `area`; `view` is the current view's footer keys.
pub fn draw(buf: &mut Buffer, area: Rect, view: &[(String, String)], g: Glyphs) {
    let width = 84.min(area.width.saturating_sub(4));
    let rows = u16::try_from(KEYS.len() + view.len() + 6).unwrap_or(u16::MAX);
    let height = rows.min(area.height.saturating_sub(2));
    let x = area.x + (area.width - width) / 2;
    let y = area.y + 1;
    let frame = Rect::new(x, y, width, height);
    fill(buf, frame, on(Token::Fg, Token::Bg2));
    let mut row = y + 1;
    Pen::new(buf, x + 2, row, x + width - 2, g)
        .text("KEYS", bold(Token::Act).bg(Token::Bg2.color()));
    Pen::new(buf, x + 2, row, x + width - 2, g).right("esc closes", on(Token::Fg3, Token::Bg2));
    row += 1;
    for (key, what) in KEYS {
        if row >= y + height - 1 {
            return;
        }
        let mut pen = Pen::new(buf, x + 2, row, x + width - 2, g);
        pen.cell(key, 16, bold(Token::Fg).bg(Token::Bg2.color()));
        pen.text(what, on(Token::Fg2, Token::Bg2));
        row += 1;
    }
    if view.is_empty() || row + 2 >= y + height {
        return;
    }
    hrule(buf, x, x + width, row, g);
    row += 1;
    Pen::new(buf, x + 2, row, x + width - 2, g)
        .text("THIS VIEW", bold(Token::Fg3).bg(Token::Bg2.color()));
    row += 1;
    for (key, what) in view {
        if row >= y + height - 1 {
            return;
        }
        let mut pen = Pen::new(buf, x + 2, row, x + width - 2, g);
        pen.cell(key, 16, bold(Token::Fg).bg(Token::Bg2.color()));
        pen.text(what, on(Token::Fg2, Token::Bg2));
        row += 1;
    }
}
```

File `crates/planrun-tui/src/run.rs` (exact diff; save the block as `$env:TEMP\p8-t4-crates-planrun-tui-src-run-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/run.rs b/crates/planrun-tui/src/run.rs
index 9051732..3659be9 100644
--- a/crates/planrun-tui/src/run.rs
+++ b/crates/planrun-tui/src/run.rs
@@ -1,7 +1,9 @@
 //! The plan view in Run mode (docs/tui-design.md §6.C, decisions D84, D90): the same layout as
 //! Inspect, filled from the live runner. The navigator's states, durations, outcome tags and
 //! change-state chips come from the journal's records; the console from `Ui::output` and
-//! `Ui::status`, shown as prose and never parsed. A question opens the dock over the console.
+//! `Ui::status`, shown as prose and never parsed. The console groups by task, shows each event
+//! as a glyph and its text, and hides the times until `t` (D98). A question opens the dock over
+//! the console.
 
 use std::collections::{BTreeMap, BTreeSet};
 use std::path::PathBuf;
@@ -55,31 +57,6 @@ pub enum Label {
 }
 
 impl Label {
-    fn word(self) -> &'static str {
-        match self {
-            Label::Task => "TASK",
-            Label::Pre => "PRE",
-            Label::File => "FILE",
-            Label::Run => "RUN",
-            Label::Out => "out",
-            Label::Err => "err",
-            Label::Verify => "VERIFY",
-            Label::Commit => "COMMIT",
-            Label::Event => "EVENT",
-        }
-    }
-
-    fn style(self) -> Style {
-        match self {
-            Label::Task => bold(Token::Fg),
-            Label::Run => bold(Token::Act),
-            Label::Out => fg(Token::Fg3),
-            Label::Err => fg(Token::Warn),
-            Label::Verify | Label::Commit => bold(Token::Fg2),
-            Label::Pre | Label::File | Label::Event => fg(Token::Fg2),
-        }
-    }
-
     /// Whether filter `n` (1 all, 2 events, 3 output, 4 verify, 5 warnings) shows it.
     fn shown(self, filter: u8, warning: bool) -> bool {
         match filter {
@@ -97,12 +74,18 @@ impl Label {
 pub struct Line {
     /// Milliseconds since the run started.
     pub at: u64,
-    /// Its label.
+    /// Its label: what the filters select.
     pub label: Label,
+    /// The glyph an event shows, and its colour (D98); unused for a task, a command and output.
+    pub glyph: (Glyph, Token),
+    /// An identifier shown in meta before the text (a commit's hash), or empty.
+    pub id: String,
     /// Its text.
     pub text: String,
     /// A warning (a mismatch, a failure).
     pub warning: bool,
+    /// The task a separator stands for.
+    pub task: Option<usize>,
 }
 
 /// How far the run is.
@@ -160,6 +143,8 @@ pub struct Run {
     pub filter: u8,
     /// Following the console's end.
     pub follow: bool,
+    /// The console shows each line's time (`t`, D98); for the session only.
+    pub times: bool,
     /// The console's first line when not following.
     pub scroll: usize,
     /// The navigator.
@@ -227,6 +212,7 @@ impl Run {
             console: Vec::new(),
             filter: 1,
             follow: true,
+            times: false,
             scroll: 0,
             tree: Tree::default(),
             dock: None,
@@ -260,11 +246,31 @@ impl Run {
     }
 
     fn log(&mut self, now: u64, label: Label, text: String, warning: bool) {
+        let glyph = if warning {
+            (Glyph::Warning, Token::Warn)
+        } else {
+            (Glyph::Dot, Token::Fg3)
+        };
+        self.event(now, label, glyph, String::new(), text, warning);
+    }
+
+    fn event(
+        &mut self,
+        now: u64,
+        label: Label,
+        glyph: (Glyph, Token),
+        id: String,
+        text: String,
+        warning: bool,
+    ) {
         self.console.push(Line {
             at: now.saturating_sub(self.started),
             label,
+            glyph,
+            id,
             text,
             warning,
+            task: None,
         });
     }
 
@@ -283,7 +289,12 @@ impl Run {
             ),
             Err(e) => (e.clone(), true),
         };
-        self.log(now, Label::Event, text, warning);
+        let glyph = if warning {
+            (Glyph::Failed, Token::Err)
+        } else {
+            (Glyph::Done, Token::Ok)
+        };
+        self.event(now, Label::Event, glyph, String::new(), text, warning);
         self.phase = Phase::Ended(result);
         self.dock = None;
     }
@@ -341,16 +352,28 @@ impl Run {
                 self.tasks_started.insert(t);
                 self.current = Some(t);
                 let title = self.plan().text(&self.plan().tasks[t].title).to_owned();
-                self.log(now, Label::Task, format!("{task} {title}"), false);
+                self.event(
+                    now,
+                    Label::Task,
+                    (Glyph::Dot, Token::Fg3),
+                    task.clone(),
+                    title,
+                    false,
+                );
+                if let Some(line) = self.console.last_mut() {
+                    line.task = Some(t);
+                }
                 self.file = 0;
                 self.on_disk.clear();
                 self.changes = self.files(t);
                 return self.refresh();
             }
             Record::StepPrepared { at, .. } => {
-                self.log(
+                self.event(
                     now,
                     Label::File,
+                    (Glyph::Patch, Token::Fg2),
+                    String::new(),
                     format!("step {} prepared", at.step),
                     false,
                 );
@@ -361,24 +384,28 @@ impl Run {
                 if let Some(p) = self.place(at) {
                     self.written.insert(p);
                 }
-                let what = if matches!(record, Record::StepWritten { .. }) {
-                    "written"
+                let (what, glyph) = if matches!(record, Record::StepWritten { .. }) {
+                    ("written", (Glyph::Patch, Token::Fg2))
                 } else {
-                    "found done"
+                    ("found done", (Glyph::Done, Token::Ok))
                 };
                 let paths = self.group_paths(at);
-                self.log(
+                self.event(
                     now,
                     Label::File,
+                    glyph,
+                    String::new(),
                     format!("step {what} {} {paths}", Glyphs::unicode().get(Glyph::Dot)),
                     false,
                 );
                 return self.refresh();
             }
             Record::StepFailed { error, .. } => {
-                self.log(
+                self.event(
                     now,
                     Label::File,
+                    (Glyph::Failed, Token::Err),
+                    String::new(),
                     format!("step failed, rolled back: {error}"),
                     true,
                 );
@@ -426,22 +453,26 @@ impl Run {
                         .as_deref()
                         .map_or("", |c| &c[..c.len().min(7)])
                         .to_owned();
-                    self.log(
+                    let glyph = if warning {
+                        verdict(*outcome)
+                    } else {
+                        (Glyph::Commit, Token::Ok)
+                    };
+                    self.event(
                         now,
                         Label::Commit,
-                        format!("{hash} {}", outcome_word(*outcome)),
+                        glyph,
+                        hash,
+                        outcome_word(*outcome).to_owned(),
                         warning,
                     );
                 } else {
-                    let glyph = if warning { Glyph::Failed } else { Glyph::Done };
-                    self.log(
+                    self.event(
                         now,
                         Label::Verify,
-                        format!(
-                            "{} {} {status}",
-                            Glyphs::unicode().get(glyph),
-                            outcome_word(*outcome)
-                        ),
+                        verdict(*outcome),
+                        String::new(),
+                        format!("{} {status}", outcome_word(*outcome)),
                         warning,
                     );
                 }
@@ -770,6 +801,7 @@ impl Run {
                 self.follow = true;
             }
             Key::Char(c @ '1'..='5') => self.filter = c as u8 - b'0',
+            Key::Char('t') => self.times = !self.times,
             _ => return self.panel_key(key),
         }
         true
@@ -912,12 +944,46 @@ impl Run {
         vec![
             ("f".into(), "follow".into()),
             ("1–5".into(), "filter".into()),
+            ("t".into(), "times".into()),
             ("tab".into(), "next panel".into()),
             ("ctrl+c".into(), "interrupt…".into()),
         ]
     }
 }
 
+/// The glyph of a script's or a commit's verdict in the console (D98).
+fn verdict(outcome: Outcome) -> (Glyph, Token) {
+    match outcome {
+        Outcome::Passed
+        | Outcome::Confirmed
+        | Outcome::Acknowledged
+        | Outcome::Present
+        | Outcome::Kept => (Glyph::Done, Token::Ok),
+        Outcome::Accepted => (Glyph::Warning, Token::Warn),
+        Outcome::SkippedPolicy | Outcome::SkippedUser => (Glyph::Skipped, Token::Fg3),
+        Outcome::Failed | Outcome::Refused | Outcome::Missing => (Glyph::Failed, Token::Err),
+    }
+}
+
+/// How a task's separator ends: `✓` and its hash once it ended, `✕ stopped` when the run
+/// stopped inside it, nothing while it runs.
+pub fn task_end(run: &Run, t: usize) -> Vec<(String, Token)> {
+    let g = Glyphs::unicode();
+    if let Some(head) = run.tasks_done.get(&t) {
+        let hash = head
+            .as_deref()
+            .map_or(String::new(), |c| c[..c.len().min(7)].to_owned());
+        return vec![
+            (g.get(Glyph::Done).to_owned(), Token::Ok),
+            (hash, Token::Meta),
+        ];
+    }
+    if run.current == Some(t) && matches!(run.phase, Phase::Ended(_)) {
+        return vec![(format!("{} stopped", g.get(Glyph::Failed)), Token::Err)];
+    }
+    Vec::new()
+}
+
 fn outcome_word(outcome: Outcome) -> &'static str {
     match outcome {
         Outcome::Passed => "passed",
```

```powershell
git apply --whitespace=nowarn "$env:TEMP\p8-t4-crates-planrun-tui-src-run-rs.patch"
Remove-Item "$env:TEMP\p8-t4-crates-planrun-tui-src-run-rs.patch"
```

File `crates/planrun-tui/src/run/draw.rs` (exact diff; save the block as `$env:TEMP\p8-t4-crates-planrun-tui-src-run-draw-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/run/draw.rs b/crates/planrun-tui/src/run/draw.rs
index 1634f30..784d0dd 100644
--- a/crates/planrun-tui/src/run/draw.rs
+++ b/crates/planrun-tui/src/run/draw.rs
@@ -245,7 +245,7 @@ impl Run {
             "f follows".to_owned()
         };
         Pen::new(buf, area.x, area.y, area.right().saturating_sub(1), g)
-            .right(&follow, fg(Token::Fg3));
+            .right(&format!("t times    {follow}"), fg(Token::Fg3));
         let area = body(area);
         let lines = self.shown();
         let live = self.active() && self.dock.is_none();
@@ -259,21 +259,10 @@ impl Run {
         for (i, line) in lines[start..end].iter().enumerate() {
             let y = area.y + u16::try_from(i).unwrap_or(0);
             let mut pen = Pen::new(buf, area.x + 1, y, area.right(), g);
-            pen.text(&clock(line.at), fg(Token::Fg3));
-            if line.label == Label::Err {
-                pen.glyph(Glyph::Select, fg(Token::Warn));
-            } else {
-                pen.gap(1);
+            if self.times {
+                pen.text(&clock(line.at), fg(Token::Fg3)).gap(2);
             }
-            pen.cell(line.label.word(), 8, line.label.style());
-            let color = if line.warning {
-                Token::Warn
-            } else if line.label == Label::Run {
-                Token::Act
-            } else {
-                Token::Fg
-            };
-            pen.text(&line.text, fg(color));
+            self.draw_line(&mut pen, line, g);
         }
         if live {
             let y = area.y + u16::try_from(end - start).unwrap_or(0);
@@ -299,6 +288,51 @@ impl Run {
     }
 }
 
+impl Run {
+    /// One console line after its time (D98): a task's separator, a command, output under its
+    /// gutter, or an event's glyph and text.
+    fn draw_line(&self, pen: &mut Pen<'_>, line: &Line, g: Glyphs) {
+        let rule = g.get(Glyph::HRule);
+        match line.label {
+            Label::Task => {
+                pen.text(&rule.repeat(2), fg(Token::Rule)).gap(1);
+                pen.text(&line.id, bold(Token::Meta)).gap(1);
+                pen.text(&line.text, bold(Token::Fg)).gap(1);
+                let end = line.task.map(|t| task_end(self, t)).unwrap_or_default();
+                for (s, color) in &end {
+                    pen.text(s, fg(*color)).gap(1);
+                }
+                let n = pen.room();
+                pen.text(&rule.repeat(n), fg(Token::Rule));
+            }
+            Label::Run => {
+                pen.text(&line.text, fg(Token::Act));
+            }
+            Label::Out => {
+                pen.glyph(Glyph::VRule, fg(Token::Rule)).gap(1);
+                pen.text(&line.text, fg(Token::Fg));
+            }
+            Label::Err => {
+                pen.glyph(Glyph::Select, fg(Token::Warn)).gap(1);
+                pen.text(&line.text, fg(Token::Warn));
+            }
+            _ => {
+                let (glyph, color) = line.glyph;
+                pen.glyph(glyph, bold(color)).gap(1);
+                if !line.id.is_empty() {
+                    pen.text(&line.id, fg(Token::Meta)).gap(1);
+                }
+                let color = if line.warning {
+                    Token::Warn
+                } else {
+                    Token::Fg2
+                };
+                pen.text(&line.text, fg(color));
+            }
+        }
+    }
+}
+
 /// The Ctrl-C confirm (D91): planrun ends as an interrupt ends it; resume goes on.
 fn draw_end(buf: &mut Buffer, area: Rect, g: Glyphs) {
     let surface = Surface::Well;
```

```powershell
git apply --whitespace=nowarn "$env:TEMP\p8-t4-crates-planrun-tui-src-run-draw-rs.patch"
Remove-Item "$env:TEMP\p8-t4-crates-planrun-tui-src-run-draw-rs.patch"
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

**Step 2 — verify**

Targeted: the TUI's tests, with the console's new unit tests:

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; cargo test -p planrun-tui
```

Expected (exit code 0; summary lines):

```text
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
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
  git add -- crates/planrun-tui/src/app.rs crates/planrun-tui/src/help.rs crates/planrun-tui/src/run.rs crates/planrun-tui/src/run/draw.rs crates/planrun-tui/src/run_tests.rs
  $verified = [ordered]@{
      'crates/planrun-tui/src/app.rs' = '59ced46c15a5c47b74f84fef4a01061c422b7c65'
      'crates/planrun-tui/src/help.rs' = '06cd305f97927a96e8f9fb170855389e7170e473'
      'crates/planrun-tui/src/run.rs' = '3659be97f02ff4f2a30c862fc72eef1dd200973f'
      'crates/planrun-tui/src/run/draw.rs' = '784d0ddc61b2d6e42352530d6e4f79c2d3563c85'
      'crates/planrun-tui/src/run_tests.rs' = '7f4994b3f69df817062316780beb4c0c9b1ca3e0'
  }
  $differ = @($verified.Keys | Where-Object { (git rev-parse ":$_") -ne $verified[$_] })
  if ($differ.Count -eq 0) { git commit -m "P8-T4: the console grouped by task, with glyphs and t for times" }
  else { "staged files differ from the verified tree: $($differ -join ', ')" }
} else { "the gate failed (exit code $gate): fix the task before committing" }
git status --porcelain
```

Expected: the commit, then no output from `git status --porcelain`. A line naming files instead of the commit means those files differ from the verified tree.

### P8-T5: the dry run grouped by what needs you

**Goal:** D98's dry run. `inspect::draw::group` puts each action in a group (a failure in ERRORS, a dependency in WARNINGS, a policy skip in the summary, an ask, a typed yes or a wait in NEEDS YOU, a clean simulation in the summary, the rest as not simulated); error findings join ERRORS and warning findings WARNINGS. Each group is a section with rows of glyph, task id (meta), what (fg) and why (fg2; err for a Destructive typed yes and for errors), empty groups left out, then one summary line. The band's right side counts errors, clean simulations and warnings, zeros left out, instead of `exit 0`. The inspect snapshot changes; `inspect/draw_tests.rs` holds a table test of the groups and the band's counts.

**Files**

- Modify `crates/planrun-tui/src/inspect/draw.rs`
- Create `crates/planrun-tui/src/inspect/draw_tests.rs`
- Modify `crates/planrun-tui/tests/snapshots/inspect__inspect_shows_the_selected_patch_its_verdict_and_the_dry_run.snap`

Over 300 lines, so it comes as an exact diff: `crates/planrun-tui/src/inspect/draw.rs`.

**Step 1 — write the files**

File `crates/planrun-tui/src/inspect/draw.rs` (exact diff; save the block as `$env:TEMP\p8-t5-crates-planrun-tui-src-inspect-draw-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/inspect/draw.rs b/crates/planrun-tui/src/inspect/draw.rs
index c5b7447..db9d712 100644
--- a/crates/planrun-tui/src/inspect/draw.rs
+++ b/crates/planrun-tui/src/inspect/draw.rs
@@ -261,109 +261,149 @@ impl Inspect {
             Pen::new(buf, area.x + 2, area.y + 2, area.right(), g).text(&text, fg(Token::Fg2));
             return;
         };
-        let (exit, color) = if dry.has_errors() {
-            ("exit 1", Token::Err)
-        } else {
-            ("exit 0", Token::Ok)
-        };
-        Pen::new(buf, area.x, area.y, area.right().saturating_sub(1), g).right(exit, fg(color));
         let lines = self.dry_lines(dry, g);
+        let counts = band_counts(&lines, g);
+        let mut pen = Pen::new(buf, area.x, area.y, area.right().saturating_sub(1), g);
+        let w: usize = counts.iter().map(|(s, _)| crate::text::width(s)).sum();
+        pen.to(area
+            .right()
+            .saturating_sub(1 + u16::try_from(w).unwrap_or(0)));
+        for (s, color) in &counts {
+            pen.text(s, fg(*color));
+        }
+        let inner = crate::draw::body(area);
         for (i, line) in lines
             .iter()
             .skip(self.dry_top)
-            .take(usize::from(area.height.saturating_sub(2)))
+            .take(usize::from(inner.height))
             .enumerate()
         {
-            let y = area.y + 2 + u16::try_from(i).unwrap_or(0);
-            let mut pen = Pen::new(buf, area.x + 2, y, area.right().saturating_sub(1), g);
-            pen.glyph(line.glyph, bold(line.color)).gap(1);
-            pen.cell(&line.task, 7, fg(Token::Meta));
-            pen.cell(&line.place, 11, fg(Token::Fg3));
-            pen.text(&line.text, fg(line.text_color));
+            let y = inner.y + u16::try_from(i).unwrap_or(0);
+            match line {
+                DryLine::Section(title) => {
+                    crate::draw::section(buf, inner, y, title, &[], g);
+                }
+                DryLine::Row(row) => {
+                    let mut pen = Pen::new(buf, inner.x + 1, y, inner.right(), g);
+                    pen.glyph(row.glyph, bold(row.color)).gap(1);
+                    pen.cell(&row.task, 7, fg(Token::Meta));
+                    pen.cell(&row.what, 34, fg(Token::Fg)).gap(1);
+                    pen.text(&row.why, fg(row.why_color));
+                }
+                DryLine::Summary(summary) => {
+                    let mut pen = Pen::new(buf, inner.x + 1, y, inner.right(), g);
+                    for (i, (s, color)) in summary.parts(g).iter().enumerate() {
+                        if i > 0 {
+                            pen.text(&format!(" {} ", g.get(Glyph::Dot)), fg(Token::Fg3));
+                        }
+                        pen.text(s, fg(*color));
+                    }
+                }
+            }
         }
     }
 
+    /// DRY RUN's lines, grouped (D98): errors, what needs you, warnings, then one summary line
+    /// for what simulates cleanly, what is skipped and what is not simulated.
     fn dry_lines(&self, dry: &DryRun, g: Glyphs) -> Vec<DryLine> {
         let plan = self.plan();
-        let mut lines = Vec::new();
-        for f in &dry.start {
+        let mut groups: [Vec<DryRow>; 3] = [Vec::new(), Vec::new(), Vec::new()];
+        let (mut clean, mut skipped, mut other) = (0, 0, 0);
+        let finding = |task: String, f: &Finding| -> (usize, DryRow) {
             let (glyph, color) = finding_mark(f);
-            lines.push(DryLine {
+            let why_color = if f.is_error() { Token::Err } else { Token::Fg2 };
+            let at = if f.is_error() { 0 } else { 2 };
+            let row = DryRow {
                 glyph,
                 color,
-                task: String::new(),
-                place: f.code.to_owned(),
-                text: f.message.clone(),
-                text_color: Token::Fg2,
-            });
-        }
-        if dry.start.is_empty() {
-            lines.push(DryLine {
-                glyph: Glyph::Done,
-                color: Token::Ok,
-                task: String::new(),
-                place: "dirt".to_owned(),
-                text: "none in the paths the plan touches".to_owned(),
-                text_color: Token::Fg2,
-            });
+                task,
+                what: f.code.to_owned(),
+                why: f.message.clone(),
+                why_color,
+            };
+            (at, row)
+        };
+        for f in &dry.start {
+            let (at, row) = finding(String::new(), f);
+            groups[at].push(row);
         }
         for report in &dry.tasks {
             let task = &plan.tasks[report.task];
             for f in &report.manifest {
-                let (glyph, color) = finding_mark(f);
-                lines.push(DryLine {
-                    glyph,
-                    color,
-                    task: task.id.raw.to_string(),
-                    place: "manifest".to_owned(),
-                    text: f.message.clone(),
-                    text_color: color,
-                });
+                let (at, row) = finding(task.id.raw.to_string(), f);
+                groups[at].push(row);
             }
             for r in &report.actions {
                 if matches!(r.action.kind, ActionKind::Note { .. }) {
                     continue;
                 }
                 let step = &task.steps[r.step];
-                let number = step
-                    .number
-                    .map_or_else(|| g.get(Glyph::Dot).to_owned(), |n| n.to_string());
                 let a = step
                     .actions
                     .iter()
                     .position(|x| x.span == r.action.span)
                     .unwrap_or(0);
                 let decision = self.decision(report.task, r.step, a);
-                let (glyph, color) = if matches!(decision, Decision::Skip(_)) {
-                    (Glyph::Skipped, Token::Fg3)
-                } else {
-                    self.status(report.task, r.step, a)
+                let at = match group(&r.outcome, decision) {
+                    Group::Errors => 0,
+                    Group::NeedsYou => 1,
+                    Group::Warnings => 2,
+                    Group::Clean => {
+                        clean += 1;
+                        continue;
+                    }
+                    Group::Skipped => {
+                        skipped += 1;
+                        continue;
+                    }
+                    Group::Other => {
+                        other += 1;
+                        continue;
+                    }
                 };
-                let glyph = if matches!(r.action.kind, ActionKind::Manual { .. }) {
-                    Glyph::Manual
-                } else {
-                    glyph
+                let (glyph, color) = match (at, &r.action.kind) {
+                    (0, _) => (Glyph::Failed, Token::Err),
+                    (2, _) => (Glyph::Warning, Token::Warn),
+                    (_, ActionKind::Manual { .. }) => (Glyph::Manual, Token::Warn),
+                    _ => (Glyph::Waiting, Token::Warn),
                 };
-                let color = if glyph == Glyph::Manual {
-                    Token::Warn
-                } else {
-                    color
+                let (why, why_color) = dry_text(&r.outcome, decision);
+                let why_color = match (at, decision) {
+                    (0, _) | (_, Decision::TypedYes) => Token::Err,
+                    _ if why_color == Token::Err => Token::Err,
+                    _ => Token::Fg2,
                 };
-                let (what, text_color) = dry_text(&r.outcome, decision);
-                lines.push(DryLine {
+                groups[at].push(DryRow {
                     glyph,
                     color,
                     task: task.id.raw.to_string(),
-                    place: format!("step {number}"),
-                    text: format!(
-                        "{} {}  {what}",
+                    what: format!(
+                        "{} {}",
                         g.get(tree::kind_glyph(&r.action)),
-                        crate::text::fit(&tree::label(plan, &r.action), 28, g.get(Glyph::Ellipsis))
+                        tree::label(plan, &r.action)
                     ),
-                    text_color,
+                    why,
+                    why_color,
                 });
             }
         }
+        let mut lines = Vec::new();
+        for (title, rows) in ["ERRORS", "NEEDS YOU", "WARNINGS"].into_iter().zip(groups) {
+            if rows.is_empty() {
+                continue;
+            }
+            lines.push(DryLine::Section(title));
+            lines.extend(rows.into_iter().map(DryLine::Row));
+        }
+        let summary = Summary {
+            clean,
+            skipped,
+            other,
+            no_dirt: dry.start.is_empty(),
+        };
+        if !summary.parts(g).is_empty() {
+            lines.push(DryLine::Summary(summary));
+        }
         lines
     }
 
@@ -427,13 +467,120 @@ impl Inspect {
     }
 }
 
-struct DryLine {
+/// One line of DRY RUN.
+#[derive(Debug, Clone, PartialEq, Eq)]
+enum DryLine {
+    /// A group's title.
+    Section(&'static str),
+    /// An action or a finding.
+    Row(DryRow),
+    /// The one line for the rest.
+    Summary(Summary),
+}
+
+/// What the summary line counts.
+#[derive(Debug, Clone, PartialEq, Eq)]
+struct Summary {
+    clean: usize,
+    skipped: usize,
+    other: usize,
+    no_dirt: bool,
+}
+
+impl Summary {
+    /// Its parts, zeros left out.
+    fn parts(&self, g: Glyphs) -> Vec<(String, Token)> {
+        let mut parts = Vec::new();
+        if self.clean > 0 {
+            let s = format!("{} {} simulate cleanly", g.get(Glyph::Done), self.clean);
+            parts.push((s, Token::Ok));
+        }
+        if self.skipped > 0 {
+            let s = format!("{} {} skipped", g.get(Glyph::Skipped), self.skipped);
+            parts.push((s, Token::Fg3));
+        }
+        if self.other > 0 {
+            parts.push((format!("{} not simulated", self.other), Token::Fg3));
+        }
+        if self.no_dirt {
+            parts.push(("no dirt in the plan's paths".to_owned(), Token::Fg2));
+        }
+        parts
+    }
+}
+
+/// A row of a group: glyph, task id, what, why.
+#[derive(Debug, Clone, PartialEq, Eq)]
+struct DryRow {
     glyph: Glyph,
     color: Token,
     task: String,
-    place: String,
-    text: String,
-    text_color: Token,
+    what: String,
+    why: String,
+    why_color: Token,
+}
+
+/// Where an action goes in DRY RUN (D98).
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+enum Group {
+    /// It would fail.
+    Errors,
+    /// It would ask, need a typed yes, or wait.
+    NeedsYou,
+    /// Its result depends on something that did not run.
+    Warnings,
+    /// It simulates cleanly and runs on its own.
+    Clean,
+    /// The policy skips it.
+    Skipped,
+    /// Not simulated, and nothing to decide: a `Generated` check, a script under `auto`.
+    Other,
+}
+
+/// The group of an action with `outcome` under `decision`.
+fn group(outcome: &Outcome, decision: Decision) -> Group {
+    match (outcome, decision) {
+        (Outcome::Failed(_), _) => Group::Errors,
+        (Outcome::Depends(_), _) => Group::Warnings,
+        (_, Decision::Skip(_)) => Group::Skipped,
+        (Outcome::WouldAsk(_) | Outcome::Waits, _) => Group::NeedsYou,
+        (_, Decision::Ask(_) | Decision::AskUnscoped | Decision::TypedYes | Decision::Wait) => {
+            Group::NeedsYou
+        }
+        (Outcome::Ok(_), _) => Group::Clean,
+        _ => Group::Other,
+    }
+}
+
+/// The band's counts: `✕ n · ✓ n · ! n` (errors, clean simulations, warnings), zeros left out.
+fn band_counts(lines: &[DryLine], g: Glyphs) -> Vec<(String, Token)> {
+    let mut group = "";
+    let (mut errors, mut warnings) = (0, 0);
+    let mut clean = 0;
+    for line in lines {
+        match line {
+            DryLine::Section(title) => group = title,
+            DryLine::Row(_) if group == "ERRORS" => errors += 1,
+            DryLine::Row(_) if group == "WARNINGS" => warnings += 1,
+            DryLine::Row(_) => {}
+            DryLine::Summary(summary) => clean = summary.clean,
+        }
+    }
+    let mut out = Vec::new();
+    for (n, glyph, color) in [
+        (errors, Glyph::Failed, Token::Err),
+        (clean, Glyph::Done, Token::Ok),
+        (warnings, Glyph::Warning, Token::Warn),
+    ] {
+        if n == 0 {
+            continue;
+        }
+        if !out.is_empty() {
+            out.push((format!(" {} ", g.get(Glyph::Dot)), Token::Fg3));
+        }
+        out.push((format!("{} {n}", g.get(glyph)), color));
+    }
+    out
 }
 
 fn verdict(pen: &mut Pen<'_>, outcome: &Outcome, _g: Glyphs) {
@@ -482,3 +629,7 @@ fn verdict(pen: &mut Pen<'_>, outcome: &Outcome, _g: Glyphs) {
         }
     }
 }
+
+#[cfg(test)]
+#[path = "draw_tests.rs"]
+mod tests;
```

```powershell
git apply --whitespace=nowarn "$env:TEMP\p8-t5-crates-planrun-tui-src-inspect-draw-rs.patch"
Remove-Item "$env:TEMP\p8-t5-crates-planrun-tui-src-inspect-draw-rs.patch"
```

File `crates/planrun-tui/src/inspect/draw_tests.rs` (full contents):

```rust
//! DRY RUN's groups and the band's counts (D98).

use planrun_exec::handler::Effect;
use planrun_exec::policy::Skip;

use super::*;

fn err() -> Finding {
    Finding::error("patch-context", None, None, "the context does not match")
}

fn dep() -> Finding {
    Finding::warning("depends", None, None, "a script writes it first")
}

#[rustfmt::skip]
#[test]
fn each_outcome_and_decision_has_its_group() {
    let rows: [(Outcome, Decision, Group); 12] = [
        (Outcome::Failed(err()),         Decision::Auto,                        Group::Errors),
        (Outcome::Failed(err()),         Decision::Ask(PolicyClass::Modify),    Group::Errors),
        (Outcome::Depends(dep()),        Decision::Auto,                        Group::Warnings),
        (Outcome::Ok(Effect::Create),    Decision::Auto,                        Group::Clean),
        (Outcome::Ok(Effect::Create),    Decision::AskUnscoped,                 Group::NeedsYou),
        (Outcome::WouldAsk(Effect::Create), Decision::AskUnscoped,              Group::NeedsYou),
        (Outcome::NotRun,                Decision::Ask(PolicyClass::Build),     Group::NeedsYou),
        (Outcome::NotRun,                Decision::TypedYes,                    Group::NeedsYou),
        (Outcome::Waits,                 Decision::Wait,                        Group::NeedsYou),
        (Outcome::NotRun,                Decision::Skip(Skip::ExpectedFailure), Group::Skipped),
        (Outcome::NotRun,                Decision::Auto,                        Group::Other),
        (Outcome::NotChecked,            Decision::Auto,                        Group::Other),
    ];
    for (outcome, decision, want) in rows {
        assert_eq!(group(&outcome, decision), want, "{outcome:?} under {decision:?}");
    }
}

#[test]
fn the_band_counts_errors_clean_and_warnings_without_zeros() {
    let g = Glyphs::unicode();
    let row = DryRow {
        glyph: Glyph::Failed,
        color: Token::Err,
        task: String::new(),
        what: String::new(),
        why: String::new(),
        why_color: Token::Err,
    };
    let lines = vec![
        DryLine::Section("ERRORS"),
        DryLine::Row(row.clone()),
        DryLine::Section("NEEDS YOU"),
        DryLine::Row(row.clone()),
        DryLine::Section("WARNINGS"),
        DryLine::Row(row.clone()),
        DryLine::Row(row),
        DryLine::Summary(Summary {
            clean: 7,
            skipped: 1,
            other: 0,
            no_dirt: true,
        }),
    ];
    let text: String = band_counts(&lines, g).into_iter().map(|(s, _)| s).collect();
    assert_eq!(text, "✕ 1 · ✓ 7 · ! 2");
    let quiet = Summary {
        clean: 0,
        skipped: 0,
        other: 2,
        no_dirt: false,
    };
    let parts: Vec<String> = quiet.parts(g).into_iter().map(|(s, _)| s).collect();
    assert_eq!(parts, ["2 not simulated"]);
    assert!(band_counts(&[DryLine::Summary(quiet)], g).is_empty());
}
```

File `crates/planrun-tui/tests/snapshots/inspect__inspect_shows_the_selected_patch_its_verdict_and_the_dry_run.snap` (full contents):

```text
---
source: crates/planrun-tui/tests/inspect.rs
expression: screen(&mut core)
---
 0  PLANRUN  greeter › assay-style.md › P1-T1 › ± src/lib.rs                      INSPECT   policy default  dry run ✓ 4 ok
   0-0 fg/bg1, 1-7 fg/bg1 b, 8-9 fg/bg1, 10-16 fg2/bg1, 17-19 fg3/bg1, 20-33 fg2/bg1, 34-36 fg3/bg1, 37-41 fg2/bg1, 42-44 fg3/bg1, 45-56 fg/bg1 b, 57-77 fg/bg1, 78-86 meta/bg1 b, 87-95 fg3/bg1, 96-102 fg/bg1 b, 103-112 fg3/bg1, 113-114 ok/bg1, 115-118 fg2/bg1, 119-119 fg/bg1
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
30 
   0-35 fg/side, 36-36 fg/gut, 37-119 fg/well
31 
   0-35 fg/side, 36-36 fg/gut, 37-119 fg/well
32 
   0-35 fg/side, 36-36 fg/gut, 37-119 fg/well
33 
   0-35 fg/side, 36-36 fg/gut, 37-119 fg/well
34   R  run with this policy    shift+R  from this task    a  policy…    enter  fold    tab  panel    esc  plans
   0-0 fg/bg1, 1-3 fg/bg2 b, 4-24 fg2/bg1, 25-27 fg/bg1, 28-36 fg/bg2 b, 37-51 fg2/bg1, 52-54 fg/bg1, 55-57 fg/bg2 b, 58-65 fg2/bg1, 66-68 fg/bg1, 69-75 fg/bg2 b, 76-80 fg2/bg1, 81-83 fg/bg1, 84-88 fg/bg2 b, 89-94 fg2/bg1, 95-97 fg/bg1, 98-102 fg/bg2 b, 103-108 fg2/bg1, 109-119 fg/bg1
35   F1 Help   F2 Plans   F3 Plan   F4 History     target C:\src\greeter  ·  plans ./plans                   planrun 0.1.0
   0-0 fg/bg1, 1-9 fg3/bg1, 10-10 fg/bg1, 11-20 fg3/bg1, 21-21 fg/bg1, 22-30 act/bg2 b, 31-31 fg/bg1, 32-43 fg3/bg1, 44-47 fg/bg1, 48-54 fg3/bg1, 55-68 fg2/bg1, 69-79 fg3/bg1, 80-86 fg2/bg1, 87-105 fg/bg1, 106-118 fg3/bg1, 119-119 fg/bg1
```

**Step 2 — verify**

Targeted: the TUI's tests, with the dry run's table test:

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; cargo test -p planrun-tui
```

Expected (exit code 0; summary lines):

```text
test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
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
  git add -- crates/planrun-tui/src/inspect/draw.rs crates/planrun-tui/src/inspect/draw_tests.rs crates/planrun-tui/tests/snapshots/inspect__inspect_shows_the_selected_patch_its_verdict_and_the_dry_run.snap
  $verified = [ordered]@{
      'crates/planrun-tui/src/inspect/draw.rs' = 'db9d712fc33a6fded1e2e5e045e4b4fbeb94b386'
      'crates/planrun-tui/src/inspect/draw_tests.rs' = '1ae1a08c1a4057c3cc7340e2ecf4832ce7662696'
      'crates/planrun-tui/tests/snapshots/inspect__inspect_shows_the_selected_patch_its_verdict_and_the_dry_run.snap' = '2ea120abd88d1b9ce64fa9e766bba0c0c2cae77b'
  }
  $differ = @($verified.Keys | Where-Object { (git rev-parse ":$_") -ne $verified[$_] })
  if ($differ.Count -eq 0) { git commit -m "P8-T5: the dry run grouped by what needs you" }
  else { "staged files differ from the verified tree: $($differ -join ', ')" }
} else { "the gate failed (exit code $gate): fix the task before committing" }
git status --porcelain
```

Expected: the commit, then no output from `git status --porcelain`. A line naming files instead of the commit means those files differ from the verified tree.

### P8-T6: view tabs in the header, one footer row

**Goal:** D98's chrome. `chrome::header` takes the active view and draws the tabs `Plans  Plan  History` after PLANRUN (the active one act bold on bg2), then the crumbs. `chrome::footer` replaces `keys` and `nav`: one row at every size, the contextual keys as `key label` (key fg bold, label fg3), a key that does not fit whole left out, `? all keys` last and always shown, the update indicator bottom-right. `Nav::Help` goes (help is not a tab), and so do the footer's target and plans labels: the Plans band says `5 in ./plans`, and Plans' own `? help` key is gone. Every snapshot changes in its first and last row; the body gains the row the second footer line took. `chrome.rs` tests the footer's fitting.

**Files**

- Modify `crates/planrun-tui/src/app.rs`
- Modify `crates/planrun-tui/src/chrome.rs`
- Modify `crates/planrun-tui/src/plans.rs`
- Modify `crates/planrun-tui/tests/snapshots/inspect__inspect_shows_the_selected_patch_its_verdict_and_the_dry_run.snap`
- Modify `crates/planrun-tui/tests/snapshots/palette__the_palette_lists_the_registry_and_runs_the_chosen_command.snap`
- Modify `crates/planrun-tui/tests/snapshots/plans__the_plans_view_lists_every_file_with_its_check_and_run.snap`
- Modify `crates/planrun-tui/tests/snapshots/plans__without_a_directory_the_plans_view_lists_the_discovered_plans.snap`
- Modify `crates/planrun-tui/tests/snapshots/resume__a_crashed_run_shows_in_history_its_preview_reads_only_and_resume_completes_it.snap`

Over 300 lines, so they come as exact diffs: `crates/planrun-tui/src/app.rs`, `crates/planrun-tui/src/plans.rs`.

**Step 1 — write the files**

File `crates/planrun-tui/src/app.rs` (exact diff; save the block as `$env:TEMP\p8-t6-crates-planrun-tui-src-app-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/app.rs b/crates/planrun-tui/src/app.rs
index 59ced46..e84ca42 100644
--- a/crates/planrun-tui/src/app.rs
+++ b/crates/planrun-tui/src/app.rs
@@ -843,13 +843,7 @@ impl App {
             }
             return;
         }
-        let footer_rows = if area.height >= 30 { 2 } else { 1 };
-        let body = Rect::new(
-            area.x,
-            area.y + 1,
-            area.width,
-            area.height - 1 - footer_rows,
-        );
+        let body = Rect::new(area.x, area.y + 1, area.width, area.height - 2);
         let mut crumbs = vec![self.ctx.repo.clone()];
         let (keys, state) = match (self.view, &self.run, &self.inspect) {
             (View::Plan, Some(run), _) => {
@@ -883,7 +877,7 @@ impl App {
                 (self.plans.footer(), self.state())
             }
         };
-        chrome::header(buf, area, &crumbs, &state, self.g);
+        chrome::header(buf, area, self.nav(), &crumbs, &state, self.g);
         match (self.view, &self.run, &self.inspect) {
             (View::Plan, Some(run), _) => run.draw(buf, body, self.g),
             (View::Plan, None, Some(inspect)) => {
@@ -898,36 +892,27 @@ impl App {
             }
             _ => self.plans.draw(buf, body, &self.labels(), self.g),
         }
-        if footer_rows == 2 {
-            chrome::keys(buf, area, area.bottom() - 2, &keys, self.g);
-        }
-        let active = if matches!(self.overlay, Some(Overlay::Help)) {
-            Nav::Help
-        } else {
-            self.nav()
+        let palette = [
+            ("↑↓".to_owned(), "select".to_owned()),
+            ("enter".to_owned(), "run command".to_owned()),
+            ("esc".to_owned(), "close".to_owned()),
+        ];
+        let footer: &[(String, String)] = match &self.overlay {
+            Some(Overlay::Palette(_)) => &palette,
+            _ => &keys,
         };
-        chrome::nav(
+        chrome::footer(
             buf,
             area,
             area.bottom() - 1,
-            active,
-            &self.ctx,
+            footer,
+            &self.ctx.version,
             &self.update,
             self.g,
         );
         match &self.overlay {
             Some(Overlay::Help) => crate::help::draw(buf, body, &keys, self.g),
-            Some(Overlay::Palette(p)) => {
-                p.draw(buf, body, self.g);
-                let keys = [
-                    ("↑↓".to_owned(), "select".to_owned()),
-                    ("enter".to_owned(), "run command".to_owned()),
-                    ("esc".to_owned(), "close".to_owned()),
-                ];
-                if footer_rows == 2 {
-                    chrome::keys(buf, area, area.bottom() - 2, &keys, self.g);
-                }
-            }
+            Some(Overlay::Palette(p)) => p.draw(buf, body, self.g),
             None => {}
         }
     }
```

```powershell
git apply --whitespace=nowarn "$env:TEMP\p8-t6-crates-planrun-tui-src-app-rs.patch"
Remove-Item "$env:TEMP\p8-t6-crates-planrun-tui-src-app-rs.patch"
```

File `crates/planrun-tui/src/chrome.rs` (full contents):

```rust
//! The shell every view shares (docs/tui-design.md §3, D98): the header band with the view tabs,
//! the crumbs and the state on the right, and the footer: one row of contextual keys at every
//! size, `? all keys` last, with the update indicator pinned bottom-right.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

use crate::draw::{Pen, fill};
use crate::glyph::{Glyph, Glyphs};
use crate::jobs::UpdateState;
use crate::text;
use crate::theme::{Token, bold, fg, on};

/// The smallest terminal v1 lays out (§11): below it the TUI says so.
pub const MIN: (u16, u16) = (100, 30);

/// The views F2–F4 switch between: the header's tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    /// F2.
    Plans,
    /// F3.
    Plan,
    /// F4.
    History,
}

/// The header: ` PLANRUN  Plans  Plan  History  crumb › crumb › current` (the active tab in act
/// on bg2), and `right` ending one cell before the edge.
pub fn header(
    buf: &mut Buffer,
    area: Rect,
    active: Nav,
    crumbs: &[String],
    right: &[(String, Style)],
    g: Glyphs,
) {
    let row = Rect::new(area.x, area.y, area.width, 1);
    fill(buf, row, on(Token::Fg, Token::Bg1));
    let right_w: usize = right.iter().map(|(s, _)| text::width(s)).sum();
    let crumbs_end = area
        .right()
        .saturating_sub(u16::try_from(right_w).unwrap_or(u16::MAX) + 2);
    let mut pen = Pen::new(buf, area.x + 1, area.y, crumbs_end, g);
    pen.text("PLANRUN", bold(Token::Fg)).gap(2);
    for (nav, label) in [
        (Nav::Plans, "Plans"),
        (Nav::Plan, "Plan"),
        (Nav::History, "History"),
    ] {
        let style = if nav == active {
            bold(Token::Act).bg(Token::Bg2.color())
        } else {
            fg(Token::Fg3)
        };
        pen.text(&format!(" {label} "), style);
    }
    pen.gap(2);
    for (i, crumb) in crumbs.iter().enumerate() {
        if i > 0 {
            pen.text(&format!(" {} ", g.get(Glyph::Crumb)), fg(Token::Fg3));
        }
        let style = if i + 1 == crumbs.len() {
            bold(Token::Fg)
        } else {
            fg(Token::Fg2)
        };
        pen.text(crumb, style);
    }
    let start = area
        .right()
        .saturating_sub(u16::try_from(right_w).unwrap_or(0) + 1);
    let mut pen = Pen::new(buf, start, area.y, area.right().saturating_sub(1), g);
    for (s, style) in right {
        pen.text(s, *style);
    }
}

/// The footer on row `y`: the contextual keys as `key label` (the key fg bold, the label fg3,
/// three cells apart), `? all keys` last and always shown (a view's keys that do not fit whole
/// are left out), and
/// the update indicator, never green or red.
pub fn footer(
    buf: &mut Buffer,
    area: Rect,
    y: u16,
    keys: &[(String, String)],
    version: &str,
    update: &UpdateState,
    g: Glyphs,
) {
    let row = Rect::new(area.x, y, area.width, 1);
    fill(buf, row, on(Token::Fg, Token::Bg1));
    let (indicator, style) = indicator(update, version, g);
    let end = area
        .right()
        .saturating_sub(u16::try_from(text::width(&indicator)).unwrap_or(0) + 4);
    let all = ("?".to_owned(), "all keys".to_owned());
    let width = |(key, label): &(String, String)| text::width(key) + 1 + text::width(label);
    let mut room = usize::from(end.saturating_sub(area.x + 1)).saturating_sub(width(&all));
    let mut shown: Vec<&(String, String)> = Vec::new();
    for key in keys {
        let w = width(key) + 3;
        if w > room {
            break;
        }
        room -= w;
        shown.push(key);
    }
    shown.push(&all);
    let mut pen = Pen::new(buf, area.x + 1, y, end, g);
    for (i, (key, label)) in shown.into_iter().enumerate() {
        if i > 0 {
            pen.gap(3);
        }
        pen.text(key, bold(Token::Fg))
            .gap(1)
            .text(label, fg(Token::Fg3));
    }
    let mut pen = Pen::new(buf, end, y, area.right().saturating_sub(1), g);
    pen.right(&indicator, style);
}

fn indicator(update: &UpdateState, version: &str, g: Glyphs) -> (String, Style) {
    match update {
        UpdateState::Unchecked | UpdateState::Current => {
            (format!("planrun {version}"), on(Token::Fg3, Token::Bg1))
        }
        UpdateState::Available(v) => (
            format!("{} {v} available", g.get(Glyph::Up)),
            on(Token::Meta, Token::Bg1),
        ),
        UpdateState::Failed => ("update check failed".to_owned(), on(Token::Fg3, Token::Bg1)),
    }
}

/// The notice below 100 × 30 (§11): the run, if any, goes on underneath.
pub fn too_small(buf: &mut Buffer, area: Rect, g: Glyphs) {
    let lines = [
        "terminal too small".to_owned(),
        format!("needs {} {} {}", MIN.0, "×", MIN.1),
        format!("now {} {} {}", area.width, "×", area.height),
    ];
    let top = area.y + area.height / 2 - 1;
    for (i, line) in lines.iter().enumerate() {
        let w = u16::try_from(text::width(line)).unwrap_or(0);
        let x = area.x + area.width.saturating_sub(w) / 2;
        let style = if i == 0 {
            bold(Token::Fg)
        } else {
            on(Token::Fg3, Token::Bg0)
        };
        let mut pen = Pen::new(buf, x, top + u16::try_from(i).unwrap_or(0), area.right(), g);
        pen.text(line, style);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_footer_leaves_out_keys_that_do_not_fit_and_keeps_all_keys() {
        let area = Rect::new(0, 0, 60, 1);
        let mut buf = Buffer::empty(area);
        let keys: Vec<(String, String)> = [("enter", "inspect"), ("R", "run…"), ("tab", "panel")]
            .iter()
            .map(|(k, l)| ((*k).to_owned(), (*l).to_owned()))
            .collect();
        footer(
            &mut buf,
            area,
            0,
            &keys,
            "0.1.0",
            &UpdateState::Current,
            Glyphs::unicode(),
        );
        let row = crate::grid::grid(&buf);
        assert!(row.contains("enter inspect   R run…   ? all keys"), "{row}");
        assert!(!row.contains("tab"), "{row}");
        assert!(row.contains("planrun 0.1.0"), "{row}");
    }
}
```

File `crates/planrun-tui/src/plans.rs` (exact diff; save the block as `$env:TEMP\p8-t6-crates-planrun-tui-src-plans-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/plans.rs b/crates/planrun-tui/src/plans.rs
index 66a72ea..92bdffd 100644
--- a/crates/planrun-tui/src/plans.rs
+++ b/crates/planrun-tui/src/plans.rs
@@ -264,7 +264,6 @@ impl Plans {
             ("c".into(), "re-check".into()),
             ("/".into(), "filter".into()),
             ("ctrl+k".into(), "commands".into()),
-            ("?".into(), "help".into()),
         ]
     }
 
@@ -280,11 +279,7 @@ impl Plans {
 
     fn draw_table(&self, buf: &mut Buffer, area: Rect, labels: &Labels, g: Glyphs) {
         let count = self.entries.len();
-        let what = format!(
-            "{count} file{} in {}",
-            if count == 1 { "" } else { "s" },
-            labels.plans
-        );
+        let what = format!("{count} in {}", labels.plans);
         band(buf, area, Surface::Base, true, "PLANS", &what, g);
         let mut pen = Pen::new(buf, area.x, area.y, area.right().saturating_sub(1), g);
         match (&self.filter, self.editing) {
```

```powershell
git apply --whitespace=nowarn "$env:TEMP\p8-t6-crates-planrun-tui-src-plans-rs.patch"
Remove-Item "$env:TEMP\p8-t6-crates-planrun-tui-src-plans-rs.patch"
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
30 
   0-35 fg/side, 36-36 fg/gut, 37-119 fg/well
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

File `crates/planrun-tui/tests/snapshots/palette__the_palette_lists_the_registry_and_runs_the_chosen_command.snap` (full contents):

```text
---
source: crates/planrun-tui/tests/palette.rs
expression: screen(&mut core)
---
 0  PLANRUN   Plans  Plan  History   greeter › plans                                                                ○ idle
   0-0 fg/bg1, 1-7 fg/bg1 b, 8-9 fg/bg1, 10-16 act/bg2 b, 17-31 fg3/bg1, 32-33 fg/bg1, 34-40 fg2/bg1, 41-43 fg3/bg1, 44-48 fg/bg1 b, 49-112 fg/bg1, 113-114 fg3/bg1, 115-118 fg2/bg1, 119-119 fg/bg1
 1 ▎ PLANS  5 in ./plans                                          / filter    PLAN  README.md
   0-71 fg3/bg1, 72-72 fg3/gut, 73-119 fg3/bg1
 2 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
 3   PLAN                     FORMAT       TASKS CHECK       RUN             README.md · 17 lines · 12:34
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
 4 ▌ README.md
   0-14 fg3/bg2, 15-104 fg/bg2, 105-119 fg3/bg0
 5   assay-style.m  › insp ass▏                                                                    1 of 10  a plan · 12:34
   0-14 fg3/bg0, 15-16 fg/bg2, 17-17 act/bg2 b, 18-18 fg/bg2, 19-26 fg/bg2 b, 27-27 act/bg2, 28-95 fg/bg2, 96-102 fg3/bg2, 103-104 fg/bg2, 105-119 fg3/bg0
 6   before-after-──────────────────────────────────────────────────────────────────────────────────────────
   0-14 fg3/bg0, 15-104 rule/bg2, 105-119 fg3/bg0
 7   devready-styl  PLANS                                                                                   n (no detecti…
   0-14 fg3/bg0, 15-16 fg/bg2, 17-21 fg3/bg2 b, 22-104 fg/bg2, 105-119 fg3/bg0
 8   superpowers-s▌   Inspect assay-style.md                                                         enter
   0-14 fg3/bg0, 15-15 act/bg1, 16-18 fg/bg1, 19-22 act/bg1 b, 23-25 fg/bg1, 26-29 act/bg1 b, 30-97 fg/bg1, 98-102 fg3/bg1, 103-104 fg/bg1, 105-119 fg3/bg0
 9                                                                                                          ──── ○ not run
   0-14 fg3/bg0, 15-104 fg/bg2, 105-119 fg3/bg0
10                                                                                                          this plan
   0-14 fg3/bg0, 15-104 fg/bg2, 105-119 fg3/bg0
11 
   0-14 fg3/bg0, 15-104 fg/bg2, 105-119 fg3/bg0
12                                                                                                          ──────────────
   0-14 fg3/bg0, 15-104 fg/bg2, 105-119 fg3/bg0
13                                                                                                          ns right
   0-14 fg3/bg0, 15-104 fg/bg2, 105-119 fg3/bg0
14                                                                                                          dry run
   0-14 fg3/bg0, 15-104 fg/bg2, 105-119 fg3/bg0
15 
   0-14 fg3/bg0, 15-104 fg/bg2, 105-119 fg3/bg0
16 
   0-14 fg3/bg0, 15-104 fg/bg2, 105-119 fg3/bg0
17                  commands come from a registry; each view adds its own
   0-14 fg3/bg0, 15-16 fg/bg2, 17-69 fg3/bg2, 70-104 fg/bg2, 105-119 fg3/bg0
18 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
19 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
20 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
21 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
22 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
23 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
24 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
25 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
26 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
27 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
28 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
29 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
30 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
31  ──────────────────────────────────────────────────────────────────────
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
32   check ✓ valid  ! warnings  ✕ errors  ◌ checking  grey ✓ stale
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
33   background checks on start and on file change · c re-checks
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
34 
   0-71 fg3/bg0, 72-72 fg3/gut, 73-119 fg3/bg0
35  ↑↓ select   enter run command   esc close   ? all keys                                                   planrun 0.1.0
   0-0 fg/bg1, 1-2 fg/bg1 b, 3-3 fg/bg1, 4-9 fg3/bg1, 10-12 fg/bg1, 13-17 fg/bg1 b, 18-18 fg/bg1, 19-29 fg3/bg1, 30-32 fg/bg1, 33-35 fg/bg1 b, 36-36 fg/bg1, 37-41 fg3/bg1, 42-44 fg/bg1, 45-45 fg/bg1 b, 46-46 fg/bg1, 47-54 fg3/bg1, 55-105 fg/bg1, 106-118 fg3/bg1, 119-119 fg/bg1
```

File `crates/planrun-tui/tests/snapshots/plans__the_plans_view_lists_every_file_with_its_check_and_run.snap` (full contents):

```text
---
source: crates/planrun-tui/tests/plans.rs
expression: screen(&mut core)
---
 0  PLANRUN   Plans  Plan  History   greeter › plans                                                                ○ idle
   0-0 fg/bg1, 1-7 fg/bg1 b, 8-9 fg/bg1, 10-16 act/bg2 b, 17-31 fg3/bg1, 32-33 fg/bg1, 34-40 fg2/bg1, 41-43 fg3/bg1, 44-48 fg/bg1 b, 49-112 fg/bg1, 113-114 fg3/bg1, 115-118 fg2/bg1, 119-119 fg/bg1
 1 ▎ PLANS  5 in ./plans                                          / filter    PLAN  assay-style.md
   0-0 act/bg1, 1-1 fg/bg1, 2-6 act/bg1 b, 7-8 fg/bg1, 9-20 fg3/bg1, 21-62 fg/bg1, 63-70 fg3/bg1, 71-71 fg/bg1, 72-72 fg/gut, 73-74 fg/bg1, 75-78 fg2/bg1 b, 79-80 fg/bg1, 81-94 fg3/bg1, 95-119 fg/bg1
 2 
   72-72 fg/gut
 3   PLAN                     FORMAT       TASKS CHECK       RUN             Greeter Plan — Part 1: the greet module
   2-5 fg3/bg0 b, 27-32 fg3/bg0 b, 40-44 fg3/bg0 b, 46-50 fg3/bg0 b, 58-60 fg3/bg0 b, 72-72 fg/gut, 74-112 fg/bg0 b
 4   README.md                ─               ─  not a plan  ─               assay · 2 tasks · 8 steps · 12 actions
   27-27 fg2/bg0, 40-43 fg2/bg0, 46-55 fg2/bg0, 58-58 fg3/bg0, 72-72 fg/gut, 74-111 fg2/bg0
 5 ▌ assay-style.md           assay           2  ✓ valid     ○ not run       assay-style.md · 214 lines · 12:34
   0-0 act/bg2, 1-1 fg/bg2, 2-15 fg/bg2 b, 16-26 fg/bg2, 27-31 fg2/bg2, 32-39 fg/bg2, 40-43 fg2/bg2, 44-45 fg/bg2, 46-46 ok/bg2, 47-47 fg/bg2, 48-52 fg2/bg2, 53-57 fg/bg2, 58-58 fg3/bg2, 59-59 fg/bg2, 60-66 fg3/bg2, 67-71 fg/bg2, 72-72 fg/gut, 74-107 fg3/bg0
 6   before-after-style.md    before-after    4  ✓ valid     ○ not run
   27-38 fg2/bg0, 40-43 fg2/bg0, 46-46 ok/bg0, 48-52 fg2/bg0, 58-58 fg3/bg0, 60-66 fg3/bg0, 72-72 fg/gut
 7   devready-style.md        devready        5  ✓ 1 warn    ○ not run       OUTLINE ──────────────────────────── coverage
   27-34 fg2/bg0, 40-43 fg2/bg0, 46-46 ok/bg0, 48-53 warn/bg0, 58-58 fg3/bg0, 60-66 fg3/bg0, 72-72 fg/gut, 74-80 fg3/bg0 b, 82-109 rule/bg0, 111-118 fg3/bg0
 8   superpowers-style.md     superpowers     2  ✓ valid     ○ not run       P1-T1  the greet module      ██████████▪▒▒░░░
   27-37 fg2/bg0, 40-43 fg2/bg0, 46-46 ok/bg0, 48-52 fg2/bg0, 58-58 fg3/bg0, 60-66 fg3/bg0, 72-72 fg/gut, 74-78 meta/bg0, 103-112 fg2/bg0, 113-113 meta/bg0, 114-118 fg3/bg0
 9                                                                           P1-T2  re-export greeting, … █████████▪▒▒▒░░░
   72-72 fg/gut, 74-78 meta/bg0, 103-111 fg2/bg0, 112-112 meta/bg0, 113-118 fg3/bg0
10                                                                           █ action ▪ absorbed ▒ manifest ░ note █ manual
   72-72 fg/gut, 74-74 fg2/bg0, 75-82 fg3/bg0, 83-83 meta/bg0, 84-111 fg3/bg0, 112-112 warn/bg0, 113-119 fg3/bg0
11 
   72-72 fg/gut
12                                                                           CHECK ─────────────────────── ✓ valid · 12:34
   72-72 fg/gut, 74-78 fg3/bg0 b, 80-102 rule/bg0, 104-105 ok/bg0, 106-110 fg2/bg0, 111-118 fg3/bg0
13 
   72-72 fg/gut
14                                                                           STATUS ──────────────────────────── ○ not run
   72-72 fg/gut, 74-79 fg3/bg0 b, 81-108 rule/bg0, 110-111 fg3/bg0, 112-118 fg2/bg0
15                                                                           no journal in .git/planrun for this plan
   72-72 fg/gut, 74-113 fg2/bg0
16 
   72-72 fg/gut
17                                                                           PREFLIGHT ───────────────────────────────────
   72-72 fg/gut, 74-82 fg3/bg0 b, 84-118 rule/bg0
18                                                                           never a background check: it runs right
   72-72 fg/gut, 74-112 fg2/bg0
19                                                                           before each task, and in every dry run
   72-72 fg/gut, 74-111 fg2/bg0
20 
   72-72 fg/gut
21                                                                            enter  inspect with a dry run
   72-72 fg/gut, 74-80 fg/bg2 b, 81-103 fg2/bg0
22 
   72-72 fg/gut
23 
   72-72 fg/gut
24 
   72-72 fg/gut
25 
   72-72 fg/gut
26 
   72-72 fg/gut
27 
   72-72 fg/gut
28 
   72-72 fg/gut
29 
   72-72 fg/gut
30 
   72-72 fg/gut
31  ──────────────────────────────────────────────────────────────────────
   1-70 rule/bg0, 72-72 fg/gut
32   check ✓ valid  ! warnings  ✕ errors  ◌ checking  grey ✓ stale
   2-7 fg3/bg0, 8-8 ok/bg0, 9-16 fg3/bg0, 17-17 warn/bg0, 18-28 fg3/bg0, 29-29 err/bg0, 30-38 fg3/bg0, 39-39 fg2/bg0, 40-62 fg3/bg0, 72-72 fg/gut
33   background checks on start and on file change · c re-checks
   2-49 fg3/bg0, 50-50 fg2/bg0 b, 51-60 fg3/bg0, 72-72 fg/gut
34 
   72-72 fg/gut
35  enter inspect   R run…   c re-check   / filter   ctrl+k commands   ? all keys                            planrun 0.1.0
   0-0 fg/bg1, 1-5 fg/bg1 b, 6-6 fg/bg1, 7-13 fg3/bg1, 14-16 fg/bg1, 17-17 fg/bg1 b, 18-18 fg/bg1, 19-22 fg3/bg1, 23-25 fg/bg1, 26-26 fg/bg1 b, 27-27 fg/bg1, 28-35 fg3/bg1, 36-38 fg/bg1, 39-39 fg/bg1 b, 40-40 fg/bg1, 41-46 fg3/bg1, 47-49 fg/bg1, 50-55 fg/bg1 b, 56-56 fg/bg1, 57-64 fg3/bg1, 65-67 fg/bg1, 68-68 fg/bg1 b, 69-69 fg/bg1, 70-77 fg3/bg1, 78-105 fg/bg1, 106-118 fg3/bg1, 119-119 fg/bg1
```

File `crates/planrun-tui/tests/snapshots/plans__without_a_directory_the_plans_view_lists_the_discovered_plans.snap` (full contents):

```text
---
source: crates/planrun-tui/tests/plans.rs
expression: screen(&mut core)
---
 0  PLANRUN   Plans  Plan  History   greeter › plans                                                                ○ idle
   0-0 fg/bg1, 1-7 fg/bg1 b, 8-9 fg/bg1, 10-16 act/bg2 b, 17-31 fg3/bg1, 32-33 fg/bg1, 34-40 fg2/bg1, 41-43 fg3/bg1, 44-48 fg/bg1 b, 49-112 fg/bg1, 113-114 fg3/bg1, 115-118 fg2/bg1, 119-119 fg/bg1
 1 ▎ PLANS  3 in default globs                                    / filter    PLAN  2026-01-01-p1-greet.md
   0-0 act/bg1, 1-1 fg/bg1, 2-6 act/bg1 b, 7-8 fg/bg1, 9-26 fg3/bg1, 27-62 fg/bg1, 63-70 fg3/bg1, 71-71 fg/bg1, 72-72 fg/gut, 73-74 fg/bg1, 75-78 fg2/bg1 b, 79-80 fg/bg1, 81-102 fg3/bg1, 103-119 fg/bg1
 2 
   72-72 fg/gut
 3   PLAN                     FORMAT       TASKS CHECK       RUN             Greeter Plan — Part 1: the greet module
   2-5 fg3/bg0 b, 27-32 fg3/bg0 b, 40-44 fg3/bg0 b, 46-50 fg3/bg0 b, 58-60 fg3/bg0 b, 72-72 fg/gut, 74-112 fg/bg0 b
 4 ▌ 2026-01-01-p1-greet.md   assay           2  ✓ valid     ○ not run       assay · 2 tasks · 8 steps · 12 actions
   0-0 act/bg2, 1-1 fg/bg2, 2-23 fg/bg2 b, 24-26 fg/bg2, 27-31 fg2/bg2, 32-39 fg/bg2, 40-43 fg2/bg2, 44-45 fg/bg2, 46-46 ok/bg2, 47-47 fg/bg2, 48-52 fg2/bg2, 53-57 fg/bg2, 58-58 fg3/bg2, 59-59 fg/bg2, 60-66 fg3/bg2, 67-71 fg/bg2, 72-72 fg/gut, 74-111 fg2/bg0
 5   README.md                ─               ─  not a plan  ─               docs/plans/2026-01-01-p1-greet.md · 214 line…
   27-27 fg2/bg0, 40-43 fg2/bg0, 46-55 fg2/bg0, 58-58 fg3/bg0, 72-72 fg/gut, 74-118 fg3/bg0
 6   2026-01-02-tools.md      superpowers     2  ✓ valid     ○ not run
   27-37 fg2/bg0, 40-43 fg2/bg0, 46-46 ok/bg0, 48-52 fg2/bg0, 58-58 fg3/bg0, 60-66 fg3/bg0, 72-72 fg/gut
 7                                                                           OUTLINE ──────────────────────────── coverage
   72-72 fg/gut, 74-80 fg3/bg0 b, 82-109 rule/bg0, 111-118 fg3/bg0
 8                                                                           P1-T1  the greet module      ██████████▪▒▒░░░
   72-72 fg/gut, 74-78 meta/bg0, 103-112 fg2/bg0, 113-113 meta/bg0, 114-118 fg3/bg0
 9                                                                           P1-T2  re-export greeting, … █████████▪▒▒▒░░░
   72-72 fg/gut, 74-78 meta/bg0, 103-111 fg2/bg0, 112-112 meta/bg0, 113-118 fg3/bg0
10                                                                           █ action ▪ absorbed ▒ manifest ░ note █ manual
   72-72 fg/gut, 74-74 fg2/bg0, 75-82 fg3/bg0, 83-83 meta/bg0, 84-111 fg3/bg0, 112-112 warn/bg0, 113-119 fg3/bg0
11 
   72-72 fg/gut
12                                                                           CHECK ─────────────────────── ✓ valid · 12:34
   72-72 fg/gut, 74-78 fg3/bg0 b, 80-102 rule/bg0, 104-105 ok/bg0, 106-110 fg2/bg0, 111-118 fg3/bg0
13 
   72-72 fg/gut
14                                                                           STATUS ──────────────────────────── ○ not run
   72-72 fg/gut, 74-79 fg3/bg0 b, 81-108 rule/bg0, 110-111 fg3/bg0, 112-118 fg2/bg0
15                                                                           no journal in .git/planrun for this plan
   72-72 fg/gut, 74-113 fg2/bg0
16 
   72-72 fg/gut
17                                                                           PREFLIGHT ───────────────────────────────────
   72-72 fg/gut, 74-82 fg3/bg0 b, 84-118 rule/bg0
18                                                                           never a background check: it runs right
   72-72 fg/gut, 74-112 fg2/bg0
19                                                                           before each task, and in every dry run
   72-72 fg/gut, 74-111 fg2/bg0
20 
   72-72 fg/gut
21                                                                            enter  inspect with a dry run
   72-72 fg/gut, 74-80 fg/bg2 b, 81-103 fg2/bg0
22 
   72-72 fg/gut
23 
   72-72 fg/gut
24 
   72-72 fg/gut
25 
   72-72 fg/gut
26 
   72-72 fg/gut
27 
   72-72 fg/gut
28 
   72-72 fg/gut
29 
   72-72 fg/gut
30 
   72-72 fg/gut
31  ──────────────────────────────────────────────────────────────────────
   1-70 rule/bg0, 72-72 fg/gut
32   check ✓ valid  ! warnings  ✕ errors  ◌ checking  grey ✓ stale
   2-7 fg3/bg0, 8-8 ok/bg0, 9-16 fg3/bg0, 17-17 warn/bg0, 18-28 fg3/bg0, 29-29 err/bg0, 30-38 fg3/bg0, 39-39 fg2/bg0, 40-62 fg3/bg0, 72-72 fg/gut
33   background checks on start and on file change · c re-checks
   2-49 fg3/bg0, 50-50 fg2/bg0 b, 51-60 fg3/bg0, 72-72 fg/gut
34 
   72-72 fg/gut
35  enter inspect   R run…   c re-check   / filter   ctrl+k commands   ? all keys                            planrun 0.1.0
   0-0 fg/bg1, 1-5 fg/bg1 b, 6-6 fg/bg1, 7-13 fg3/bg1, 14-16 fg/bg1, 17-17 fg/bg1 b, 18-18 fg/bg1, 19-22 fg3/bg1, 23-25 fg/bg1, 26-26 fg/bg1 b, 27-27 fg/bg1, 28-35 fg3/bg1, 36-38 fg/bg1, 39-39 fg/bg1 b, 40-40 fg/bg1, 41-46 fg3/bg1, 47-49 fg/bg1, 50-55 fg/bg1 b, 56-56 fg/bg1, 57-64 fg3/bg1, 65-67 fg/bg1, 68-68 fg/bg1 b, 69-69 fg/bg1, 70-77 fg3/bg1, 78-105 fg/bg1, 106-118 fg3/bg1, 119-119 fg/bg1
```

File `crates/planrun-tui/tests/snapshots/resume__a_crashed_run_shows_in_history_its_preview_reads_only_and_resume_completes_it.snap` (full contents):

```text
---
source: crates/planrun-tui/tests/resume.rs
expression: text
---
 0  PLANRUN   Plans  Plan  History   greeter › history › assay-style.md › res…  READ-ONLY   nothing locked, run or written
   0-0 fg/bg1, 1-7 fg/bg1 b, 8-9 fg/bg1, 10-22 fg3/bg1, 23-31 act/bg2 b, 32-33 fg/bg1, 34-40 fg2/bg1, 41-43 fg3/bg1, 44-50 fg2/bg1, 51-53 fg3/bg1, 54-67 fg2/bg1, 68-70 fg3/bg1, 71-74 fg/bg1 b, 75-75 fg/bg1, 76-86 meta/bg1 b, 87-118 fg3/bg1, 119-119 fg/bg1
 1 
 2       RESUME PREVIEW  from the journal (analyse) and a read-only look at the disk, taken 12:34:56 UTC
   6-19 fg/bg0 b, 22-100 fg3/bg0
 3       Resume itself decides again when it runs; questions marked ◆ are asked in the dock when it reaches them.
   6-109 fg2/bg0
 4 
 5       JOURNAL AGAINST REPOSITORY ─────────────────────────────────────────────────────── ✓ nothing blocks a resume
   6-31 fg3/bg0 b, 33-87 rule/bg0, 89-90 ok/bg0, 91-113 fg2/bg0
 6       ✓ plan unchanged      fingerprint <plan7> matches the run record
   6-6 ok/bg0 b, 28-69 fg3/bg0
 7       ✓ no index.lock       git is not busy
   6-6 ok/bg0 b, 28-42 fg3/bg0
 8       ✓ no live run         no planrun holds .git/planrun/lock
   6-6 ok/bg0 b, 28-61 fg3/bg0
 9       ✓ HEAD as recorded    <head7>
   6-6 ok/bg0 b, 28-34 meta/bg0
10 
11       WHAT RESUME WILL DO ────────────────────────────────────────────────────────────────────────────────────────
   6-24 fg3/bg0 b, 26-113 rule/bg0
12       ◉ P1-T1 runs again from its start, in a new session
   6-6 act/bg0 b, 8-12 meta/bg0
13         ✓ step 1  src/greet.rs  src/lib.rs  on disk as planned → done, not written again
   8-8 ok/bg0 b, 10-17 fg2/bg0, 44-87 fg2/bg0
14         ◆ $ cargo test greet  was running when interrupted → asked again (run again or keep)
   8-8 warn/bg0 b, 30-91 fg2/bg0
15 
16       YOUR FILES ─────────────────────────────────────────────────────────────────────────────────────────────────
   6-15 fg3/bg0 b, 17-113 rule/bg0
17       · src/greet.rs untracked · left alone
   6-6 fg3/bg0 b, 8-42 fg3/bg0
18 
19 
20 
21 
22 
23 
24 
25 
26 
27 
28 
29 
30       ────────────────────────────────────────────────────────────────────────────────────────────────────────────
   6-113 rule/bg0
31        enter  start resume: takes the lock and checks everything again; questions come in the dock
   6-12 fg/bg2 b, 13-97 fg2/bg0
32 
33       This preview explains what resume (D14, D77) will find; it holds no answers and decides nothing.
   6-101 fg3/bg0
34 
35  enter start resume   g refresh preview   esc back   ? all keys                                           planrun 0.1.0
   0-0 fg/bg1, 1-5 fg/bg1 b, 6-6 fg/bg1, 7-18 fg3/bg1, 19-21 fg/bg1, 22-22 fg/bg1 b, 23-23 fg/bg1, 24-38 fg3/bg1, 39-41 fg/bg1, 42-44 fg/bg1 b, 45-45 fg/bg1, 46-49 fg3/bg1, 50-52 fg/bg1, 53-53 fg/bg1 b, 54-54 fg/bg1, 55-62 fg3/bg1, 63-105 fg/bg1, 106-118 fg3/bg1, 119-119 fg/bg1
```

**Step 2 — verify**

Targeted: the TUI's tests, with the footer's unit test:

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; cargo test -p planrun-tui
```

Expected (exit code 0; summary lines):

```text
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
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
  git add -- crates/planrun-tui/src/app.rs crates/planrun-tui/src/chrome.rs crates/planrun-tui/src/plans.rs crates/planrun-tui/tests/snapshots/inspect__inspect_shows_the_selected_patch_its_verdict_and_the_dry_run.snap crates/planrun-tui/tests/snapshots/palette__the_palette_lists_the_registry_and_runs_the_chosen_command.snap crates/planrun-tui/tests/snapshots/plans__the_plans_view_lists_every_file_with_its_check_and_run.snap crates/planrun-tui/tests/snapshots/plans__without_a_directory_the_plans_view_lists_the_discovered_plans.snap crates/planrun-tui/tests/snapshots/resume__a_crashed_run_shows_in_history_its_preview_reads_only_and_resume_completes_it.snap
  $verified = [ordered]@{
      'crates/planrun-tui/src/app.rs' = 'e84ca42c4f8812fedc014b860a0af1a0c90d0c46'
      'crates/planrun-tui/src/chrome.rs' = '75bbc3457a95e734f7965f1a5007f16c3b52bd12'
      'crates/planrun-tui/src/plans.rs' = '92bdffdabafcdc1dc3baadd3587edd277135dce8'
      'crates/planrun-tui/tests/snapshots/inspect__inspect_shows_the_selected_patch_its_verdict_and_the_dry_run.snap' = '0be43e4f999eb0f1b4621a8f7a3aeff72182b0ee'
      'crates/planrun-tui/tests/snapshots/palette__the_palette_lists_the_registry_and_runs_the_chosen_command.snap' = 'bd8c9caed98dfb71b380bc4be7f50366677101bd'
      'crates/planrun-tui/tests/snapshots/plans__the_plans_view_lists_every_file_with_its_check_and_run.snap' = '6ef4632a537fc4c9b4d7c1daec65176b12854941'
      'crates/planrun-tui/tests/snapshots/plans__without_a_directory_the_plans_view_lists_the_discovered_plans.snap' = 'f825291745686171b70f520f7842bd6886b5595a'
      'crates/planrun-tui/tests/snapshots/resume__a_crashed_run_shows_in_history_its_preview_reads_only_and_resume_completes_it.snap' = 'ed0ae10e97e69062e2c4193f775f35134f1cc032'
  }
  $differ = @($verified.Keys | Where-Object { (git rev-parse ":$_") -ne $verified[$_] })
  if ($differ.Count -eq 0) { git commit -m "P8-T6: view tabs in the header, one footer row" }
  else { "staged files differ from the verified tree: $($differ -join ', ')" }
} else { "the gate failed (exit code $gate): fix the task before committing" }
git status --porcelain
```

Expected: the commit, then no output from `git status --porcelain`. A line naming files instead of the commit means those files differ from the verified tree.

### P8-T7: docs: D98, tui-design, the check list, the roadmap

**Goal:** The docs in step with P8-T2 to P8-T6. D98 in docs/decisions.md, with amended-by lines in D84 and D89. docs/tui-design.md: the status line, D98 in §1, §2's console row, §3 (tabs, one footer row), §4 (the five tokens, surfaces, the pinned 256 indices), §5's tags, §6.A's band, §6.B/C (regions, navigator, dry run, console), §6.D's surface, §7's `t`, §8 and §11 (the polish phase is P9). The crate README's manual check list gains Surfaces and `t`. docs/architecture.md §7.1 names the `draw` children and the surfaces. docs/roadmap.md gains P8 and P9 (256 colour with `NO_COLOR` first, then the compact layout, the proportions, local time in History).

**Files**

- Modify `crates/planrun-tui/README.md`
- Modify `docs/architecture.md`
- Modify `docs/decisions.md`
- Modify `docs/roadmap.md`
- Modify `docs/tui-design.md`

Over 300 lines, so they come as exact diffs: `docs/architecture.md`, `docs/decisions.md`, `docs/tui-design.md`.

**Step 1 — write the files**

File `crates/planrun-tui/README.md` (full contents):

````markdown
# planrun-tui

The planrun TUI, `planrun tui [<plans-dir>]`: Plans, the plan view in Inspect and Run, the
decision dock, History, the resume preview, the command palette and help. The design is
`docs/tui-design.md`; its decisions are D84–D94 and D98 in `docs/decisions.md`; its parts are
described in `docs/architecture.md` §7.1.

## How it is tested (D93)

Everything a test can see runs in-process: `driver::Core` over ratatui's `TestBackend`, fed
scripted keys, with the real runner on a copy of the greeter fixture (`tests/support/fixture.rs`).
Snapshots are cell grids (`grid::grid`): each row's characters, then its style runs by token
name, so they read against the design canvas's artboards cell for cell.

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; cargo test -p planrun-tui
```

## Manual check list

What only a real terminal shows. Run it in Windows Terminal with Cascadia Mono, from a copy of
the greeter fixture or any repository with plans the default globs find (or pass a directory), after
`cargo build -p planrun-cli`. Each item is a manual step, checked by hand.

1. **Start and quit.** `planrun tui` shows Plans; `q` quits and the terminal is as it was
   (prompt, scrollback, cursor). `planrun tui | Out-Host` and `planrun tui < $null` refuse with
   exit code 2.
2. **Glyphs** (§5). Every status, kind and chrome glyph is one cell wide and none is a box or
   a question mark; look hardest at `⚑` (U+2691) and the spinner `◐◓◑◒` while a script runs.
   With `$env:PLANRUN_ASCII = '1'` every glyph is its ASCII fallback. A glyph that fails here is
   replaced by its fallback in the table (§5).
3. **Colours** (§4). The header, footer and the bands on bg0 are bg1; the selected row bg2 with
   `▌` in blue; green only on verified things, amber only where planrun waits for you.
4. **Surfaces** (D98). The navigator, the upper right and the console are three backgrounds you
   can tell apart, each band a step lighter than its surface; the gut column and the gut row
   between them read as gaps, darker than all three. The dock sits on the console's surface.
5. **Keys** (§7). F1–F4 (the header's tab follows), `tab`/`shift+tab`, `j`/`k`/arrows (they skip
   the blank row between tasks), `enter`, `esc`, `R` and `shift+R`, `a`, `c`, `/`, `ctrl+k`,
   `ctrl+p`, and `t` in a run (the console's times appear and go). A held arrow repeats; a held letter does not. In VS Code's
   terminal `ctrl+k` and `ctrl+p` reach the TUI only with
   `terminal.integrated.sendKeybindingsToShell` set (D94).
6. **A run.** `R` on a plan runs it; the navigator, CHANGES and the console follow the run; a
   question opens the dock over the console. A typed question takes the whole word and enter,
   and refuses a word it does not take.
7. **The `[o]` shell.** At a question that offers it, `o` leaves the screen and starts pwsh at
   the repository root; Ctrl-C in that shell reaches the shell (a running `ping -t` stops, the
   shell stays); `exit` comes back to the same question, the screen redrawn.
8. **Ctrl-C** (D91). During a run, Ctrl-C opens the END PLANRUN confirm; `n` keeps running; `y`
   restores the terminal and ends planrun mid-block, the session's processes gone (Task
   Manager); `planrun resume` (or History, F4) goes on from the journal.
9. **Resize.** Shrinking the window below 100 × 30 shows "terminal too small"; a question that
   opens then is shown alone and can be answered; growing it back restores the layout.
10. **A panic.** One on the render thread restores the terminal before Rust's report, and the
   shell prompt is usable after it. One on another thread (a background job, the runner)
   leaves the screen as it is and prints nothing over it: the job shows as failed, the run as
   ended with the panic's message (D94).
````

File `docs/architecture.md` (exact diff; save the block as `$env:TEMP\p8-t7-docs-architecture-md.patch`, outside the repository, then apply it):

```diff
diff --git a/docs/architecture.md b/docs/architecture.md
index 3e20c4f..8fd96ab 100644
--- a/docs/architecture.md
+++ b/docs/architecture.md
@@ -512,10 +512,12 @@ Its parts:
   (`run::Run`) is filled from those records alone, the console from `output` and `status`.
 - **Views:** Plans (`plans`), the plan view in Inspect (`inspect`, from the dry run and the
   assumed policy) and in Run (`run`), the dock (`dock`, one layout per `QuestionKind`), History
-  (`history`), the resume preview (`preview`), the palette (`palette`) and help (`help`). The
+  (`history`), the resume preview (`preview`), the palette (`palette`) and help (`help`). `run`,
+  `inspect` and `dock` keep their state in the module and their drawing in a `draw` child. The
   shared pieces: `theme` (the colour tokens), `glyph` (the glyphs and their ASCII fallbacks),
-  `draw` (the pen, chips, bands), `chrome` (header, footer, the size gate), `tree` (the
-  navigator), `diff` (unified diffs as rows) and `grid` (the cell grid as text, for snapshots).
+  `draw` (the pen, chips, surfaces and their bands, the gut gaps, D98), `chrome` (header with the
+  view tabs, footer, the size gate), `tree` (the navigator), `diff` (unified diffs as rows) and
+  `grid` (the cell grid as text, for snapshots).
 
 ## 8. Error reporting
 
```

```powershell
git apply --whitespace=nowarn "$env:TEMP\p8-t7-docs-architecture-md.patch"
Remove-Item "$env:TEMP\p8-t7-docs-architecture-md.patch"
```

File `docs/decisions.md` (exact diff; save the block as `$env:TEMP\p8-t7-docs-decisions-md.patch`, outside the repository, then apply it):

```diff
diff --git a/docs/decisions.md b/docs/decisions.md
index 4f615ac..ebeb40f 100644
--- a/docs/decisions.md
+++ b/docs/decisions.md
@@ -1270,6 +1270,8 @@ Amends D15. The design is docs/tui-design.md; D84–D92 are its decisions.
   class and policy column come from `DefaultClassifier::explain` and `Policy::decide`, both pure,
   called by the TUI.
 
+Amended by D98 (surfaces, the navigator's hierarchy, the console and the dry run grouped).
+
 ## D85 Questions open in a dock; the resume preview only shows
 
 Amends D15.
@@ -1341,7 +1343,8 @@ Amends D15.
   Terminal with Cascadia Mono; each has an ASCII fallback, and `PLANRUN_ASCII=1` switches to them
   all. No Nerd Font, no wide or emoji glyphs.
 
-Amended by D94 (v1 renders 24-bit colour without detecting it).
+Amended by D94 (v1 renders 24-bit colour without detecting it) and D98 (surfaces, five more
+tokens).
 
 ## D90 The runner stays synchronous, on a worker thread
 
@@ -1503,3 +1506,41 @@ Amends D94. Decided in the P7 brainstorm (docs/superpowers/specs/2026-11-28-disc
   it, and its detail says so. The list is made again at every two-second check with one
   `git ls-files`, so a new untracked plan appears without `c`: a process every two seconds is
   cheap next to a missed plan, and simpler than watching directories (D1).
+
+## D98 Surfaces instead of hairlines, a lighter chrome
+
+Amends D84 and D89. Decided on the design canvas ("Proposal: less wall-of-text") and in the P8
+review (docs/superpowers/specs/2026-11-28-p8-less-wall-of-text-design.md).
+
+- **Regions are surfaces.** Each fills its own background: the navigator `side`, the inspector
+  and the Plans and History panels `bg0`, the console, the dry run and the dock `well`. Their
+  title bands are `sideband`, `bg1` and `wellband`. The gaps between regions are one column or
+  one row of `gut`, where the hairlines were. Every panel keeps one padding column on each side
+  and a blank row under its band; focus stays `▎` and the title in act. The 256-colour indices
+  are pinned so that adjacent regions never share one: gut 232, well 233, bg0 234, side 235,
+  sideband 236, wellband 234, bg1 235. D89's colour rules are unchanged.
+- **The navigator's hierarchy** is weight and colour: a task's id in meta and its title in fg,
+  both bold; a step in fg2; an action in fg3, except the selected one (fg, bold) and the running
+  one (fg). A blank row separates tasks; it is drawn, never selected.
+- **Tags only where they add something.** No `auto`, `applied`, open `gate` or duration of a
+  finished action. Shown: Inspect's other policy tags (`ask`, `type yes`, `skip`, `waits`), the
+  running action's elapsed time, outcome words other than passed, a folded task's commit hash, a
+  task's Manual count (`⚑ n`), and `gate shut` (warn) on a pending commit once the journal shows
+  an outcome of its task that closes the gate (D75: failed, unconfirmed, skipped by you,
+  accepted, a missing `Generated` path). A Gate that ran in an ended session also closes it; the
+  tag does not show that, and the runner's question still asks.
+- **The console** groups by task: a separator `── P2-T2 <title> ───` replaces the TASK lines,
+  with `✓` and the hash, or `✕ stopped`, once the task ended. An event is a glyph and fg2 text
+  (`·` prose and preflight, `±` a step's files, `✓` a step found done, `⊙` a commit, a verdict's
+  `✓ ✕ ! ⊘`); a command is `$ …` in act; output sits under a `│` gutter, stderr under `▌` in
+  warn. The filters select the same kinds as before. Prose from `Ui::status` is still never
+  parsed, so it gets a fixed glyph.
+- **Times** are hidden; `t` shows and hides them (mm:ss since the run started, D94) for the
+  session. There is no configuration file to keep the choice in.
+- **The dry run** lists ERRORS, then NEEDS YOU (would ask, typed yes, waits), then WARNINGS
+  (depends, dirt and manifest warnings), then one line for what simulates cleanly, what is
+  skipped and what is not simulated. The band counts `✕ n · ✓ n · ! n`, zeros left out.
+- **Chrome.** The header holds the view tabs (Plans, Plan, History; F2–F4 still switch). The
+  footer is one row at every size: the contextual keys as `key label`, `? all keys` last and
+  always shown, the update indicator bottom-right. The plans directory moves to the Plans band
+  (`5 in ./plans`); the target is the header's first crumb.
```

```powershell
git apply --whitespace=nowarn "$env:TEMP\p8-t7-docs-decisions-md.patch"
Remove-Item "$env:TEMP\p8-t7-docs-decisions-md.patch"
```

File `docs/roadmap.md` (full contents):

```markdown
# Roadmap

Each phase gets its own plan in `docs/plans/` (conventions: [plans/README.md](plans/README.md)),
reviewed by Rens before it is executed. A phase is done when its acceptance list holds and
`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` are green.

The order puts the riskiest assumption first: that real plans can be parsed strictly, with full
accounting of every block.

## P0 — Starter package (done)

Workspace of four crates; the IR in `planrun-model` with its tests; the parse and exec extension
points as traits; the CLI argument surface; `formats/assay.toml`; the synthetic and invalid
corpus; the greeter fixture; these docs.

## P1 — Parse the assay format strictly (done)

The deliverable: `planrun check` and `planrun show` on assay plans, with precise diagnostics.

Suggested tasks (the plan may split or merge them):

1. **Source and document.** `source::load` (UTF-8, ≤ 64 MiB, BOM, CRLF/CR → LF, SHA-256 of the
   original bytes; adds `sha2`, D9). The document builder over pulldown-cmark's offset iterator:
   every `Block` variant, spans, list depth, `TextRef::Owned` for fences inside list items, and
   the `unclosed-fence` error. Unit tests on small strings, including a ```` ```` ```` fence that
   contains ```` ``` ```` fences, a fence inside a list item, CRLF input, and an empty fence body.
2. **Specs, registry, format selection, outline.** `Registry::add_spec` (deserialize, compile
   every regex, build recognizers through factories, reject unknown kinds and duplicate ids),
   `with_builtins` embedding `formats/assay.toml`, the generic `SpecFormat` (`detect`, `outline`:
   tasks after `tasks_after`, task ids and ordinals, phase, intro step, manifest, step ranges,
   `tasks_end_level`), selection with threshold and ties (`no-format`, `ambiguous-format`).
3. **Recognition.** The cursor loop with `No`/`Yes`/`Amend`/`Malformed` and the fallback; the
   kinds the assay spec uses: `file-block`, `ceremony`, `delete`, `generated`, `script`,
   `expected-block`, `expected-prose`. Patch parsing for `ApplyPatch` (target path from
   `diff --git`/`---`/`+++` agrees with the lead: `patch-path`; the `index` line → pre/post).
4. **Checks.** The rules `task-order` (with `duplicate-task-id`), `step-order`, `manifest`
   (`manifest-undeclared`, `manifest-untouched`, `manifest-write-mode`), `patch-shape`,
   `blob-chain`, `commit` (`commit-twice`, `commit-not-last`); the coverage report. The
   invalid-corpus test (`tests/corpus/invalid/README.md`), which also pins the codes of the
   outline and the recognizers (`bad-path`, `unknown-file-op`, `missing-block`, `patch-path`, …).
5. **CLI.** `planrun check` (diagnostics via `annotate-snippets`, coverage table, exit 0 / 1 on
   errors / 2 on usage) and `planrun show` (plan, task, task/step). An `insta` snapshot of the IR
   of `assay-style.md` and of `planrun check` output. The `#[ignore]`d local-corpus test.

Acceptance:

- `planrun check tests/corpus/synthetic/assay-style.md` exits 0; every block of every task is an
  action except the `**Goal:**` lines and prose (Notes); the absorbed ceremonies are listed as
  absorbed.
- Every `tests/corpus/invalid/*.md` yields exactly its pinned error code.
- The two local assay plans (`2026-11-05-s5-1-p1-routes-seam.md`,
  `2026-11-11-s5-1-p3c1-builder-core.md`) parse with zero errors. Expect to widen the `generated`
  pattern for "`Cargo.lock` changes: it is regenerated by cargo in the next step", and to see
  the P3c-1 plan's prose-heavy preamble as Notes.
- Every diagnostic shows file:line:col and the source line.

## P2 — The other three formats (done)

The decisions are D26–D40. Split in two plans on one schema (D40):

- **P2a (done).** The P1 outline fixes and `task-after-end` (D37); the spec schema (`required`,
  a marker that captures `change`, `siblings`, `ChangeKind::Generated`, `[checks]`,
  `[[step_marks]]`, `script` `leads`/`first_block`/intent `lead`); the kinds `run-line`,
  `before-after`, `manual-prose`; path resolution from the manifest (D32);
  `formats/superpowers.toml` and `before-after.toml` with IR snapshots of their synthetic plans.
  The superpowers and before-after local plans parse with zero errors. Plan:
  `docs/plans/2026-11-24-p2a-hand-written-formats.md`.
- **P2b (done).** First, pattern manifest entries: a range or glob item is one entry whose
  target is a `PathPattern` (D41, D42). Then the schema for hand-written DevReady plans: inline
  Files clauses (D43), a change per path (D44), Bare file names (D45), kept step labels (D46),
  `Expected:` with a list (D47), comment expectations that a sentence extends (D35, D48),
  numbered edit series (D49). Then `formats/devready.toml` with the `**Commit:**` Manual (D33),
  detection that outscores superpowers on both devready plans, the IR snapshot of its synthetic
  plan, and the Apply invariant in plan-grammar §5. All six local plans parse with zero errors.
  Plan: `docs/plans/2026-11-25-p2b-devready-format.md`.

Each plan lists the imperative Notes that remain in the real plans (D36). `expected-failure-step`
became step marks (D30); `preview-apply` became script intents by lead (D29).

## P3 — Workspace, git and dry-run (done)

`RepoPath` resolution with the symlink check; the per-task file cache; step transactions (D23);
line-ending policy (D10); pre-images in the git object database; the `git` wrapper (`apply
--check`/`apply` on stdin, `hash-object --path`, `status --porcelain`, `cat-file`); blob-id checks;
task preflight; `planrun run --dry-run` against a virtual tree. Integration tests on a temporary
copy of `tests/fixtures/greeter`: the dry run of `assay-style.md` passes; a fixture with
`src/lib.rs` edited fails preflight with the blob mismatch; a Create onto an existing file fails
before anything is written.

The decisions are D50–D59. Plan: `docs/plans/2026-11-25-p3-workspace-dry-run.md`. First the P2b
review items (series stems D59, `run-from`, negated failures, `write-mode-unknown` D58) and the
`RepoPath` hardening (D51); then the git wrapper, the workspace and its one writer, line endings
(D54), the virtual tree (D52), step transactions as prepare and commit (D53), preflight with
scope (D50) and the dry run (D55). The per-task file cache is the virtual tree: a task's paths are
read once, on first use.

## P4 — Shells, expectations, policy (done)

Persistent pwsh and bash sessions (D24) with the sentinel protocol: variables persist across
blocks, a `throw` ends the block and not the session, output streams. The expectation matcher
(summary-line subsequence with `…`, exit expectations, prose → confirmation, D11). The command
classifier (D13). Expected failures skipped by default (D12). Tests for each, with pwsh and bash
when present (skipped with a message when not).

The decisions are D60–D70. Plan: `docs/plans/2026-11-25-p4-shells-expectations-policy.md`. First
the decisions and the `unsafe` lints (D64); then the sessions (the protocol D60, how a block
ends D61, the environment D62, which shells D63, the process tree D64); the matcher (D66); the
classifier (D68) and the policy decisions (D67, D69); the classes in the dry run. The candidate
(a script working directory from a run lead) is deferred (D70). The P4 review items P5 must fix
first are in `docs/handovers/2026-11-25-p4-to-p5.md`.

## P5 — Runner, journal, resume, interactive CLI (done)

The runner state machine; the commit gate (D22); the JSONL journal (D18); resume with `DoneState`
(D14); `run`, `resume`, `status`; the line-prompt UI (D15) with view/diff/shell/skip/quit. End to
end: `planrun run tests/corpus/synthetic/assay-style.md --auto read,build,modify` on a fixture copy
produces the same two commits (same trees) as the fixture's history; killing the process mid-task
and resuming completes it without repeating a write.

The decisions are D71–D82. Plan: `docs/plans/2026-11-25-p5-runner-journal-resume.md`. First the
P4 review items for sessions (D71) and sed (D72); then the transaction hardening and the step's
state on disk (D78), the journal and the lock (D76, D77), the runner with the commit gate and the
checks around a commit (D73–D75, D79–D81), resume (D77), and the CLI with line prompts (D74).
The fixture has no history of its own: the acceptance test builds the two expected trees, and
drives the binary through the test-only `e2e` feature (D82), uninterrupted, killed at a
question, and ended at three seams. The synthetic plan writes `docs/modules.txt` with LF only,
and the greeter ignores `Cargo.lock`.

## P6 — Dogfood and polish

planrun runs its own later phase plans. Candidates, each its own decision: a ratatui UI, a
sidecar IR from planbuild.py, a non-interactive batch mode for CI. `.planrun/formats/` discovery
became P7.

- **P6a — release and update (done).** The CI gate on Windows and Linux, the release workflow on
  a `v*.*.*` tag, `scripts/install.ps1` and `install.sh` (a release, or `--from-source`), and
  `planrun update [--check]` (D83). Plan: `docs/plans/2026-11-26-p6a-release-update.md`; the
  first plan planrun executes on itself. Open items: `docs/handovers/2026-11-26-p5-to-p6.md`.
- **P6b — the TUI's prerequisites.** The TUI's design (`docs/tui-design.md`) and its decisions
  (D84–D92), then what it needs from planrun-exec (its §9): a journal with any number of
  observers, `shell::end_now`, typed effects in the dry-run report, the matcher's alignment,
  `QuestionKind`, and the read-only resume preview. The CLI's behaviour and the journal format do
  not change. Plan: `docs/plans/2026-11-26-p6b-tui-prerequisites.md`.
- **P6c — the TUI.** The `planrun-tui` crate and `planrun tui`: theme and glyphs, the shell, the
  background work, Plans, the plan view (Inspect, then Run through its `Ui` and a journal
  observer), the dock with every `QuestionKind`, History, the resume preview and the command
  palette (`docs/tui-design.md` §11). Its acceptance drives the TUI against the greeter fixture
  in-process, with the real runner (D93). Plan: `docs/plans/2026-11-27-p6c-tui.md`.

## P7 — Discovery

One `Discovery` in planrun-exec (D96) finds what the repository and the user's config directory
hold: format specs in `<user>/formats/` and `.planrun/formats/`, layered over the built-ins with
the source shown (D95); the plan globs of `.planrun/config.toml` or the defaults; and the plan
files they match, with one `git ls-files`. Plans can be named on the command line (D97),
`planrun list` lists them, and `planrun tui` without a directory shows them. Design:
`docs/superpowers/specs/2026-11-28-discovery-design.md`; plan:
`docs/plans/2026-11-28-p7-discovery.md`.

## P8 — Polish: less wall-of-text

The design canvas's proposal P-B (D98): regions as surfaces with gut gaps instead of hairlines,
the navigator's hierarchy and fewer tags, the console grouped by task with glyphs and `t` for
its times, the dry run grouped by what needs you, view tabs in the header and one footer row.
First the split of `run`, `inspect` and `dock` into state and drawing, with no visible change.
Design: `docs/superpowers/specs/2026-11-28-p8-less-wall-of-text-design.md`; plan:
`docs/plans/2026-11-28-p8-less-wall-of-text.md`.

## P9 — Polish: colour modes and layout

The rest of docs/tui-design.md §11, after P8: the 256-colour fallback with `NO_COLOR` and the
`COLORTERM`/`WT_SESSION` detection first (D89, D94; it touches every style, and the tokens' 256
indices are pinned already), then the compact layout below 100 × 30, adjustable proportions
(`<`/`>`, `+`/`-`) and local time in History (a time-zone crate needs a D9 line).
```

File `docs/tui-design.md` (exact diff; save the block as `$env:TEMP\p8-t7-docs-tui-design-md.patch`, outside the repository, then apply it):

````diff
diff --git a/docs/tui-design.md b/docs/tui-design.md
index 2280b41..cba6f1d 100644
--- a/docs/tui-design.md
+++ b/docs/tui-design.md
@@ -1,7 +1,8 @@
 # planrun TUI — Design
 
-Status: adopted (r4), built in P6c. Its decisions are D84–D94 in docs/decisions.md; the changes
-outside planrun-tui (§9) are P6b, the TUI itself P6c (docs/roadmap.md). Mockups: the "Planrun
+Status: adopted (r4), built in P6c; its look reworked in P8 (D98: surfaces, hierarchy, a lighter
+chrome). Its decisions are D84–D94 and D98 in docs/decisions.md; the changes outside planrun-tui
+(§9) are P6b, the TUI itself P6c (docs/roadmap.md). Mockups: the "Planrun
 TUI — Design" canvas (https://claude.ai/artifact/2nYJNnJv2YeMu6VpVxmbij). Every artboard is a
 real cell grid (120 × 36, or 80 × 24).
 
@@ -56,6 +57,12 @@ docs/decisions.md holds them as D84–D92, with what P6b settled.
   discovered plans); only key presses count, and one loop polls keys and drains the app's
   channel; times are UTC.
 
+- **D98 — Surfaces instead of hairlines, a lighter chrome** (amends D84, D89). Regions fill their
+  own surface with gut gaps between them (§4); the navigator's hierarchy is weight and colour,
+  and tags appear only where they add something (§5, §6.B/C); the console groups by task with
+  glyphs, its times behind `t`; the dry run lists what needs you first; the header holds the
+  view tabs, the footer is one row (§3).
+
 Not in v1: **pause**. Asking under `--auto` turns Auto into Ask, a decision change the UI may not
 make. If wanted, it is its own decision with runner support: a flag read before each action,
 journaled as the decision it produced.
@@ -66,7 +73,7 @@ journaled as the decision it produced.
 |---|---|---|
 | navigator states, durations, outcome tags, change-state chips (APPLIED from `step-written`, COMMITTED from the commit's HEAD), History | the journal: `Journal::observe` (journal.rs:374) sees every Record (task-start, step-prepared, step-written, action-start with decision and HEAD, action-end with outcome, status, errored, cwd, tail and HEAD, answer, gate-override, task-end, run-end) plus `Seam::Wrote` | the observer slot is single and the e2e seam (D82) uses it: make it a `Vec` or chain the two. The observer is built on the worker thread and captures a `Sender` (it is not `Send`) |
 | live console output | `Ui::output(OutLine)` (shell/mod.rs:63): `{ stream: Stdout\|Stderr, text, newline }`, exact order within a stream, arrival order across the two | none |
-| prose: task headers, notes, findings as text | `Ui::status(&str)`, shown as console `EVENT` lines | none; never parsed |
+| prose: task headers, notes, findings as text | `Ui::status(&str)`, shown as console events with a fixed glyph (D98) | none; never parsed |
 | question bodies | `Question.text` plus the `QuestionKind` payload (D86): the policy `Decision` with its `Classification` reasons, preflight `Finding`s, expectation detail | `QuestionKind` enum |
 | mismatch alignment (expected line ↔ output line) | `expect::check` | return the alignment; today `Mismatch::Line` (expect.rs:48) holds only the unmatched line |
 | Inspect: per-action verdicts | `dry_run` (preflight.rs:126) returns `DryRun { start: Vec<Finding>, tasks: Vec<TaskReport> }`, with a per-action `Outcome` (Ok / WouldAsk / Failed / Depends / NotRun / NotChecked / Waits / Shown) | type `Outcome::Ok` and `WouldAsk` (blob ids, the decision) instead of `String`; `planrun-cli/src/dry_run.rs` formats them as today |
@@ -91,28 +98,36 @@ Background checks never replace preflight.
 ## 3. Shell (every view)
 
 ```
-row 0      header band   PLANRUN  crumb › crumb › current           mode chip · state
+row 0      header band   PLANRUN  Plans  Plan  History  crumb › crumb › current   mode chip · state
 rows 1..   view body
-row h-2    footer 1      contextual keys as chips                   (only when h ≥ 30)
-row h-1    footer 2      F1 Help F2 Plans F3 Plan F4 History · target · plans     UPDATE
+row h-1    footer        key label   key label   …   ? all keys                    planrun 0.2.1
 ```
 
+- **Header tabs:** the active view in act bold on bg2, the others fg3. F2–F4 switch them; F1
+  opens help, which is not a tab.
 - **Header state:** `○ idle`, ` INSPECT  policy default`, ` RUN  ◉ executing`, `◆ waiting for you`,
   `✕ stopped`. Other runs: `· running in pid 4812` (fg2) when `lock::live` says a run is live
   (the pid from `lock.pid`, shown only), `· 1 interrupted run` (warn) only when no run is live
   and a journal has no run-end.
+- **Footer:** one row at every size. The contextual keys as `key label` (the key fg bold, the
+  label fg3, three cells apart), no chips; a key that does not fit whole is left out, and
+  `? all keys` is last and always shown.
 - **Update indicator:** pinned bottom-right. `planrun 0.1.0` (fg3) when up to date or unchecked,
   `↑ 0.2.0 available` (meta), `update check failed` (fg3). Never green or red.
-- Below 30 rows the footer is one line.
 
 ## 4. Tokens
 
 | token | hex | 256 | use |
 |---|---|---|---|
-| bg0 | #111820 | 234 | app background |
-| bg1 | #19232E | 235 | header, footer, panel titles, dock band |
+| bg0 | #111820 | 234 | app background; the inspector, Plans and History panels |
+| bg1 | #19232E | 235 | header, footer, the bands on bg0 |
 | bg2 | #263442 | 236 | selection, key chips, inputs, overlays |
-| rule | #2E3D4C | 237 | hairlines between panels |
+| side | #16202A | 235 | the navigator |
+| sideband | #1E2935 | 236 | the band on side |
+| well | #0C1117 | 233 | the console, the dry run, the dock |
+| wellband | #151D26 | 234 | the band on well |
+| gut | #080C10 | 232 | the gaps between regions |
+| rule | #2E3D4C | 237 | section rules, the console's task separators and output gutter |
 | border | #526579 | 60 | overlay frame |
 | fg | #D8E1E9 | 254 | primary text |
 | fg2 | #91A3B5 | 109 | secondary text |
@@ -125,6 +140,12 @@ row h-1    footer 2      F1 Help F2 Plans F3 Plan F4 History · target · plans
 | addbg | #1B3229 | 235 | diff addition row |
 | delbg | #3A2228 | 236 | diff deletion row |
 
+**Surfaces (D98).** Each region fills its own surface, its title band on the surface's band
+colour; the gaps between regions are one column or one row of gut, not hairlines. Every panel
+keeps one padding column on each side and a blank row under its band. The 256 indices are pinned
+so that adjacent regions never share one (gut 232, well 233, bg0 234, side 235, sideband 236);
+wellband shares 234 with bg0 across a gut row, bg1 shares 235 with side only through sideband.
+
 In 256-colour mode the diff rows lose their tint; the `+`/`-` sign colours carry the meaning.
 Mode: truecolor when `COLORTERM` is `truecolor`/`24bit` or `WT_SESSION` is set; otherwise 256;
 `NO_COLOR` means monochrome (bold for focus, reverse for selection). Colour rules: green only
@@ -155,8 +176,11 @@ list in the crate README covers rendering in Windows Terminal with Cascadia Mono
 table, and the whole set has one switch (`PLANRUN_ASCII=1`) for terminals that render badly.
 
 Change-state chips: `PLANNED` (fg2), `APPLIED` (act), `COMMITTED` (ok, with the hash in meta).
-Policy tags in Inspect: `auto`, `ask`, `type yes`, `skip`, `waits`, `gate`. In Run the tag
-becomes the outcome (duration, `applied`, hash, `mismatch`).
+Tags appear only where they add something (D98). Inspect: `ask`, `type yes`, `skip`, `waits`
+(no `auto`, no open gate), and a task's Manual count `⚑ n`. Run: the running action's elapsed
+time, `waiting` or `yes?`, an outcome word other than passed (`accepted`, `skipped by you`, …),
+a folded task's commit hash, a pending task's `⚑ n`, and `gate shut` (warn) on a pending commit
+once its task holds an outcome that closes the gate (D75); no `applied`, no durations.
 
 ## 6. Views
 
@@ -166,22 +190,36 @@ A table of plan files, `PLAN · FORMAT · TASKS · CHECK · RUN`, with check and
 columns. The selected plan's detail shows the outline with a 16-cell coverage strip per task
 (action, absorbed, manifest, note, manual; a non-zero manual count is always at least one cell),
 the CHECK diagnostics, the journal STATUS, and a PREFLIGHT line saying it is not a background
-check. Keys: `enter` Inspect, `R` opens Inspect and runs from there (a run is always preceded
-by a visible dry run and policy), `c` re-check, `/` filter.
+check. The band says how many plans there are and where (`5 in ./plans`). Keys: `enter`
+Inspect, `R` opens Inspect and runs from there (a run is always preceded by a visible dry run
+and policy), `c` re-check, `/` filter.
 
 ### B/C. Plan view (F3)
 
+- **Regions:** the navigator on side, the upper right on bg0, the lower right on well, a gut
+  column and a gut row between them (§4).
 - **Navigator** (36 columns): Task → Step → Action. Completed tasks fold to one line with their
   hash. A row is status glyph, kind glyph, label, tag; the selected row has a bg2 background and
-  a `▌`.
+  a `▌`. A task's id is meta bold and its title fg bold, a step fg2, an action fg3 (the selected
+  one fg bold, the running one fg); the status glyph keeps its colour. A blank row separates
+  tasks; the keys never land on it.
 - **Upper right.** Inspect: ACTION (kind, path, class and reasons, the policy decision under the
   assumed policy, the dry-run verdict, the plan source line, the planned diff). Run: CHANGES (tabs
   of the task's files with `+n −m`, `ctrl+p`, then the diff with its change-state chip). Diffs are
   unified; split (`s`) only at 160 columns or more. No syntax highlighting in v1.
-- **Lower right.** Inspect: DRY RUN, marked "advisory · preflight decides at run time". Run:
-  CONSOLE with columns `time · label · text`. Labels: `TASK`, `PRE`, `FILE`, `RUN`, `out`, `err`
-  (warn, with a gutter mark), `VERIFY`, `COMMIT`, `EVENT` (status prose). Filters 1–5;
-  `⇣ following` until you scroll; `f` resumes.
+- **Lower right.** Inspect: DRY RUN, marked "advisory · preflight decides at run time", in
+  groups: ERRORS (`✕`, err), NEEDS YOU (would ask, typed yes, waits), WARNINGS (depends, dirt,
+  manifest warnings), then one summary line for what simulates cleanly, what is skipped and
+  what is not simulated. A row is glyph, task id (meta), what (fg), why (fg2; err for a
+  Destructive typed yes and for errors). The band counts `✕ n · ✓ n · ! n`, zeros left out.
+  Run: CONSOLE, grouped by task: a separator `── P2-T2 <title> ───` with `✓` and the hash, or
+  `✕ stopped`, once the task ended. An event is a glyph coloured by status and fg2 text (`·`
+  prose and preflight, `±` a step's files, `✓` a step found done, `⊙` a commit with its hash,
+  a verdict's `✓ ✕ ! ⊘`); a command is `$ …` in act; stdout sits under a `│` gutter in rule,
+  stderr under `▌` in warn. Times (mm:ss since the run started) are hidden until `t`, for the
+  session. Filters 1–5 select the same kinds (events, output, verdicts, warnings);
+  `⇣ following` until you scroll; `f` resumes. The band shows `t times` beside the follow
+  state.
 - **Policy in Inspect:** `a` changes the assumed policy (auto classes, expected failures). The
   tags are computed again from `Policy::decide`; the dry run is not run again, since it takes no
   policy. `R` uses the assumed policy, once the dry run is there; `shift+R` runs from the
@@ -190,8 +228,8 @@ by a visible dry run and policy), `c` re-check, `/` filter.
 
 ### D. Decision dock
 
-It covers the console's region. It has an amber band (`▐`, title, and on the right the task, step
-and shell), the body, and the answers. The answers come from `Question.choices`; when
+It covers the console's region, on well with its band on wellband (D98). It has an amber band
+(`▐`, title, and on the right the task, step and shell), the body, and the answers. The answers come from `Question.choices`; when
 `Question.typed` is set there is an input field and the choice words are listed beside it.
 Footer and header switch to the dock. `tab` moves focus into the tree and inspector to look
 around before answering.
@@ -259,7 +297,7 @@ Focus: `tab` / `shift+tab`. The focused panel's band shows `▎` and a title in
 | key | action |
 |---|---|
 | F1 / ? | help / contextual help |
-| F2 F3 F4 | Plans · Plan · History |
+| F2 F3 F4 | Plans · Plan · History (the header's tabs) |
 | ↑↓ j k · ←→ h l | move · fold and unfold |
 | enter | open / inspect |
 | esc | back (in a dock: nothing; answers are explicit) |
@@ -268,7 +306,7 @@ Focus: `tab` / `shift+tab`. The focused panel's band shows `▎` and a title in
 | c | re-check plan |
 | o | open shell (round trip, §2) |
 | ctrl+c | end planrun after a confirm in the dock (D91) |
-| f · 1–5 · s | follow · console filter · split diff |
+| f · 1–5 · t · s | follow · console filter · console times · split diff |
 | ctrl+k · ctrl+p | commands · go to file or action |
 | q | back; quits only from Plans with no run active |
 
@@ -280,7 +318,7 @@ Typed questions take the whole word and `enter`; a single key never answers them
 |---|---|
 | ≥ 160 × 40 | as at 120 × 36; split diff allowed |
 | 100–159 × ≥ 30 | three panels |
-| < 100 or < 30 rows | one pane at a time (`1 plan · 2 changes · 3 console`); the navigator becomes a task strip; one footer line; a dock takes the whole pane |
+| < 100 or < 30 rows | one pane at a time (`1 plan · 2 changes · 3 console`); the navigator becomes a task strip; a dock takes the whole pane |
 | < 60 × 16 | "terminal too small"; the run continues |
 
 ## 9. Changes outside planrun-tui
@@ -306,7 +344,8 @@ All in planrun-exec, all small, none of them changes a decision:
 **In v1:** the shell, Plans, the plan view in both modes, the dock with every `QuestionKind`,
 History, the resume preview, and the command palette (`ctrl+k`, `ctrl+p`).
 
-**Deferred to a polish phase**, each designed here already:
+**Deferred to a polish phase** (P9, after P8's D98; 256 colour first, since it touches every
+style), each designed here already:
 
 - the compact layout below 100 × 30. In v1, below 100 × 30 the TUI shows "terminal too small,
   needs 100 × 30" and the run continues underneath. A dock that opens while it is too small is
````

```powershell
git apply --whitespace=nowarn "$env:TEMP\p8-t7-docs-tui-design-md.patch"
Remove-Item "$env:TEMP\p8-t7-docs-tui-design-md.patch"
```

**Step 2 — verify**

Targeted: the TUI's tests (docs only; nothing compiled changes):

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; cargo test -p planrun-tui
```

Expected (exit code 0; summary lines):

```text
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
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
  git add -- crates/planrun-tui/README.md docs/architecture.md docs/decisions.md docs/roadmap.md docs/tui-design.md
  $verified = [ordered]@{
      'crates/planrun-tui/README.md' = '538021a06cce042b3e3fea0312815afae3657a56'
      'docs/architecture.md' = '8fd96abc062ffae55caa40d0e44ca6a031394ac9'
      'docs/decisions.md' = 'ebeb40ff3193f4dd94cec2e8e65cb705047d414c'
      'docs/roadmap.md' = 'c8b06e81ef0c8a68e0a3f894fa9b1f4280cdfc7d'
      'docs/tui-design.md' = 'cba6f1d376547354a0e5953800b1ec3320932dd9'
  }
  $differ = @($verified.Keys | Where-Object { (git rev-parse ":$_") -ne $verified[$_] })
  if ($differ.Count -eq 0) { git commit -m "P8-T7: docs: D98, tui-design, the check list, the roadmap" }
  else { "staged files differ from the verified tree: $($differ -join ', ')" }
} else { "the gate failed (exit code $gate): fix the task before committing" }
git status --porcelain
```

Expected: the commit, then no output from `git status --porcelain`. A line naming files instead of the commit means those files differ from the verified tree.

## After execution

Each step is a manual step for Rens; none is run by planrun.

1. By hand: run the manual check list in `crates/planrun-tui/README.md` in Windows Terminal with Cascadia Mono, items 3 (colours), 4 (surfaces: the navigator, the upper right and the console tell apart, the gut reads as gaps) and 5 (keys, `t` in a run) above all, on a copy of the greeter fixture or this repository.
2. By hand: run a plan in `planrun tui` and check the console against D98: a separator per task that ends in `✓` and the hash, glyphs instead of labels, `$` commands in blue, output under `│`, stderr under `▌`, and `t` showing and hiding the times.
3. Claude writes the P8→P9 handover (CLAUDE.md, "When a phase is done"), with every open item of `docs/handovers/2026-11-28-p7-to-p8.md` except the split of inspect.rs, run.rs and dock.rs (its item 3; `app.rs` and `plans.rs` stay candidates), its items 5 to 9 as P9's scope, and this plan's stated decisions 5 and 11.
