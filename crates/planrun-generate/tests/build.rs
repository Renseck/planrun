//! The draft from fixture commits (D105): task order, the quality floor, file blocks, derived
//! changes, and the draft check (the writer loses nothing the build put in).

#[path = "../../../tests/support/fixture.rs"]
mod fixture;

use std::path::Path;

use fixture::Fixture;
use planrun_exec::git::Git;
use planrun_exec::policy::DevReadyEffects;
use planrun_generate::build::{self, Built, Inputs};
use planrun_generate::prose::{self, Prose};
use planrun_model::ChangeKind;
use planrun_parse::write::{self, Block};
use planrun_parse::{ParseOptions, Registry, parse_plan_with};

fn effects() -> DevReadyEffects {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/devready-effects.json");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{e}"));
    DevReadyEffects::parse(&text, &path).unwrap_or_else(|e| panic!("{e}"))
}

/// Two task commits on the greeter: P1-T1 adds `src/greet.rs` and changes `src/lib.rs`; P1-T2
/// deletes `src/old.rs` and renames a word in `src/lib.rs` (the derived change).
fn history(f: &Fixture) -> (String, String) {
    let base = f.git(&["rev-parse", "HEAD"]).trim().to_owned();
    f.write("src/greet.rs", b"//! Greetings.\n\npub fn greeting(name: &str) -> String {\n    format!(\"Hello, {name}!\")\n}\n");
    let lib = String::from_utf8(f.read("src/lib.rs").unwrap_or_default()).unwrap_or_default();
    f.write("src/lib.rs", format!("pub mod greet;\n{lib}").as_bytes());
    f.git(&["add", "-A"]);
    f.git(&["commit", "-q", "-m", "P1-T1: the greet module"]);
    f.git(&["rm", "-q", "src/old.rs"]);
    let lib = String::from_utf8(f.read("src/lib.rs").unwrap_or_default()).unwrap_or_default();
    f.write("src/lib.rs", lib.replace("greeting", "salute").as_bytes());
    f.git(&["add", "-A"]);
    f.git(&["commit", "-q", "-m", "P1-T2: rename greeting"]);
    let head = f.git(&["rev-parse", "HEAD"]).trim().to_owned();
    (base, head)
}

const PROSE: &str = r#"
title = "Greeter — P1"
goal = "A greet module."
intro = "**Base:** the fixture."

[tasks."P1-T1"]
goal = "The greet module."
notes = "It replaces the legacy greeting."
commands = [["Gate", "cargo test; $gate = $LASTEXITCODE; \"gate exit code: $gate\""]]

[tasks."P1-T2"]
goal = "Rename greeting."
commands = [["Gate", "cargo test; $gate = $LASTEXITCODE; \"gate exit code: $gate\""]]

[[tasks."P1-T2".derived]]
run = "replace 'greeting' 'salute' -Path src -All"
paths = ["src/lib.rs"]
"#;

fn built(f: &Fixture, text: &str) -> Result<Built, planrun_generate::GenerateError> {
    let (base, head) = history(f);
    built_range(f, text, &base, &head)
}

fn built_range(
    f: &Fixture,
    text: &str,
    base: &str,
    head: &str,
) -> Result<Built, planrun_generate::GenerateError> {
    let prose: Prose = prose::parse(text)?;
    let git = Git::new(f.path(), f.env());
    let effects = effects();
    build::build(&Inputs {
        git: &git,
        base,
        head,
        prose: &prose,
        prose_hash: &"0".repeat(64),
        effects: &effects,
    })
}

#[test]
fn the_draft_carries_every_task_and_reads_back_as_written() {
    let f = Fixture::greeter(false);
    let built = built(&f, PROSE).unwrap_or_else(|e| panic!("{e}"));
    let plan = &built.plan;
    assert_eq!(plan.tasks.len(), 2);
    let t1 = &plan.tasks[0];
    let files: Vec<(ChangeKind, &str)> = t1
        .files
        .iter()
        .map(|e| (e.change, e.path.as_str()))
        .collect();
    assert_eq!(
        files,
        [
            (ChangeKind::Create, "src/greet.rs"),
            (ChangeKind::Modify, "src/lib.rs")
        ]
    );
    assert!(matches!(&t1.steps[0].blocks[0], Block::Write { .. }));
    let t2 = &plan.tasks[1];
    let kinds: Vec<(ChangeKind, &str)> = t2
        .files
        .iter()
        .map(|e| (e.change, e.path.as_str()))
        .collect();
    assert!(
        kinds.contains(&(ChangeKind::Delete, "src/old.rs")),
        "{kinds:?}"
    );
    assert!(
        kinds.contains(&(ChangeKind::Generated, "src/lib.rs")),
        "{kinds:?}"
    );
    assert_eq!(built.tasks[1].derived, ["src/lib.rs"]);
    let derived = t2
        .steps
        .iter()
        .find(|s| s.title == "derived changes")
        .unwrap_or_else(|| panic!("no derived step"));
    let Block::Script { body, .. } = &derived.blocks[1] else {
        panic!("{:?}", derived.blocks);
    };
    assert!(
        body.starts_with("Import-Module DevReady\nreplace "),
        "{body}"
    );
    let commit = t2.steps.last().unwrap_or_else(|| panic!("no steps"));
    let Block::Script { body, .. } = &commit.blocks[1] else {
        panic!("{:?}", commit.blocks);
    };
    assert!(
        body.contains("git commit -q -m 'P1-T2: rename greeting'"),
        "{body}"
    );
    assert!(body.contains("\"committed P1-T2\""), "{body}");
    reads_back(plan);
}

/// The plan, written as assay and parsed back, is the plan.
fn reads_back(plan: &write::WritePlan) {
    let text = write::assay(plan);
    let registry = Registry::with_builtins().unwrap_or_else(|e| panic!("{e}"));
    let parsed = parse_plan_with(
        &registry,
        "draft.md",
        text.as_bytes(),
        None,
        ParseOptions { draft: true },
    )
    .unwrap_or_else(|e| panic!("{:?}\n{text}", e.error_codes()));
    let back = write::from_ir(&parsed.plan, plan.marker.as_ref()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(&back, plan, "{text}");
}

#[test]
fn a_task_without_a_commit_takes_its_place_by_ordinal_and_an_empty_range_is_legal() {
    let f = Fixture::greeter(false);
    let base = f.git(&["rev-parse", "HEAD"]).trim().to_owned();
    let text = r#"
title = "Release"
goal = "Tag it."
intro = "No code."

[tasks."P2-T2"]
commit = false
title = "check by hand"
goal = "Look."
pre = "Open the page by hand."
verify = "none: a look"

[tasks."P2-T1"]
commit = false
title = "tag"
goal = "Tag."
commands = [["Tag", "git tag v0"]]
"#;
    let built = built_range(&f, text, &base, &base).unwrap_or_else(|e| panic!("{e}"));
    let ids: Vec<&str> = built.plan.tasks.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(ids, ["P2-T1", "P2-T2"]);
    assert_eq!(built.tasks[1].manual, 1);
    assert!(built.plan.tasks.iter().all(|t| t.files.is_empty()));
    reads_back(&built.plan);
}

#[test]
fn the_quality_floor_and_the_range_rules_refuse() {
    let cases = [
        (
            format!(
                "{PROSE}
[tasks.\"P1-T9\"]
goal = \"x\"
verify = \"none: x\"
"
            ),
            "describes P1-T9",
        ),
        (
            PROSE.replace("goal = \"The greet module.\"", "goal = \" \""),
            "the goal is empty",
        ),
        (
            PROSE.replace("; $gate = $LASTEXITCODE", ""),
            "must set `$gate",
        ),
        (
            PROSE.replace(
                "notes = \"It replaces",
                "notes = \"Do it by hand: it replaces",
            ),
            "put it in `pre`",
        ),
        (
            PROSE.replace(
                "commands = [[\"Gate\", \"cargo test; $gate = $LASTEXITCODE; \\\"gate exit code: $gate\\\"\"]]\n\n[tasks.\"P1-T2\"]",
                "commands = [[\"Gate\", \"cargo test; $gate = $LASTEXITCODE; \\\"gate exit code: $gate\\\"\"]]\nskip = [{ command = 0, reason = \"Rens runs it by hand\" }]\n\n[tasks.\"P1-T2\"]",
            ),
            "the reason for skipping command 0 reads as a manual step",
        ),
        (
            PROSE.replace("paths = [\"src/lib.rs\"]", "paths = [\"docs/**\"]"),
            "match no path",
        ),
    ];
    for (text, want) in cases {
        let f = Fixture::greeter(false);
        let got = built(&f, &text).map(|_| ()).map_err(|e| e.to_string());
        assert!(
            matches!(&got, Err(e) if e.contains(want)),
            "{want}: {got:?}"
        );
    }
    let f = Fixture::greeter(false);
    let (base, _) = history(&f);
    f.write("x.txt", b"x\n");
    f.git(&["add", "-A"]);
    f.git(&["commit", "-q", "-m", "fixup! P1-T2: rename greeting"]);
    let head = f.git(&["rev-parse", "HEAD"]).trim().to_owned();
    let got = built_range(&f, PROSE, &base, &head)
        .map(|_| ())
        .map_err(|e| e.to_string());
    assert!(
        matches!(&got, Err(e) if e.contains("autosquash")),
        "{got:?}"
    );
}
