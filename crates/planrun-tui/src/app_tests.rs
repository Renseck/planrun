//! The app's own tests: what a terminal below the minimum shows, and the prune prompt (D125).

use std::sync::mpsc::channel;

use planrun_exec::discover::Discovery;
use planrun_exec::journal::End;
use planrun_exec::scratch::{Info, Listed, Scratch, State};
use planrun_exec::ui::{Choice, Question, QuestionKind};
use planrun_parse::{Registry, parse_plan};

use super::*;
use crate::grid::grid;
use crate::jobs::Listing;

const PLAN: &str = include_str!("../../../tests/corpus/synthetic/assay-style.md");

fn parsed() -> Arc<planrun_parse::Parsed> {
    let registry = Registry::with_builtins().unwrap_or_else(|e| panic!("{e}"));
    let parsed = parse_plan(&registry, "assay-style.md", PLAN.as_bytes(), None)
        .unwrap_or_else(|e| panic!("{e:?}"));
    Arc::new(parsed)
}

/// The app with a run of the assay plan in the Plan view.
fn running() -> App {
    let mut app = app();
    app.run = Some(Run::new(
        PathBuf::from("docs/plans/2026-12-20-p18-x.md"),
        parsed(),
        Assumed::default(),
        false,
        0,
        DefaultClassifier::default(),
    ));
    app.view = View::Plan;
    app
}

fn ended(end: End, reason: Option<&str>) -> Msg {
    Msg::Run(RunMsg::Ended(Ok(planrun_exec::runner::Finished {
        end,
        reason: reason.map(str::to_owned),
    })))
}

fn listed(folder: &str) -> Listed {
    Listed {
        scratch: Scratch {
            dir: PathBuf::from(folder),
            info: Info {
                schema: 1,
                origin: ".".to_owned(),
                origin_url: None,
                base: "0".repeat(40),
                plan: "2026-12-20-p18-x".to_owned(),
                created: 1,
            },
        },
        state: State::Executed,
        bytes: 3 * 1_048_576,
    }
}

fn scratches_job(effects: &[Effect]) -> Option<String> {
    effects.iter().find_map(|e| match e {
        Effect::Job(Job::Scratches { stem }) => Some(stem.clone()),
        _ => None,
    })
}

fn app() -> App {
    let ctx = Context {
        root: PathBuf::from("."),
        git_dir: PathBuf::from(".git"),
        repo: "greeter".to_owned(),
        target: "greeter".to_owned(),
        listing: Listing::Dir(PathBuf::from("plans")),
        plans_label: "plans".to_owned(),
        version: "0.1.0".to_owned(),
        env: Vec::new(),
        discovery: Discovery::default(),
    };
    App::new(ctx, Glyphs::unicode(), Arc::new(|| 0), None)
}

#[test]
fn below_the_minimum_an_open_dock_is_drawn_alone_and_answers() {
    let registry = Registry::with_builtins().unwrap_or_else(|e| panic!("{e}"));
    let parsed = parse_plan(&registry, "assay-style.md", PLAN.as_bytes(), None)
        .unwrap_or_else(|e| panic!("{e:?}"));
    let mut app = app();
    let mut run = Run::new(
        PathBuf::from("assay-style.md"),
        Arc::new(parsed),
        Assumed::default(),
        false,
        0,
        DefaultClassifier::default(),
    );
    let (tx, rx) = channel();
    run.ask(
        Question {
            kind: QuestionKind::Manual,
            at: None,
            text: vec!["check it by hand".to_owned()],
            choices: vec![Choice::Continue, Choice::Quit],
            typed: None,
        },
        tx,
    );
    app.run = Some(run);
    app.view = View::Plan;
    let mut buf = Buffer::empty(Rect::new(0, 0, 80, 24));
    app.draw(&mut buf);
    let text = grid(&buf);
    assert!(text.contains("MANUAL"), "{text}");
    assert!(!text.contains("terminal too small"), "{text}");
    app.key(Key::Enter);
    assert_eq!(
        rx.recv().ok(),
        Some(planrun_exec::ui::Reply::Choice(Choice::Continue))
    );
    let mut buf = Buffer::empty(Rect::new(0, 0, 80, 24));
    app.draw(&mut buf);
    assert!(grid(&buf).contains("terminal too small"));
}

#[test]
fn only_a_completed_run_looks_for_the_plan_s_scratch_clones() {
    let mut app = running();
    let effects = app.msg(ended(End::Completed, None));
    assert_eq!(scratches_job(&effects).as_deref(), Some("2026-12-20-p18-x"));
    let mut app = running();
    let effects = app.msg(ended(End::Stopped, Some("a script failed")));
    assert_eq!(scratches_job(&effects), None);
    let mut app = running();
    let effects = app.msg(Msg::Run(RunMsg::Ended(Err("planrun stopped".to_owned()))));
    assert_eq!(scratches_job(&effects), None);
}

#[test]
fn clones_found_open_the_prompt_and_none_found_do_not() {
    let mut app = running();
    app.msg(ended(End::Completed, None));
    app.msg(Msg::Done(Done::Scratches(Vec::new())));
    assert!(!app.run.as_ref().is_some_and(|r| r.prune.open));
    app.msg(Msg::Done(Done::Scratches(vec![listed("a"), listed("b")])));
    assert!(app.run.as_ref().is_some_and(|r| r.prune.open));
    let mut buf = Buffer::empty(Rect::new(0, 0, 120, 36));
    app.draw(&mut buf);
    let text = grid(&buf);
    assert!(text.contains("PRUNE SCRATCH CLONES"), "{text}");
    assert!(
        text.contains("Prune 2 scratch clones of 2026-12-20-p18-x (6.0 MB)?"),
        "{text}"
    );
    assert!(text.contains("y prune   n keep"), "{text}");
}

#[test]
fn n_keeps_the_clones_p_asks_again_and_y_prunes_them_all() {
    let mut app = running();
    app.msg(ended(End::Completed, None));
    app.msg(Msg::Done(Done::Scratches(vec![listed("a"), listed("b")])));
    assert!(app.key(Key::Char('n')).is_empty());
    let run = app.run.as_ref().unwrap_or_else(|| panic!("no run"));
    assert!(!run.prune.open);
    assert_eq!(
        run.footer()[0],
        ("p".to_owned(), "prune 2 clones".to_owned())
    );
    app.key(Key::Char('p'));
    assert!(app.run.as_ref().is_some_and(|r| r.prune.open));
    let effects = app.key(Key::Char('y'));
    let pruned: Vec<PathBuf> = effects
        .iter()
        .find_map(|e| match e {
            Effect::Job(Job::Prune(clones)) => Some(clones.iter().map(|c| c.dir.clone()).collect()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("y started no removal"));
    assert_eq!(pruned, [PathBuf::from("a"), PathBuf::from("b")]);
    assert!(app.key(Key::Char('p')).is_empty());
    assert!(
        !app.run.as_ref().is_some_and(|r| r.prune.open),
        "p does nothing while the removal runs"
    );
}

#[test]
fn a_clone_that_could_not_be_removed_is_offered_again() {
    let mut app = running();
    app.msg(ended(End::Completed, None));
    app.msg(Msg::Done(Done::Scratches(vec![listed("a"), listed("b")])));
    app.key(Key::Char('y'));
    let (a, b) = (listed("a").scratch, listed("b").scratch);
    app.msg(Msg::Done(Done::Pruned(vec![
        (a, Ok(())),
        (b, Err("access denied".to_owned())),
    ])));
    let run = app.run.as_ref().unwrap_or_else(|| panic!("no run"));
    assert_eq!(run.prune.clones.len(), 1);
    assert!(run.prune.offered());
    let lines: Vec<&str> = run.console.iter().map(|l| l.text.as_str()).collect();
    assert!(lines.contains(&"pruned a"), "{lines:?}");
    assert!(lines.contains(&"b: access denied"), "{lines:?}");
    assert!(
        lines.contains(&"1 scratch clones pruned, 1 left: p offers them again"),
        "{lines:?}"
    );
}

#[test]
fn the_end_confirm_comes_before_the_prune_prompt() {
    let mut app = running();
    app.msg(ended(End::Completed, None));
    app.msg(Msg::Done(Done::Scratches(vec![listed("a")])));
    if let Some(run) = app.run.as_mut() {
        run.ending = true;
    }
    let mut buf = Buffer::empty(Rect::new(0, 0, 120, 36));
    app.draw(&mut buf);
    let text = grid(&buf);
    assert!(
        text.contains("END PLANRUN") && !text.contains("PRUNE"),
        "{text}"
    );
    app.key(Key::Char('n'));
    let mut buf = Buffer::empty(Rect::new(0, 0, 120, 36));
    app.draw(&mut buf);
    assert!(grid(&buf).contains("PRUNE SCRATCH CLONES"));
}
