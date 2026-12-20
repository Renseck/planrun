//! Checks before the run (D119): every command the run would stop on, found before any task
//! replays.
//!
//! The run answers every question it can (`run::GenerateUi`): a step the prose file skips is
//! skipped, a Manual acknowledged, any question without a typed answer is answered "run". What
//! stops it is a Destructive script, which needs a typed `yes` (D69). `Policy::decide` is pure,
//! so the draft's Destructive scripts are known before the worktree exists.

use std::collections::HashSet;

use planrun_exec::policy::{Decision, DefaultClassifier, Policy};
use planrun_model::{ActionKind, Plan};

/// One line per action of `plan` that `policy` gives a typed `yes` (a Destructive script) and
/// `skips` does not hold, in plan order: `<task>, step <n> (<title>), action <n>: Destructive:
/// <reasons>`. `skips` holds (task, step, action), from 0, as the run's `Ui` skips them.
pub fn questions(
    plan: &Plan,
    policy: &Policy,
    classifier: &DefaultClassifier,
    skips: &HashSet<(usize, usize, usize)>,
) -> Vec<String> {
    let mut found = Vec::new();
    for (ti, task) in plan.tasks.iter().enumerate() {
        for (si, step) in task.steps.iter().enumerate() {
            for (ai, action) in step.actions.iter().enumerate() {
                if skips.contains(&(ti, si, ai)) {
                    continue;
                }
                let decision = policy.decide(task, action, &plan.source, classifier);
                if decision != Decision::TypedYes {
                    continue;
                }
                let (ActionKind::RunScript(script) | ActionKind::Commit(script)) = &action.kind
                else {
                    continue;
                };
                let body = plan.source.resolve(&script.body);
                let reasons = classifier.explain(script.shell, body).reasons;
                let title = step
                    .title
                    .as_ref()
                    .map(|t| format!(" ({})", plan.text(t)))
                    .unwrap_or_default();
                found.push(format!(
                    "{}, step {}{title}, action {}: Destructive: {}",
                    task.id.raw,
                    si + 1,
                    ai + 1,
                    reasons.join("; ")
                ));
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use planrun_exec::policy::{DevReadyEffects, PolicyClass, RepoClasses};
    use planrun_parse::write::{self, Block, WriteExpect, WritePlan, WriteStep, WriteTask};
    use planrun_parse::{ParseOptions, Registry, parse_plan_with};

    use super::*;

    fn script(body: &str) -> Block {
        Block::Script {
            body: format!("{body}\n"),
            expect: WriteExpect::Lines {
                exit: 0,
                lines: String::new(),
            },
        }
    }

    /// A one-task plan whose verify step holds `commands`, read back as the run reads it.
    fn plan(commands: &[&str]) -> Plan {
        let mut blocks = Vec::new();
        for c in commands {
            blocks.push(Block::Note("Check:".to_owned()));
            blocks.push(script(c));
        }
        let plan = WritePlan {
            marker: None,
            intro: "# A plan\n\n**Goal:** a check.\n".to_owned(),
            tasks: vec![WriteTask {
                id: "P1-T1".to_owned(),
                title: "a task".to_owned(),
                files: Vec::new(),
                intro: vec![Block::Note("**Goal:** a task.".to_owned())],
                steps: vec![WriteStep {
                    title: "verify".to_owned(),
                    blocks,
                }],
            }],
            outro: None,
        };
        let text = write::assay(&plan);
        let registry = Registry::with_builtins().unwrap_or_else(|e| panic!("{e}"));
        parse_plan_with(
            &registry,
            "plan.md",
            text.as_bytes(),
            None,
            ParseOptions { draft: true },
        )
        .unwrap_or_else(|d| panic!("{:?}\n{text}", d.error_codes()))
        .plan
    }

    fn policy() -> Policy {
        Policy::new(
            &[PolicyClass::Read, PolicyClass::Build, PolicyClass::Modify],
            false,
        )
        .unwrap_or_else(|e| panic!("{e}"))
    }

    fn classifier() -> DefaultClassifier {
        DefaultClassifier::with_repo(
            Arc::new(DevReadyEffects::default()),
            Arc::new(RepoClasses::default()),
        )
    }

    #[test]
    fn a_destructive_command_is_listed_with_its_reason() {
        let plan = plan(&["cargo test", "Remove-Item -Recurse target"]);
        let found = questions(&plan, &policy(), &classifier(), &HashSet::new());
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with("P1-T1, step 2 (verify), action 4: Destructive: "),
            "{found:?}"
        );
    }

    #[test]
    fn every_destructive_command_is_listed_in_plan_order() {
        let plan = plan(&[
            "git push",
            "cargo build",
            "[IO.File]::WriteAllBytes('x', @())",
        ]);
        let found = questions(&plan, &policy(), &classifier(), &HashSet::new());
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found[0].contains("action 2:"), "{found:?}");
        assert!(found[1].contains("action 6:"), "{found:?}");
        assert!(found[1].contains("[io.file]::WriteAllBytes("), "{found:?}");
    }

    #[test]
    fn a_skipped_command_is_not_listed() {
        let plan = plan(&["git push"]);
        let skips = HashSet::from([(0, 1, 1)]);
        assert!(questions(&plan, &policy(), &classifier(), &skips).is_empty());
    }

    #[test]
    fn commands_the_run_answers_are_not_listed() {
        let plan = plan(&["cargo test", "Set-Content -Path x -Value 1", "git status"]);
        assert!(questions(&plan, &policy(), &classifier(), &HashSet::new()).is_empty());
    }
}
