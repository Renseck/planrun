//! The `planrun` binary: exit codes, `check` output, the rendered message of every invalid
//! plan, and `show` of one step. Runs from the workspace root with relative paths, so the output
//! is the same on every machine; the user's config directory is one that does not exist, so
//! their formats stay out (D96).

#[path = "../../../tests/support/fixture.rs"]
mod fixture;

use std::path::{Path, PathBuf};
use std::process::Command;

use fixture::Fixture;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Runs `planrun args…`; returns the exit code and stdout + stderr.
fn planrun(args: &[&str]) -> (i32, String) {
    planrun_in(&root(), args)
}

/// A user config directory that does not exist.
fn no_user_config() -> PathBuf {
    root().join("target/planrun-tests-no-user-config")
}

/// Runs `planrun args…` in `dir`.
fn planrun_in(dir: &Path, args: &[&str]) -> (i32, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_planrun"))
        .args(args)
        .current_dir(dir)
        .env("PLANRUN_CONFIG_DIR", no_user_config())
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    (output.status.code().unwrap_or(-1), text)
}

const SYNTHETIC: &str = "tests/corpus/synthetic/assay-style.md";

#[test]
fn check_passes_the_synthetic_plan() {
    let (code, out) = planrun(&["check", SYNTHETIC]);
    assert_eq!(code, 0, "{out}");
    insta::assert_snapshot!("check_assay_style", out);
}

#[test]
fn check_renders_every_invalid_plan() {
    let dir = root().join("tests/corpus/invalid");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{e}"))
        .map(|e| {
            e.unwrap_or_else(|e| panic!("{e}"))
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|n| n.ends_with(".md") && n != "README.md")
        .collect();
    names.sort();
    let mut all = String::new();
    for name in &names {
        let path = format!("tests/corpus/invalid/{name}");
        let (code, out) = planrun(&["check", &path]);
        assert_eq!(code, 1, "{path}: {out}");
        all.push_str(&format!("==== {name}\n{out}\n"));
    }
    insta::assert_snapshot!("check_invalid_corpus", all);
}

#[test]
fn show_prints_a_step_in_full() {
    let (code, out) = planrun(&["show", SYNTHETIC, "P1-T2/2"]);
    assert_eq!(code, 0, "{out}");
    insta::assert_snapshot!("show_p1_t2_step_2", out);
}

#[test]
fn usage_problems_exit_with_2() {
    assert_eq!(planrun(&["check"]).0, 2);
    assert_eq!(planrun(&["check", "tests/corpus/none.md"]).0, 2);
    assert_eq!(planrun(&["show", SYNTHETIC, "P9-T9"]).0, 2);
    assert_eq!(planrun(&["show", SYNTHETIC, "P1-T1/7"]).0, 2);
    assert_eq!(planrun(&["check", SYNTHETIC, "--format", "nope"]).0, 1);
}

#[test]
fn tui_refuses_a_stdout_that_is_not_a_terminal() {
    let (code, out) = planrun(&["tui"]);
    assert_eq!(code, 2, "{out}");
    assert!(out.contains("planrun tui needs a terminal"), "{out}");
}

/// A fixture copy with the synthetic assay plan at its root.
fn with_plan() -> Fixture {
    let f = Fixture::greeter(false);
    let plan = std::fs::read(root().join(SYNTHETIC)).unwrap_or_else(|e| panic!("{e}"));
    f.write("assay-style.md", &plan);
    f
}

#[test]
fn a_repository_format_overrides_the_built_in_one_and_check_says_so() {
    let f = with_plan();
    let spec = std::fs::read(root().join("formats/assay.toml")).unwrap_or_else(|e| panic!("{e}"));
    f.write(".planrun/formats/assay.toml", &spec);
    let (code, out) = planrun_in(f.path(), &["check", "assay-style.md"]);
    assert_eq!(code, 0, "{out}");
    let last = out.lines().last().unwrap_or_default();
    assert_eq!(
        last,
        "planrun: assay-style.md: ok (assay (.planrun/formats/assay.toml, overrides built-in), 2 tasks)"
    );
    let (code, out) = planrun_in(f.path(), &["show", "assay-style.md"]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("format  assay (.planrun/formats/assay.toml, overrides built-in)\n"),
        "{out}"
    );
}

#[test]
fn a_spec_or_config_that_cannot_be_used_stops_with_2() {
    let f = with_plan();
    f.write(".planrun/formats/broken.toml", b"id = 1\n");
    let (code, out) = planrun_in(f.path(), &["check", "assay-style.md"]);
    assert_eq!(code, 2, "{out}");
    assert!(out.contains("broken.toml: format `broken`:"), "{out}");
    std::fs::remove_file(f.path().join(".planrun/formats/broken.toml"))
        .unwrap_or_else(|e| panic!("{e}"));
    f.write(".planrun/config.toml", b"[plans]\nglobs = []\n");
    let (code, out) = planrun_in(f.path(), &["check", "assay-style.md"]);
    assert_eq!(code, 2, "{out}");
    assert!(out.contains("error[config-globs-empty]"), "{out}");
}

#[test]
fn a_plan_is_found_by_a_part_of_its_name() {
    let f = Fixture::greeter(false);
    let plan = std::fs::read(root().join(SYNTHETIC)).unwrap_or_else(|e| panic!("{e}"));
    f.write("docs/plans/2026-01-01-p1-greet.md", &plan);
    f.write("docs/plans/2026-01-02-p1-other.md", b"# Not a plan\n");
    let (code, out) = planrun_in(f.path(), &["check", "GREET"]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("planrun: `GREET` is docs/plans/2026-01-01-p1-greet.md\n"),
        "{out}"
    );
    assert!(
        out.contains("planrun: docs/plans/2026-01-01-p1-greet.md: ok (assay, 2 tasks)\n"),
        "{out}"
    );
    let (code, out) = planrun_in(f.path(), &["status", "p1"]);
    assert_eq!(code, 2, "{out}");
    assert!(
        out.contains("error[plan-ambiguous]: `p1` names 2 plan files"),
        "{out}"
    );
    let (code, out) = planrun_in(f.path(), &["show", "farewell"]);
    assert_eq!(code, 2, "{out}");
    assert!(out.contains("error[plan-not-found]"), "{out}");
}

#[test]
fn list_shows_each_discovered_file_with_its_format_and_journal() {
    let f = Fixture::greeter(false);
    let plan = std::fs::read(root().join(SYNTHETIC)).unwrap_or_else(|e| panic!("{e}"));
    let broken = std::fs::read(root().join("tests/corpus/invalid/task-order.md"))
        .unwrap_or_else(|e| panic!("{e}"));
    f.write("docs/plans/2026-01-01-p1-greet.md", &plan);
    f.write("docs/plans/2026-01-02-p2-broken.md", &broken);
    f.write("docs/plans/README.md", b"# Plans\n");
    f.write("tools/superpowers/plans/2026-01-03-p3-tools.md", &plan);
    let (code, out) = planrun_in(f.path(), &["list"]);
    assert_eq!(code, 1, "{out}");
    insta::assert_snapshot!("list_fixture", out);
    let (code, out) = planrun_in(&f.outside(), &["list"]);
    assert_eq!(code, 2, "{out}");
    assert!(out.contains("error[not-a-repository]"), "{out}");
}

/// The synthetic assay plan behind a `planrun generate` marker (D103), written to a temporary
/// file: `verified` as given, the body hash right, or `edited` after the marker was computed.
fn generated(name: &str, verified: bool, edited: bool) -> PathBuf {
    let body = std::fs::read_to_string(root().join(SYNTHETIC)).unwrap_or_else(|e| panic!("{e}"));
    let body = body.replace("\r\n", "\n");
    let id = "0123456789abcdef0123456789abcdef01234567";
    let marker = planrun_model::GeneratedMarker {
        format: "assay".into(),
        planrun: "0.4.0".into(),
        base: planrun_model::ObjectId::parse(id).unwrap_or_else(|e| panic!("{e}")),
        head: planrun_model::ObjectId::parse(id).unwrap_or_else(|e| panic!("{e}")),
        prose: planrun_parse::marker::sha256_hex(b"prose").into(),
        tasks: vec!["0123456789ab".into(), "ba9876543210".into()],
        verified,
        reused: 0,
        sha256: planrun_parse::marker::body_hash(&body).into(),
    };
    let body = if edited {
        format!("{body}\nEdited.\n")
    } else {
        body
    };
    let dir = std::env::temp_dir().join(format!("planrun-generated-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    let path = dir.join(name);
    std::fs::write(&path, format!("{}\n{body}", marker.line())).unwrap_or_else(|e| panic!("{e}"));
    path
}

#[test]
fn a_draft_is_refused_unless_draft_or_unverified_is_given() {
    let plan = generated("draft.md", false, false);
    let plan = plan.to_string_lossy();
    let (code, out) = planrun(&["check", &plan]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("unverified-plan"), "{out}");
    let (code, out) = planrun(&["check", &plan, "--draft"]);
    assert_eq!(code, 0, "{out}");
}

#[test]
fn a_verified_plan_without_blob_ids_is_blob_missing() {
    let plan = generated("verified.md", true, false);
    let (code, out) = planrun(&["check", &plan.to_string_lossy()]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("blob-missing"), "{out}");
}

#[test]
fn an_edit_after_generate_and_a_changed_prose_file_are_warnings() {
    let plan = generated("edited.md", false, true);
    let prose = plan.with_file_name("prose.toml");
    std::fs::write(&prose, "changed").unwrap_or_else(|e| panic!("{e}"));
    let args = ["check", &plan.to_string_lossy(), "--draft", "--prose"];
    let (code, out) = planrun(&[&args[..], &[&*prose.to_string_lossy()]].concat());
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("edited-after-generate"), "{out}");
    assert!(out.contains("prose-changed"), "{out}");
    std::fs::write(&prose, "prose").unwrap_or_else(|e| panic!("{e}"));
    let (_, out) = planrun(&[&args[..], &[&*prose.to_string_lossy()]].concat());
    assert!(!out.contains("prose-changed"), "{out}");
}

/// Runs `planrun args…` in the fixture with its environment (its scratch area, D107).
fn planrun_fixture(f: &Fixture, args: &[&str]) -> (i32, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_planrun"))
        .args(args)
        .current_dir(f.path())
        .envs(f.env())
        .env("PLANRUN_CONFIG_DIR", no_user_config())
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    (output.status.code().unwrap_or(-1), text)
}

#[test]
fn scratch_new_list_and_prune_with_a_preview_first() {
    let f = Fixture::greeter(false);
    let (code, out) = planrun_fixture(&f, &["scratch", "new", "p1-greet"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("prose file"), "{out}");
    let (code, out) = planrun_fixture(&f, &["scratch", "list"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.starts_with("p1-greet  new  "), "{out}");
    let (code, out) = planrun_fixture(&f, &["scratch", "prune"]);
    assert_eq!(code, 2, "{out}");
    let (code, out) = planrun_fixture(&f, &["scratch", "prune", "--plan", "p1-greet"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("would remove"), "{out}");
    assert!(f.scratch_area().read_dir().map_or(0, Iterator::count) == 1);
    let (code, out) = planrun_fixture(&f, &["scratch", "prune", "--plan", "p1-greet", "--apply"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("removed"), "{out}");
    assert!(f.scratch_area().read_dir().map_or(0, Iterator::count) == 0);
}

#[test]
fn capabilities_prints_the_version_and_generate() {
    let (code, out) = planrun(&["capabilities"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.starts_with("{\"schema\":1,\"version\":\""), "{out}");
    assert!(out.contains("\"capabilities\":[\"generate\"]"), "{out}");
}
