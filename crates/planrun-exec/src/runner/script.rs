//! One script or commit: its decision and prompt (D69, D74), the questions before its block
//! (the session notice, a working directory outside the repository; D81), the run, the
//! matcher's verdict and what each verdict asks (D66, D75), and the commit's own checks.

use planrun_model::{Action, Script, ScriptIntent};

use super::gate::Attempt;
use super::resume::{Again, again};
use super::sessions::{NotRun, name};
use super::task::TaskRun;
use super::{Answer, Flow, Result, RunError, Runner, Typed, canonical, describe};
use crate::expect::{self, Aligned, Confirm, Mismatch, Reason, Verdict};
use crate::journal::{Outcome, PathBlob, Record};
use crate::policy::{Decision, DefaultClassifier, PolicyClass, Skip};
use crate::shell::{RunStatus, ScriptRun};
use crate::ui::{Choice, Position, Question, QuestionKind, RUN_SKIP_OR_QUIT};

/// What the matcher, and for a commit HEAD, concluded.
enum Judged {
    Pass,
    /// Why it asks, and the lines that say so.
    Confirm(Confirm, Vec<String>),
    /// What does not hold: the matcher's mismatches, the expected lines against the output,
    /// and for a commit why it does not count as made; `dead` when the session ended, timed
    /// out or broke.
    Mismatch {
        mismatches: Vec<Mismatch>,
        aligned: Vec<Aligned>,
        commit: Option<String>,
        dead: bool,
    },
}

/// How many output lines the journal keeps.
const TAIL: usize = 20;

impl Runner<'_> {
    /// Runs the script (or commit) at `pos` per its decision.
    pub(crate) fn script(
        &mut self,
        run: &mut TaskRun,
        pos: Position,
        action: &Action,
        script: &Script,
        commit: bool,
    ) -> Result<Flow> {
        let plan = self.plan;
        let task = &plan.tasks[pos.task];
        let classifier = self.classifier_for(script);
        let decision = self
            .config
            .policy
            .decide(task, action, &plan.source, &classifier);
        let line = self.line(action);
        match self.replayed(pos, action, script, commit)? {
            Replayed::Again => {}
            Replayed::Keep => {
                return self.skipped(run, pos, action, script, decision, Outcome::Kept);
            }
            Replayed::Done => return Ok(Flow::Go),
            Replayed::Stop(why) => return Ok(Flow::Stop(why)),
        }
        if let Decision::Skip(Skip::ExpectedFailure) = decision {
            self.ui.status(&format!(
                "  L{line:<5} {}: skipped: expected failure (D67)",
                describe(action)
            ));
            return self.skipped(run, pos, action, script, decision, Outcome::SkippedPolicy);
        }
        match self.permission(pos, action, script, decision, &classifier)? {
            Permit::Run => {}
            Permit::Skip => {
                return self.skipped(run, pos, action, script, decision, Outcome::SkippedUser);
            }
            Permit::Stop(why) => return Ok(Flow::Stop(why)),
        }
        loop {
            if let Flow::Stop(why) = self.before_block(script, pos)? {
                return Ok(Flow::Stop(why));
            }
            let head = self.head()?;
            let expect = if commit {
                self.commit_expect(task)?
            } else {
                Vec::new()
            };
            let body = plan.source.resolve(&script.body);
            self.append(Record::ActionStart {
                at: self.at(pos),
                kind: if commit { "commit" } else { "script" }.to_owned(),
                decision: format!("{decision:?}"),
                head: head.clone(),
                expect: expect.clone(),
                repo: lowered_by(&classifier, script, body),
            })?;
            self.ui
                .status(&format!("  L{line:<5} {}: running", describe(action)));
            let ran = self.block(script)?;
            let before = head.commit.as_deref();
            let judged = self.judge(script, &ran, commit, before, &expect)?;
            let outcome = match self.verdict(pos, script, &ran, judged)? {
                Resolved::Outcome(outcome) => outcome,
                Resolved::Retry => {
                    self.ended(pos, Outcome::Failed, &ran)?;
                    continue;
                }
                Resolved::Stop(why) => {
                    self.ended(pos, Outcome::Failed, &ran)?;
                    return Ok(Flow::Stop(why));
                }
            };
            self.ended(pos, outcome, &ran)?;
            let attempt = Attempt {
                line,
                outcome,
                gate: script.intent == ScriptIntent::Gate,
                shell: script.shell,
                generation: self.sessions.generation(script.shell),
            };
            run.gate.record((pos.step, pos.action), attempt);
            if commit {
                self.commit_outside(task, before)?;
            }
            return Ok(Flow::Go);
        }
    }

    /// What resume does with a script that ran, or was running, before the interruption
    /// (D77): a made Commit is done; one that was running asks whatever its class; one that
    /// ended runs again, Modify and Destructive ones asking first.
    fn replayed(
        &mut self,
        pos: Position,
        action: &Action,
        script: &Script,
        commit: bool,
    ) -> Result<Replayed> {
        let line = self.line(action);
        if commit && self.commit_made(pos.task, (pos.step, pos.action)) {
            self.ui.status(&format!(
                "  L{line:<5} {}: made before the interruption",
                describe(action)
            ));
            return Ok(Replayed::Done);
        }
        let Some(past) = self.take_past(pos.task, (pos.step, pos.action)) else {
            return Ok(Replayed::Again);
        };
        let body = self.plan.source.resolve(&script.body);
        let class = self
            .classifier_for(script)
            .explain(script.shell, body)
            .class;
        let running = match again(&past, commit, class) {
            Again::Done => {
                self.ui.status(&format!(
                    "  L{line:<5} {}: made before the interruption",
                    describe(action)
                ));
                return Ok(Replayed::Done);
            }
            Again::Keep => return Ok(Replayed::Keep),
            Again::Runs { announce } => {
                if announce {
                    self.ui.status(&format!(
                        "  L{line:<5} {}: ran before the interruption; it runs again",
                        describe(action)
                    ));
                }
                return Ok(Replayed::Again);
            }
            Again::Asks { running } => running,
        };
        let why = if running {
            "was running when planrun was interrupted; it may have done part of its work"
        } else {
            "ran before the interruption"
        };
        let question = Question {
            kind: QuestionKind::Again { running },
            at: Some(pos),
            text: vec![
                format!("L{line} {} {why}", describe(action)),
                "retry runs it again (its decision applies); keep leaves its result as it is"
                    .to_owned(),
            ],
            choices: vec![
                Choice::Retry,
                Choice::Keep,
                Choice::View,
                Choice::Diff,
                Choice::Shell,
                Choice::Quit,
            ],
            typed: None,
        };
        Ok(match self.ask(question)? {
            Answer::Choice(Choice::Retry) => Replayed::Again,
            Answer::Choice(Choice::Keep) => Replayed::Keep,
            Answer::Stop(why) => Replayed::Stop(why),
            _ => Replayed::Stop("quit".to_owned()),
        })
    }

    /// A skipped script, journaled as started and ended, and recorded for the gate.
    fn skipped(
        &mut self,
        run: &mut TaskRun,
        pos: Position,
        action: &Action,
        script: &Script,
        decision: Decision,
        outcome: Outcome,
    ) -> Result<Flow> {
        let head = self.head()?;
        self.append(Record::ActionStart {
            at: self.at(pos),
            kind: "script".to_owned(),
            decision: format!("{decision:?}"),
            head: head.clone(),
            expect: Vec::new(),
            repo: Vec::new(),
        })?;
        self.append(Record::ActionEnd {
            at: self.at(pos),
            outcome,
            status: None,
            errored: false,
            cwd: None,
            tail: Vec::new(),
            head,
        })?;
        let attempt = Attempt {
            line: self.line(action),
            outcome,
            gate: script.intent == ScriptIntent::Gate,
            shell: script.shell,
            generation: if outcome == Outcome::Kept {
                u64::MAX
            } else {
                self.sessions.generation(script.shell)
            },
        };
        run.gate.record((pos.step, pos.action), attempt);
        Ok(Flow::Go)
    }

    /// The prompt the decision calls for (D69): none for Auto, a choice for Ask, the whole
    /// script and a typed `yes` for Destructive.
    fn permission(
        &mut self,
        pos: Position,
        action: &Action,
        script: &Script,
        decision: Decision,
        classifier: &DefaultClassifier,
    ) -> Result<Permit> {
        let plan = self.plan;
        let body = plan.source.resolve(&script.body);
        let head = format!("L{} {}", self.line(action), describe(action));
        match decision {
            Decision::Auto => {
                let class = classifier.explain(script.shell, body).class;
                self.ui
                    .status(&format!("  {head}: runs ({class:?}, --auto)"));
                Ok(Permit::Run)
            }
            Decision::TypedYes => {
                let found = classifier.explain(script.shell, body);
                let mut text = vec![format!("{head}: Destructive, the whole script:")];
                text.extend(body.lines().map(|l| format!("  | {l}")));
                text.extend(found.reasons.iter().map(|r| format!("  because: {r}")));
                text.push("type `yes` to run it, `skip` to skip it, `quit` to stop".to_owned());
                let question = Question {
                    kind: QuestionKind::TypedYes {
                        reasons: found.reasons,
                    },
                    at: Some(pos),
                    text,
                    choices: Vec::new(),
                    typed: Some(RUN_SKIP_OR_QUIT),
                };
                Ok(match self.typed_yes(question)? {
                    Typed::Yes => Permit::Run,
                    Typed::Skip => Permit::Skip,
                    Typed::Quit => Permit::Stop("quit".to_owned()),
                    Typed::Stop(why) => Permit::Stop(why),
                })
            }
            _ => {
                let class = match decision {
                    Decision::Ask(class) => format!("{class:?}"),
                    other => format!("{other:?}"),
                };
                let mut text = vec![format!("{head} ({class})")];
                text.extend(body.lines().take(6).map(|l| format!("  | {l}")));
                let question = Question {
                    kind: QuestionKind::Run { decision },
                    at: Some(pos),
                    text,
                    choices: vec![
                        Choice::Run,
                        Choice::Skip,
                        Choice::View,
                        Choice::Diff,
                        Choice::Shell,
                        Choice::Quit,
                    ],
                    typed: None,
                };
                Ok(match self.ask(question)? {
                    Answer::Choice(Choice::Run) => Permit::Run,
                    Answer::Choice(Choice::Skip) => Permit::Skip,
                    Answer::Stop(why) => Permit::Stop(why),
                    _ => Permit::Stop("quit".to_owned()),
                })
            }
        }
    }

    /// The classifier for the next block of `script`'s shell: without the repo classes while
    /// that session's working directory is not the repository root, where an entry's relative
    /// path would name another file (D101). A session that starts next starts at the root.
    pub(crate) fn classifier_for(&self, script: &Script) -> DefaultClassifier {
        let away = self
            .sessions
            .cwd(script.shell)
            .is_some_and(|cwd| canonical(cwd).is_none_or(|c| c != self.ws.root()));
        if away {
            return self.classifier.away_from_root();
        }
        self.classifier.clone()
    }

    /// The questions before a block (D81): the session notice, and while the session's working
    /// directory is outside the repository, whether to run there. Neither changes the
    /// block's decision.
    fn before_block(&mut self, script: &Script, pos: Position) -> Result<Flow> {
        if let Some(restart) = self.sessions.starts(script.shell) {
            if restart && self.notice.is_none() {
                let why = format!("the {} session ended", name(script.shell));
                self.notice = Some(self.notice(&why));
            }
            let reason = if restart { "restarted" } else { "started" };
            if let Flow::Stop(why) = self.acknowledge_notice(Some(pos))? {
                return Ok(Flow::Stop(why));
            }
            self.append(Record::Session {
                shell: name(script.shell).to_owned(),
                reason: reason.to_owned(),
            })?;
            return Ok(Flow::Go);
        }
        let Some(cwd) = self.sessions.cwd(script.shell).map(|p| p.to_path_buf()) else {
            return Ok(Flow::Go);
        };
        let root = self.ws.root();
        if canonical(&cwd).is_some_and(|c| c.starts_with(root)) {
            return Ok(Flow::Go);
        }
        let question = Question {
            kind: QuestionKind::Outside {
                shell: script.shell,
                cwd: cwd.clone(),
            },
            at: Some(pos),
            text: vec![format!(
                "the {} session's working directory is {}, outside the repository; the next \
                 block runs there",
                name(script.shell),
                cwd.display()
            )],
            choices: vec![Choice::Continue, Choice::View, Choice::Shell, Choice::Quit],
            typed: None,
        };
        Ok(match self.ask(question)? {
            Answer::Choice(Choice::Continue) => Flow::Go,
            Answer::Stop(why) => Flow::Stop(why),
            _ => Flow::Stop("quit".to_owned()),
        })
    }

    /// Runs the block, streaming its output. A block the session refused is a run whose
    /// session ended.
    fn block(&mut self, script: &Script) -> Result<ScriptRun> {
        let plan = self.plan;
        let body = plan.source.resolve(&script.body);
        let ui = &mut *self.ui;
        let result = self
            .sessions
            .run(script.shell, body, &mut |line| ui.output(line));
        match result {
            Ok(run) => Ok(run),
            Err(NotRun::Start(e)) => Err(RunError::Shell(e)),
            Err(NotRun::Refused(e)) => {
                self.ui.status(&format!("  the block did not run: {e}"));
                Ok(ScriptRun {
                    status: RunStatus::SessionEnded(None),
                    errored: false,
                    lines: Vec::new(),
                    cwd: None,
                })
            }
        }
    }

    /// The matcher's verdict (D66), and for a commit whether HEAD moved as it should (D79).
    fn judge(
        &self,
        script: &Script,
        ran: &ScriptRun,
        commit: bool,
        before: Option<&str>,
        expect: &[PathBlob],
    ) -> Result<Judged> {
        let dead = matches!(
            ran.status,
            RunStatus::SessionEnded(_) | RunStatus::TimedOut | RunStatus::Broken(_)
        );
        let source = &self.plan.source;
        let verdict = expect::check(script.expect.as_ref(), ran, source);
        let problem = if commit && !dead {
            self.commit_problem(before, expect)?
        } else {
            None
        };
        let mismatch = |mismatches, commit| Judged::Mismatch {
            mismatches,
            aligned: expect::align(script.expect.as_ref(), ran, source),
            commit,
            dead,
        };
        Ok(match (verdict, problem) {
            (Verdict::Mismatch(ms), problem) => mismatch(ms, problem),
            (_, Some(problem)) => mismatch(Vec::new(), Some(problem)),
            (Verdict::Pass, None) => Judged::Pass,
            (Verdict::Confirm(c), None) => {
                let mut lines: Vec<String> = c
                    .reasons
                    .iter()
                    .map(|r| self.reason_line(script, *r))
                    .collect();
                lines.push(format!("errored: {}", c.errored));
                Judged::Confirm(c, lines)
            }
        })
    }

    fn reason_line(&self, script: &Script, reason: Reason) -> String {
        let expect = script.expect.as_ref();
        let text = |t: Option<&planrun_model::TextRef>| {
            t.map(|t| self.plan.source.resolve(t).trim().to_owned())
                .unwrap_or_default()
        };
        match reason {
            Reason::Prose => format!(
                "the plan expects (prose): {}",
                text(expect.and_then(|e| e.prose.as_ref()))
            ),
            Reason::Comments => format!(
                "the script's comments expect: {}",
                text(expect.and_then(|e| e.comments.as_ref()))
            ),
            Reason::UncheckedExit => {
                "the plan states no exit status, and the block did not exit 0".to_owned()
            }
            Reason::Errored => "pwsh recorded an error ($Error[0] changed)".to_owned(),
        }
    }

    /// What a verdict asks (D66, D75): a confirmation for prose; for a mismatch accept, retry,
    /// shell or abort, and only retry, shell or abort when the session is dead.
    fn verdict(
        &mut self,
        pos: Position,
        script: &Script,
        ran: &ScriptRun,
        judged: Judged,
    ) -> Result<Resolved> {
        match judged {
            Judged::Pass => {
                self.ui.status("    passed");
                Ok(Resolved::Outcome(Outcome::Passed))
            }
            Judged::Confirm(confirm, mut text) => {
                text.insert(0, "confirm the result:".to_owned());
                let question = Question {
                    kind: QuestionKind::Confirm {
                        reasons: confirm.reasons,
                        errored: confirm.errored,
                    },
                    at: Some(pos),
                    text,
                    choices: vec![
                        Choice::Yes,
                        Choice::No,
                        Choice::View,
                        Choice::Diff,
                        Choice::Shell,
                        Choice::Quit,
                    ],
                    typed: None,
                };
                Ok(match self.ask(question)? {
                    Answer::Choice(Choice::Yes) => Resolved::Outcome(Outcome::Confirmed),
                    Answer::Choice(Choice::No) => Resolved::Outcome(Outcome::Refused),
                    Answer::Stop(why) => Resolved::Stop(why),
                    _ => Resolved::Stop("quit".to_owned()),
                })
            }
            Judged::Mismatch {
                mismatches,
                aligned,
                commit,
                dead,
            } => {
                let mut text = vec![format!("MISMATCH ({:?}):", ran.status)];
                let lines = mismatches.iter().map(mismatch_line).chain(commit.clone());
                text.extend(lines.map(|l| format!("  {l}")));
                let mut choices = if dead {
                    text.push(format!(
                        "the {} session is gone; retry starts a new one",
                        name(script.shell)
                    ));
                    vec![Choice::Retry]
                } else {
                    vec![Choice::Accept, Choice::Retry]
                };
                choices.extend([Choice::View, Choice::Diff, Choice::Shell, Choice::Quit]);
                let question = Question {
                    kind: QuestionKind::Mismatch {
                        status: ran.status.clone(),
                        mismatches,
                        output: ran.lines.clone(),
                        aligned,
                        commit,
                        dead,
                    },
                    at: Some(pos),
                    text,
                    choices,
                    typed: None,
                };
                match self.ask(question)? {
                    Answer::Choice(Choice::Accept) => Ok(Resolved::Outcome(Outcome::Accepted)),
                    Answer::Choice(Choice::Retry) => {
                        if dead || !self.sessions.alive(script.shell) {
                            self.sessions.restart(script.shell);
                        }
                        Ok(Resolved::Retry)
                    }
                    Answer::Stop(why) => Ok(Resolved::Stop(why)),
                    _ => Ok(Resolved::Stop("quit".to_owned())),
                }
            }
        }
    }

    /// `action-end` for the attempt at `pos`, with HEAD after it (D80).
    fn ended(&mut self, pos: Position, outcome: Outcome, ran: &ScriptRun) -> Result<()> {
        let head = self.head()?;
        let start = ran.lines.len().saturating_sub(TAIL);
        self.append(Record::ActionEnd {
            at: self.at(pos),
            outcome,
            status: Some(format!("{:?}", ran.status)),
            errored: ran.errored,
            cwd: ran.cwd.as_ref().map(|p| p.display().to_string()),
            tail: ran.lines[start..].iter().map(|l| l.text.clone()).collect(),
            head,
        })
    }
}

/// The repo-file entries that lowered `script`'s class below Destructive (D101), for the
/// journal; none when the script stays Destructive.
fn lowered_by(classifier: &DefaultClassifier, script: &Script, body: &str) -> Vec<String> {
    let found = classifier.explain(script.shell, body);
    if found.class == PolicyClass::Destructive {
        return Vec::new();
    }
    found.repo
}

/// What resume does with a script.
enum Replayed {
    Again,
    Keep,
    Done,
    Stop(String),
}

/// What the run prompt came to.
enum Permit {
    Run,
    Skip,
    Stop(String),
}

/// What a verdict came to.
enum Resolved {
    Outcome(Outcome),
    Retry,
    Stop(String),
}

fn mismatch_line(m: &Mismatch) -> String {
    match m {
        Mismatch::Exit { expected, got } => match expected {
            Some(e) => format!("exit: expected {e:?}, got {got:?}"),
            None => format!("the block ended as {got:?}"),
        },
        Mismatch::Line { number, line } => format!("expected line {number} not found: {line}"),
    }
}
