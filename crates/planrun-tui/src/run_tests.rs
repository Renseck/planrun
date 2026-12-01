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
        DefaultClassifier::default(),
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
