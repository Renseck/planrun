//! `planrun generate` end to end (D105): a scratch, two task commits, the prose file; the plan
//! it writes runs unattended to the same blobs; `--resume` goes on after a stop; a `--no-replay`
//! draft fails `check`. Skipped without pwsh, unless `PLANRUN_REQUIRE_SHELLS` is set (D63).

#[path = "../../../tests/support/fixture.rs"]
mod fixture;

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use fixture::Fixture;

fn pwsh() -> bool {
    let ok = Command::new("pwsh")
        .args(["-NoProfile", "-Command", "exit 0"])
        .output()
        .is_ok_and(|o| o.status.success());
    if !ok && std::env::var_os("PLANRUN_REQUIRE_SHELLS").is_some() {
        panic!("pwsh is required (PLANRUN_REQUIRE_SHELLS)");
    }
    if !ok {
        eprintln!("skipped: no pwsh");
    }
    ok
}

/// Runs `planrun args…` in `dir` with the fixture's environment and stdin closed.
fn planrun(f: &Fixture, dir: &Path, args: &[&str]) -> (i32, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_planrun"))
        .args(args)
        .current_dir(dir)
        .envs(f.env())
        .env("PLANRUN_CONFIG_DIR", f.outside().join("no-config"))
        .stdin(Stdio::null())
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    (output.status.code().unwrap_or(-1), text)
}

fn git(f: &Fixture, dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .envs(f.env())
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

const STEM: &str = "p1-greet";

/// The scratch with two task commits and its prose file; returns the clone and the base.
fn scratch(f: &Fixture, gate: &str) -> (PathBuf, String) {
    let (code, out) = planrun(f, f.path(), &["scratch", "new", STEM]);
    assert_eq!(code, 0, "{out}");
    let name = f
        .path()
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let dir = f.scratch_area().join(format!("{name}-{STEM}"));
    let clone = dir.join("clone");
    let base = git(f, &clone, &["rev-parse", "HEAD"]);
    std::fs::write(
        clone.join("src/greet.rs"),
        "//! Greetings.\n\npub fn greeting(name: &str) -> String {\n    format!(\"Hello, {name}!\")\n}\n",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let lib = std::fs::read_to_string(clone.join("src/lib.rs")).unwrap_or_else(|e| panic!("{e}"));
    std::fs::write(clone.join("src/lib.rs"), format!("pub mod greet;\n{lib}"))
        .unwrap_or_else(|e| panic!("{e}"));
    git(f, &clone, &["add", "-A"]);
    git(
        f,
        &clone,
        &["commit", "-q", "-m", "P1-T1: the greet module"],
    );
    git(f, &clone, &["rm", "-q", "src/old.rs"]);
    git(
        f,
        &clone,
        &["commit", "-q", "-m", "P1-T2: remove the legacy module"],
    );
    let prose = format!(
        r#"title = "Greeter — P1"
goal = "A greet module."
intro = "**Base:** the fixture."

[tasks."P1-T1"]
goal = "The greet module."
commands = [["Gate", "git status --porcelain | Out-Null; $gate = $LASTEXITCODE; \"gate exit code: $gate\""]]

[tasks."P1-T2"]
goal = "Remove the legacy module."
commands = [["Gate", {gate:?}]]
"#
    );
    std::fs::write(dir.join("prose.toml"), prose).unwrap_or_else(|e| panic!("{e}"));
    (clone, base)
}

const GATE: &str =
    "git status --porcelain | Out-Null; $gate = $LASTEXITCODE; \"gate exit code: $gate\"";

fn plan_path() -> String {
    format!("docs/plans/{STEM}.md")
}

#[test]
fn a_generated_plan_runs_unattended_to_the_verified_blobs() {
    if !pwsh() {
        return;
    }
    let f = Fixture::greeter(false);
    let (clone, base) = scratch(&f, GATE);
    let range = format!("{base}..HEAD");
    let plan = plan_path();
    let (code, out) = planrun(
        &f,
        f.path(),
        &["generate", &range, "--scratch", STEM, "-o", &plan, "--json"],
    );
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("\"ok\":true"), "{out}");
    let text = std::fs::read_to_string(f.path().join(&plan)).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        text.starts_with("<!-- planrun-generate v1 format=assay "),
        "{text}"
    );
    assert!(text.contains(" verified=yes "), "{text}");
    assert!(text.contains("- Create `src/greet.rs` (blob `"), "{text}");
    assert!(text.contains("committed P1-T2"), "{text}");
    assert!(text.contains("gate exit code: 0"), "{text}");
    let (code, out) = planrun(&f, f.path(), &["check", &plan]);
    assert_eq!(code, 0, "{out}");
    git(&f, f.path(), &["add", "--", &plan]);
    git(&f, f.path(), &["commit", "-q", "-m", "the plan"]);
    let (code, out) = planrun(&f, f.path(), &["run", &plan, "--auto", "read,build,modify"]);
    assert_eq!(code, 0, "{out}");
    for path in ["src/greet.rs", "src/lib.rs"] {
        let spec = format!("HEAD:{path}");
        assert_eq!(
            git(&f, f.path(), &["rev-parse", &spec]),
            git(&f, &clone, &["rev-parse", &spec])
        );
    }
    let gone = Command::new("git")
        .args(["cat-file", "-e", "HEAD:src/old.rs"])
        .current_dir(f.path())
        .envs(f.env())
        .status()
        .is_ok_and(|s| s.success());
    assert!(!gone);
}

#[test]
fn resume_goes_on_after_a_stop() {
    if !pwsh() {
        return;
    }
    let f = Fixture::greeter(false);
    let flag = f.outside().join("fail-gate");
    std::fs::create_dir_all(f.outside()).unwrap_or_else(|e| panic!("{e}"));
    std::fs::write(&flag, "").unwrap_or_else(|e| panic!("{e}"));
    let gate = format!(
        "$ref = if (Test-Path '{}') {{ 'refs/heads/none' }} else {{ 'HEAD' }}; git rev-parse -q --verify $ref | Out-Null; $gate = $LASTEXITCODE; \"gate exit code: $gate\"",
        flag.display()
    );
    let (_, base) = scratch(&f, &gate);
    let range = format!("{base}..HEAD");
    let plan = plan_path();
    let args = ["generate", &range, "--scratch", STEM, "-o", &plan];
    let (code, out) = planrun(&f, f.path(), &args);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("the run stopped"), "{out}");
    assert!(!f.path().join(&plan).exists());
    std::fs::remove_file(&flag).unwrap_or_else(|e| panic!("{e}"));
    let (code, out) = planrun(&f, f.path(), &[&args[..], &["--resume"]].concat());
    assert_eq!(code, 0, "{out}");
    let text = std::fs::read_to_string(f.path().join(&plan)).unwrap_or_else(|e| panic!("{e}"));
    assert!(text.contains(" verified=yes "), "{text}");
}

#[test]
fn a_draft_is_not_run_and_fails_check() {
    if !pwsh() {
        return;
    }
    let f = Fixture::greeter(false);
    let (_, base) = scratch(&f, GATE);
    let range = format!("{base}..HEAD");
    let plan = plan_path();
    let (code, out) = planrun(
        &f,
        f.path(),
        &[
            "generate",
            &range,
            "--scratch",
            STEM,
            "-o",
            &plan,
            "--no-replay",
        ],
    );
    assert_eq!(code, 0, "{out}");
    let (code, out) = planrun(&f, f.path(), &["check", &plan]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("unverified-plan"), "{out}");
    let (code, out) = planrun(&f, f.path(), &["check", &plan, "--draft"]);
    assert_eq!(code, 0, "{out}");
}
