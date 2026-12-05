//! Repo-file classes (D101): the file's parser, and the two slots against near-misses. The key,
//! the name and the entry grammar against DevReady's vectors are in `repo_file_tests.rs`.

use std::sync::Arc;

use planrun_model::Shell;

use super::super::PolicyClass::{self, Build, Destructive, Modify, Read};
use super::super::devready::fixture;
use super::super::{AWAY, DefaultClassifier, MOVES};
use super::{RepoClasses, RepoError, RepoSource};

const KEY: &str = "github.com/renseck/greeter";

fn file(classes: &str) -> String {
    format!(
        r#"{{ "schema": 1, "key": "{KEY}", "toolchains": {{ "pwsh": ">=7.4" }}, "classes": {{ {classes} }} }}"#
    )
}

fn parse(text: &str) -> Result<RepoClasses, RepoError> {
    RepoClasses::parse(text, "x/greeter.json", KEY)
}

fn refused(text: &str) -> RepoError {
    match parse(text) {
        Ok(_) => panic!("accepted: {text}"),
        Err(e) => e,
    }
}

/// The classes of the policy tests: DevReady's synthetic fixture and these entries.
fn classifier() -> DefaultClassifier {
    let text = file(
        r#"
        "pwsh -NoProfile -File test/guards/Test-Guards.ps1": "build",
        "powershell -NoProfile -File test/guards/Test-Guards.ps1": "build",
        "pwsh -NoProfile -File test/guards/Test-Guards.ps1 -Filter '03-*'": "build",
        "pwsh -NoProfile -File dev/Build-ClaudePlugin.ps1": "modify",
        "pwsh -NoProfile -File dev/Build-ClaudePlugin.ps1 -Check": "read",
        "make test": "build",
        "danger": "destructive",
        "git push": "read",
        "gitinfo": "destructive""#,
    );
    let repo = parse(&text).unwrap_or_else(|e| panic!("{e}"));
    let devready = Arc::new(fixture().devready().clone());
    DefaultClassifier::with_repo(devready, Arc::new(repo))
}

fn check(classifier: &DefaultClassifier, shell: Shell, rows: &[(&str, PolicyClass)]) {
    for (script, class) in rows {
        let found = classifier.explain(shell, script);
        assert_eq!(
            found.class, *class,
            "{shell:?} {script:?}: {:?}",
            found.reasons
        );
        assert_eq!(
            found.reasons.is_empty(),
            *class != Destructive,
            "{script:?}"
        );
    }
}

#[test]
fn a_file_parses_and_names_its_source() {
    let repo = parse(&file(r#""make test": "build""#)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(repo.entries().len(), 1);
    assert_eq!(repo.entries()[0].class, Build);
    let source = repo.source();
    assert_eq!(
        source,
        &RepoSource::Found {
            key: KEY.to_owned(),
            path: "x/greeter.json".to_owned(),
            entries: 1,
        }
    );
    assert_eq!(
        source.to_string(),
        "github.com/renseck/greeter from x/greeter.json (1 entry)"
    );
}

#[test]
fn a_file_without_classes_has_none() {
    let text = format!(r#"{{ "schema": 1, "key": "{KEY}", "tasks": {{ "test": "make test" }} }}"#);
    let repo = parse(&text).unwrap_or_else(|e| panic!("{e}"));
    assert!(repo.entries().is_empty());
    assert!(repo.source().to_string().ends_with("(0 entries)"));
}

#[test]
fn what_planrun_reads_is_strict() {
    let key = |k: &str| format!(r#"{{ "schema": 1, "key": "{k}" }}"#);
    assert!(matches!(refused("[]"), RepoError::Shape(_)));
    assert!(matches!(refused(r#"{ "key": "x" }"#), RepoError::Shape(_)));
    assert_eq!(
        refused(&format!(r#"{{ "schema": 2, "key": "{KEY}" }}"#)),
        RepoError::Schema("2".to_owned())
    );
    assert!(matches!(refused(r#"{ "schema": 1 }"#), RepoError::Shape(_)));
    assert_eq!(
        refused(&key("github.com/renseck/other")),
        RepoError::Key {
            found: "github.com/renseck/other".to_owned(),
            expected: KEY.to_owned(),
        }
    );
    let entry = |text: &str| match refused(&file(text)) {
        RepoError::Entry { entry, why } => (entry, why),
        other => panic!("{other}"),
    };
    assert_eq!(entry(r#""make test": "Build""#).0, "make test");
    assert!(entry(r#""make test": 1"#).1.contains("not read, build"));
    assert!(
        entry(r#""pwsh -nop -File x.ps1": "build""#)
            .1
            .contains("pwsh form")
    );
    let (twice, why) = entry(r#""make test": "build", "Make Test": "read""#);
    assert_eq!(
        (twice.as_str(), why.as_str()),
        ("Make Test", "written twice (ignoring case)")
    );
    let (exact, _) = entry(r#""make test": "build", "make test": "read""#);
    assert_eq!(exact, "make test");
    let list = format!(r#"{{ "schema": 1, "key": "{KEY}", "classes": [] }}"#);
    assert!(matches!(refused(&list), RepoError::Shape(_)));
}

#[test]
fn the_two_slots_class_exact_commands() {
    #[rustfmt::skip]
    let rows = [
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1", Build),
        ("powershell -NoProfile -File test/guards/Test-Guards.ps1", Build),
        ("pwsh.exe -NoProfile -File test/guards/Test-Guards.ps1", Build),
        ("powershell.exe -NoProfile -File test/guards/Test-Guards.ps1", Build),
        ("& pwsh -NoProfile -File test/guards/Test-Guards.ps1", Build),
        ("pwsh -noprofile -FILE test\\guards\\Test-Guards.ps1", Build),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1 -Filter 03-*", Build),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1 -Filter '03-*'", Build),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1 -Filter \"03-*\"", Build),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1; if ($LASTEXITCODE) { exit 1 }", Build),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1 | Select-Object -Last 3", Build),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1 2>&1", Build),
        ("$env:DEVREADY_TEST_VOLUME = '1'\npwsh -NoProfile -File test/guards/Test-Guards.ps1", Build),
        ("pwsh -NoProfile -File dev/Build-ClaudePlugin.ps1", Modify),
        ("pwsh -NoProfile -File dev/Build-ClaudePlugin.ps1 -Check", Read),
        ("pwsh -NoProfile -File dev/Build-ClaudePlugin.ps1 -Check; cargo test", Build),
        ("make test", Build),
        ("make.exe test", Build),
    ];
    check(&classifier(), Shell::Pwsh, &rows);
}

#[test]
fn near_misses_stay_destructive() {
    #[rustfmt::skip]
    let rows = [
        ("pwsh -NoProfile -File $runner", Destructive),
        ("pwsh -NoProfile -File $runner.FullName", Destructive),
        ("foreach ($r in 'test/guards/Test-Guards.ps1') { pwsh -NoProfile -File $r }", Destructive),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1 -Extra", Destructive),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1 -Filter 04-*", Destructive),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1 -Filter", Destructive),
        ("pwsh -NoProfile -File test/guards", Destructive),
        ("pwsh -NoProfile -File dev/Build-ClaudePlugin.ps1 -Check -Verbose", Destructive),
        ("pwsh -NoProfile -File dev/Build-ClaudePlugin.ps1 '-Check'", Destructive),
        ("pwsh -nop -File test/guards/Test-Guards.ps1", Destructive),
        ("pwsh -NoProfile:$true -File test/guards/Test-Guards.ps1", Destructive),
        ("pwsh -NoProfile -Command test/guards/Test-Guards.ps1", Destructive),
        ("pwsh -NoProfile -c 'test/guards/Test-Guards.ps1'", Destructive),
        ("pwsh -File test/guards/Test-Guards.ps1 -NoProfile", Destructive),
        ("pwsh -File test/guards/Test-Guards.ps1", Destructive),
        ("pwsh -NoProfile -File ../greeter/test/guards/Test-Guards.ps1", Destructive),
        ("pwsh -NoProfile -File C:/greeter/test/guards/Test-Guards.ps1", Destructive),
        ("pwsh -NoProfile -File test/guards/test-guards.ps1", Destructive),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1x", Destructive),
        ("C:\\pwsh\\pwsh.exe -NoProfile -File test/guards/Test-Guards.ps1", Destructive),
        ("bash -NoProfile -File test/guards/Test-Guards.ps1", Destructive),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1; git push", Destructive),
        ("make test -j", Destructive),
        ("make", Destructive),
        ("danger", Destructive),
        ("git push", Destructive),
    ];
    check(&classifier(), Shell::Pwsh, &rows);
}

#[test]
fn a_location_change_turns_the_repo_classes_off() {
    let classifier = classifier();
    for script in [
        "Set-Location sub\npwsh -NoProfile -File test/guards/Test-Guards.ps1",
        "pwsh -NoProfile -File test/guards/Test-Guards.ps1\ncd ..",
        "pushd sub; pwsh -NoProfile -File test/guards/Test-Guards.ps1; popd",
        "sl sub; make test",
        "Push-Location sub; make test",
    ] {
        let found = classifier.explain(Shell::Pwsh, script);
        assert_eq!(found.class, Destructive, "{script}");
        assert!(found.repo.is_empty(), "{script}");
        assert_eq!(
            found.reasons.last().map(String::as_str),
            Some(MOVES),
            "{script}"
        );
    }
    let plain = classifier.explain(Shell::Pwsh, "Set-Location sub; cargo test");
    assert_eq!((plain.class, plain.reasons.len()), (Build, 0));
}

#[test]
fn the_entries_that_classed_a_command_are_named() {
    let classifier = classifier();
    let found = classifier.explain(
        Shell::Pwsh,
        "pwsh -NoProfile -File test/guards/Test-Guards.ps1\nmake test\ngit status",
    );
    assert_eq!(found.class, Build);
    assert_eq!(
        found.repo,
        [
            "pwsh -NoProfile -File test/guards/Test-Guards.ps1",
            "make test"
        ]
    );
    let danger = classifier.explain(Shell::Pwsh, "danger");
    assert_eq!(danger.reasons, ["repo file: `danger`"]);
    assert_eq!(danger.repo, ["danger"]);
}

#[test]
fn entries_for_heads_planrun_classes_are_inert() {
    let classifier = classifier();
    let inert: Vec<&str> = classifier.inert().iter().map(|e| e.text.as_str()).collect();
    assert_eq!(inert, ["git push", "gitinfo"]);
    check(
        &classifier,
        Shell::Pwsh,
        &[("git push", Destructive), ("gitinfo", Read)],
    );
}

#[test]
fn away_from_the_root_bash_and_no_file_use_no_repo_classes() {
    let line = "pwsh -NoProfile -File test/guards/Test-Guards.ps1";
    let away = classifier().away_from_root();
    let found = away.explain(Shell::Pwsh, line);
    assert_eq!(found.class, Destructive);
    assert_eq!(found.reasons, ["`pwsh`", AWAY]);
    assert_eq!(away.explain(Shell::Pwsh, "git push").reasons, ["git push"]);
    assert_eq!(away.explain(Shell::Pwsh, "make test").class, Destructive);
    assert_eq!(classifier().explain(Shell::Bash, line).class, Destructive);
    assert_eq!(
        classifier().explain(Shell::Bash, "make test").class,
        Destructive
    );
    assert_eq!(fixture().explain(Shell::Pwsh, line).class, Destructive);
    assert_eq!(
        DefaultClassifier::default()
            .explain(Shell::Pwsh, line)
            .class,
        Destructive
    );
}
