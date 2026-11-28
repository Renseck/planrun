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
