//! `planrun generate` end to end (D105): a scratch, two task commits, the prose file; the plan
//! it writes runs unattended to the same blobs; `--resume` goes on after a stop; a failing
//! script's output is kept in the scratch (D118); a `--no-replay` draft fails `check`. Skipped
//! without pwsh, unless `PLANRUN_REQUIRE_SHELLS` is set (D63).

#[path = "../../../tests/support/fixture.rs"]
mod fixture;

use std::ffi::OsString;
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
    planrun_env(f, dir, args, &[])
}

/// [`planrun`] with the variables `extra` set over the fixture's.
fn planrun_env(
    f: &Fixture,
    dir: &Path,
    args: &[&str],
    extra: &[(&str, OsString)],
) -> (i32, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_planrun"))
        .args(args)
        .current_dir(dir)
        .envs(f.env())
        .env("PLANRUN_CONFIG_DIR", f.outside().join("no-config"))
        .envs(extra.iter().map(|(k, v)| (*k, v)))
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
    scratch_in(f, gate, &f.scratch_area(), &[])
}

/// [`scratch`] in the scratch area `area`, which `extra` selects.
fn scratch_in(
    f: &Fixture,
    gate: &str,
    area: &Path,
    extra: &[(&str, OsString)],
) -> (PathBuf, String) {
    let (code, out) = planrun_env(f, f.path(), &["scratch", "new", STEM], extra);
    assert_eq!(code, 0, "{out}");
    let name = f
        .path()
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let dir = area.join(format!("{name}-{STEM}"));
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
    assert_eq!(
        runs(&f.scratch_area()),
        Some(0),
        "D114: the run folder is removed"
    );
    assert!(
        kept(&f.scratch_area()).is_empty(),
        "D118: a passing run keeps nothing"
    );
    assert!(!out.contains("\"kept\""), "{out}");
    assert_eq!(
        worktrees(&f, &clone),
        1,
        "D114: the run's worktree is pruned"
    );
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
fn a_zero_commit_plan_generates_and_checks() {
    if !pwsh() {
        return;
    }
    let f = Fixture::greeter(false);
    let (code, out) = planrun(&f, f.path(), &["scratch", "new", STEM]);
    assert_eq!(code, 0, "{out}");
    let name = f
        .path()
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let dir = f.scratch_area().join(format!("{name}-{STEM}"));
    let head = git(&f, &dir.join("clone"), &["rev-parse", "HEAD"]);
    let prose = r#"title = "Greeter — release"
goal = "Release it."
intro = "No code."

[tasks."P2-T1"]
commit = false
title = "look"
goal = "Look at the page."
pre = "Open the page by hand."
verify = "none: a look"

[tasks."P2-T2"]
commit = false
title = "say"
goal = "Say it."
commands = [["Say", "\"released\""], ["Tag", "git tag v0"]]
skip = [{ command = 1, reason = "the tag is pushed with the release" }]
"#;
    std::fs::write(dir.join("prose.toml"), prose).unwrap_or_else(|e| panic!("{e}"));
    let range = format!("{head}..{head}");
    let plan = plan_path();
    let (code, out) = planrun(
        &f,
        f.path(),
        &["generate", &range, "--scratch", STEM, "-o", &plan],
    );
    assert_eq!(code, 0, "{out}");
    let text = std::fs::read_to_string(f.path().join(&plan)).unwrap_or_else(|e| panic!("{e}"));
    assert!(text.contains("### P2-T1: look\n"), "{text}");
    assert!(text.contains("released"), "{text}");
    assert!(
        text.contains("- P2-T2, command 2: the tag is pushed with the release"),
        "{text}"
    );
    let (code, out) = planrun(&f, f.path(), &["check", &plan]);
    assert_eq!(code, 0, "{out}");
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
    // D114: a failed run's folder goes by default, and its path is printed.
    let (code, out) = planrun(&f, f.path(), &args);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("the run stopped"), "{out}");
    assert!(out.contains("removed the run folder"), "{out}");
    assert_eq!(runs(&f.scratch_area()), Some(0), "{out}");
    // D118: the failing gate's full output is kept beside the clone, and named.
    let first = kept(&f.scratch_area());
    let [file] = &first[..] else {
        panic!("{first:?}\n{out}");
    };
    assert!(
        out.contains(&format!("planrun: kept {}", file.display())),
        "{out}"
    );
    let text = std::fs::read_to_string(file).unwrap_or_else(|e| panic!("{e}"));
    assert!(text.starts_with("planrun "), "{text}");
    assert!(text.contains(&format!(", scratch {STEM}, run ")), "{text}");
    assert!(text.contains("\ntask P1-T2, step "), "{text}");
    assert!(text.contains("\n---\ngate exit code: 1\n"), "{text}");
    let (code, out) = planrun(&f, f.path(), &[&args[..], &["--resume"]].concat());
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("--keep-run"), "{out}");
    // With --keep-run it stays for --resume, which removes it once the run passed.
    let keep = [&args[..], &["--keep-run", "--json"]].concat();
    let (code, out) = planrun(&f, f.path(), &keep);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("kept the run folder"), "{out}");
    let both = kept(&f.scratch_area());
    assert_eq!(both.len(), 2, "{both:?}");
    let json =
        serde_json::to_string(&both[1].display().to_string()).unwrap_or_else(|e| panic!("{e}"));
    assert!(out.contains(&format!("\"kept\":[{json}]")), "{out}");
    assert_eq!(runs(&f.scratch_area()), Some(1), "{out}");
    assert!(!f.path().join(&plan).exists());
    std::fs::remove_file(&flag).unwrap_or_else(|e| panic!("{e}"));
    let (code, out) = planrun(&f, f.path(), &[&args[..], &["--resume"]].concat());
    assert_eq!(code, 0, "{out}");
    let text = std::fs::read_to_string(f.path().join(&plan)).unwrap_or_else(|e| panic!("{e}"));
    assert!(text.contains(" verified=yes "), "{text}");
    assert_eq!(runs(&f.scratch_area()), Some(0), "{out}");
    // D118: a passing resume removes no kept file, and keeps none of its own.
    assert_eq!(kept(&f.scratch_area()), both, "{out}");
    assert!(!out.contains("planrun: kept "), "{out}");
}

#[test]
fn a_destructive_command_is_refused_before_the_run() {
    if !pwsh() {
        return;
    }
    let f = Fixture::greeter(false);
    let (clone, base) = scratch(&f, GATE);
    let prose_path = clone.with_file_name("prose.toml");
    let prose = std::fs::read_to_string(&prose_path).unwrap_or_else(|e| panic!("{e}"));
    let prose = prose.replacen(
        "commands = [[\"Gate\", \"git status",
        "commands = [[\"Clean\", \"Remove-Item -Recurse -Force target\"], [\"Gate\", \"git status",
        1,
    ) + "\n[[tasks.\"P1-T2\".derived]]\nrun = \"[IO.File]::WriteAllBytes('src/old.rs', @())\"\npaths = [\"src/old.rs\"]\n";
    std::fs::write(&prose_path, prose).unwrap_or_else(|e| panic!("{e}"));
    let range = format!("{base}..HEAD");
    let plan = plan_path();
    let args = ["generate", &range, "--scratch", STEM, "-o", &plan, "--json"];
    let (code, out) = planrun(&f, f.path(), &args);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("\"code\":\"needs-question\""), "{out}");
    assert!(out.contains("2 commands would stop the run"), "{out}");
    assert!(out.contains("P1-T1, step "), "{out}");
    assert!(out.contains("[io.file]::WriteAllBytes("), "{out}");
    // D119: nothing ran: no run folder was made and no output was kept.
    assert_eq!(runs(&f.scratch_area()), None, "{out}");
    assert!(kept(&f.scratch_area()).is_empty(), "{out}");
    // The prose file skips one; the other still stops the run before it starts.
    let prose = std::fs::read_to_string(&prose_path).unwrap_or_else(|e| panic!("{e}"));
    let prose = prose.replacen(
        "goal = \"The greet module.\"\n",
        "goal = \"The greet module.\"\nskip = [{ command = 0, reason = \"no target in the fixture\" }]\n",
        1,
    );
    std::fs::write(&prose_path, prose).unwrap_or_else(|e| panic!("{e}"));
    let (code, out) = planrun(&f, f.path(), &args);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("1 command would stop the run"), "{out}");
    assert!(!out.contains("P1-T1, step "), "{out}");
}

#[test]
fn every_file_plan_text_cannot_carry_is_refused_at_once() {
    if !pwsh() {
        return;
    }
    let f = Fixture::greeter(false);
    let (clone, base) = scratch(&f, GATE);
    // D123: control characters and binary content are planrun's derived steps; what is left
    // to refuse is size.
    let big = vec![b'a'; (1 << 20) + 1];
    let files: [(&str, &[u8]); 4] = [
        ("big.bin", &big),
        ("crlf.txt", b"one\r\ntwo\r\n"),
        ("huge.txt", &big),
        ("tab.txt", b"a\tb\n"),
    ];
    for (name, bytes) in files {
        std::fs::write(clone.join(name), bytes).unwrap_or_else(|e| panic!("{e}"));
    }
    git(&f, &clone, &["add", "-A"]);
    git(&f, &clone, &["commit", "-q", "-m", "P1-T3: fixtures"]);
    let prose_path = clone.with_file_name("prose.toml");
    let prose = std::fs::read_to_string(&prose_path).unwrap_or_else(|e| panic!("{e}"));
    let prose = format!(
        "{prose}\n[tasks.\"P1-T3\"]\ngoal = \"Fixtures.\"\ncommands = [[\"Gate\", {GATE:?}]]\n"
    );
    std::fs::write(&prose_path, prose).unwrap_or_else(|e| panic!("{e}"));
    let range = format!("{base}..HEAD");
    let plan = plan_path();
    let (code, out) = planrun(
        &f,
        f.path(),
        &["generate", &range, "--scratch", STEM, "-o", &plan],
    );
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("error[unwritable-content]: 2 files cannot be written"),
        "{out}"
    );
    let at = |needle: &str| {
        out.find(needle)
            .unwrap_or_else(|| panic!("{needle}: {out}"))
    };
    let bin = at("P1-T3 big.bin: larger than 1 MiB");
    let huge = at("P1-T3 huge.txt: larger than 1 MiB");
    assert!(bin < huge, "{out}");
    assert!(
        !out.contains("tab.txt") && !out.contains("crlf.txt"),
        "{out}"
    );
    assert_eq!(runs(&f.scratch_area()), None, "{out}");
}

#[test]
fn the_scratch_resolves_from_its_clone_and_from_outside_a_repository() {
    if !pwsh() {
        return;
    }
    let f = Fixture::greeter(false);
    let (clone, base) = scratch(&f, GATE);
    let range = format!("{base}..HEAD");
    let plan = f.outside().join("plan.md");
    let plan = plan.to_string_lossy().into_owned();
    let args = [
        "generate",
        &range,
        "--scratch",
        STEM,
        "-o",
        &plan,
        "--no-replay",
    ];
    // D121: from a folder of the scratch's clone, the clone's scratch.
    std::fs::create_dir_all(f.outside()).unwrap_or_else(|e| panic!("{e}"));
    let (code, out) = planrun(&f, &clone.join("src"), &args);
    assert_eq!(code, 0, "{out}");
    // From outside any repository, the one scratch that names the stem.
    let (code, out) = planrun(&f, &f.outside(), &args);
    assert_eq!(code, 0, "{out}");
    let (code, out) = planrun(
        &f,
        &f.outside(),
        &["generate", &range, "--scratch", "p9-none", "-o", &plan],
    );
    assert_eq!(code, 2, "{out}");
    assert!(
        out.contains("no scratch for `p9-none`; make it in the origin repository"),
        "{out}"
    );
    // From the clone, another stem is refused by name.
    let (code, out) = planrun(
        &f,
        &clone,
        &["generate", &range, "--scratch", "p9-none", "-o", &plan],
    );
    assert_eq!(code, 2, "{out}");
    assert!(
        out.contains(&format!("the scratch clone of `{STEM}`, not of `p9-none`")),
        "{out}"
    );
}

/// A gate that fails while `flag` exists: the flag is outside the tree, so the task's
/// fingerprint does not change with it.
fn flag_gate(flag: &Path) -> String {
    format!(
        "$ref = if (Test-Path '{}') {{ 'refs/heads/none' }} else {{ 'HEAD' }}; git rev-parse -q --verify $ref | Out-Null; $gate = $LASTEXITCODE; \"gate exit code: $gate\"",
        flag.display()
    )
}

/// The scratch's ledger (D122), or "" without one.
fn ledger(area: &Path) -> String {
    std::fs::read_to_string(area.join(format!("repo-{STEM}")).join("ledger.json"))
        .unwrap_or_default()
}

#[test]
fn the_ledger_reuses_what_passed_in_a_failed_run() {
    if !pwsh() {
        return;
    }
    let f = Fixture::greeter(false);
    let flag = f.outside().join("fail-t2");
    std::fs::create_dir_all(f.outside()).unwrap_or_else(|e| panic!("{e}"));
    std::fs::write(&flag, "").unwrap_or_else(|e| panic!("{e}"));
    let (_, base) = scratch(&f, &flag_gate(&flag));
    let range = format!("{base}..HEAD");
    let plan = plan_path();
    let args = ["generate", &range, "--scratch", STEM, "-o", &plan, "--json"];
    let (code, out) = planrun(&f, f.path(), &args);
    assert_eq!(code, 1, "{out}");
    let book = ledger(&f.scratch_area());
    assert!(book.contains("\"task\": \"P1-T1\""), "{book}");
    assert!(!book.contains("\"task\": \"P1-T2\""), "{book}");
    // D122: the kept header says the run was fresh.
    let first = kept(&f.scratch_area());
    let text = std::fs::read_to_string(&first[0]).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        text.lines().next().is_some_and(|l| l.ends_with(" (fresh)")),
        "{text}"
    );
    // The fix needs no --since: the ledger holds P1-T1, and the run starts at P1-T2.
    std::fs::remove_file(&flag).unwrap_or_else(|e| panic!("{e}"));
    let (code, out) = planrun(&f, f.path(), &args);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("\"reused\":1,\"reused_from\":\"ledger\""),
        "{out}"
    );
    assert!(
        out.contains("an earlier run of this scratch; the run starts at P1-T2"),
        "{out}"
    );
    let text = std::fs::read_to_string(f.path().join(&plan)).unwrap_or_else(|e| panic!("{e}"));
    assert!(text.contains(" reused=1 "), "{text}");
    assert!(
        text.contains("Tasks P1-T1 to P1-T1 are unchanged since an earlier run of this scratch ("),
        "{text}"
    );
    git(&f, f.path(), &["add", "--", &plan]);
    git(&f, f.path(), &["commit", "-q", "-m", "the plan"]);
    let (code, out) = planrun(&f, f.path(), &["run", &plan, "--auto", "read,build,modify"]);
    assert_eq!(code, 0, "{out}");
    // Every task passed: the next generate runs nothing; --fresh runs every task.
    let other = format!("docs/plans/{STEM}-again.md");
    let again = [
        "generate",
        &range,
        "--scratch",
        STEM,
        "-o",
        &other,
        "--json",
    ];
    let (code, out) = planrun(&f, f.path(), &again);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("\"reused\":2,\"reused_from\":\"ledger\""),
        "{out}"
    );
    assert!(
        out.contains("every task is unchanged since an earlier run of this scratch"),
        "{out}"
    );
    let (code, out) = planrun(&f, f.path(), &[&again[..], &["--fresh"]].concat());
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("\"reused\":0,\"devready\""), "{out}");
}

#[test]
fn a_task_that_failed_is_not_reused() {
    if !pwsh() {
        return;
    }
    let f = Fixture::greeter(false);
    std::fs::create_dir_all(f.outside()).unwrap_or_else(|e| panic!("{e}"));
    let t1 = f.outside().join("fail-t1");
    let t2 = f.outside().join("fail-t2");
    let (clone, base) = scratch(&f, &flag_gate(&t2));
    let prose_path = clone.with_file_name("prose.toml");
    let prose = std::fs::read_to_string(&prose_path).unwrap_or_else(|e| panic!("{e}"));
    let t1_line = format!("commands = [[\"Gate\", {:?}]]", flag_gate(&t1));
    let prose = prose.replacen(
        "commands = [[\"Gate\", \"git status --porcelain | Out-Null; $gate = $LASTEXITCODE; \\\"gate exit code: $gate\\\"\"]]",
        &t1_line,
        1,
    );
    assert!(prose.contains(&t1_line), "{prose}");
    std::fs::write(&prose_path, prose).unwrap_or_else(|e| panic!("{e}"));
    let range = format!("{base}..HEAD");
    let plan = plan_path();
    let args = ["generate", &range, "--scratch", STEM, "-o", &plan, "--json"];
    std::fs::write(&t2, "").unwrap_or_else(|e| panic!("{e}"));
    let (code, out) = planrun(&f, f.path(), &args);
    assert_eq!(code, 1, "{out}");
    assert!(ledger(&f.scratch_area()).contains("\"task\": \"P1-T1\""));
    // The same P1-T1 now fails: its record goes, though its fingerprint is the same.
    std::fs::write(&t1, "").unwrap_or_else(|e| panic!("{e}"));
    let (code, out) = planrun(&f, f.path(), &[&args[..], &["--fresh"]].concat());
    assert_eq!(code, 1, "{out}");
    assert!(!ledger(&f.scratch_area()).contains("\"task\": \"P1-T1\""));
    std::fs::remove_file(&t1).unwrap_or_else(|e| panic!("{e}"));
    std::fs::remove_file(&t2).unwrap_or_else(|e| panic!("{e}"));
    let (code, out) = planrun(&f, f.path(), &args);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("\"reused\":0,\"devready\""), "{out}");
}

#[test]
fn control_characters_and_binary_files_are_planruns_derived_steps() {
    if !pwsh() {
        return;
    }
    let f = Fixture::greeter(false);
    let (clone, base) = scratch(&f, GATE);
    let files: [(&str, &[u8]); 3] = [
        (
            "fixtures/run-tty.txt",
            b"PLAY ***\r\n\x1b[0;32mok\x1b[0m\r\n",
        ),
        (
            "fixtures/logo.bin",
            &[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0xff],
        ),
        ("fixtures/plain.txt", b"plain\n"),
    ];
    std::fs::create_dir_all(clone.join("fixtures")).unwrap_or_else(|e| panic!("{e}"));
    for (name, bytes) in files {
        std::fs::write(clone.join(name), bytes).unwrap_or_else(|e| panic!("{e}"));
    }
    std::fs::write(clone.join(".gitattributes"), "fixtures/** -text\n")
        .unwrap_or_else(|e| panic!("{e}"));
    git(&f, &clone, &["add", "-A"]);
    git(&f, &clone, &["commit", "-q", "-m", "P1-T3: fixtures"]);
    let prose_path = clone.with_file_name("prose.toml");
    let prose = std::fs::read_to_string(&prose_path).unwrap_or_else(|e| panic!("{e}"));
    let prose = format!(
        "{prose}\n[tasks.\"P1-T3\"]\ngoal = \"Fixtures.\"\ncommands = [[\"Gate\", {GATE:?}]]\n"
    );
    std::fs::write(&prose_path, prose).unwrap_or_else(|e| panic!("{e}"));
    let range = format!("{base}..HEAD");
    let plan = plan_path();
    let (code, out) = planrun(
        &f,
        f.path(),
        &["generate", &range, "--scratch", STEM, "-o", &plan],
    );
    assert_eq!(code, 0, "{out}");
    let text = std::fs::read_to_string(f.path().join(&plan)).unwrap_or_else(|e| panic!("{e}"));
    assert!(text.contains(" verified=yes "), "{text}");
    assert!(
        text.contains("- Generated `fixtures/run-tty.txt` (blob `"),
        "{text}"
    );
    assert!(
        text.contains("- Generated `fixtures/logo.bin` (blob `"),
        "{text}"
    );
    assert!(
        text.contains("holds control characters (CR, ESC)"),
        "{text}"
    );
    assert!(text.contains("PLAY ***<CR>"), "{text}");
    assert!(text.contains("is binary (9 bytes)"), "{text}");
    assert!(!text.contains('\r') && !text.contains('\u{1b}'));
    git(&f, f.path(), &["add", "--", &plan]);
    git(&f, f.path(), &["commit", "-q", "-m", "the plan"]);
    let (code, out) = planrun(&f, f.path(), &["run", &plan, "--auto", "read,build,modify"]);
    assert_eq!(code, 0, "{out}");
    let got =
        std::fs::read(f.path().join("fixtures/run-tty.txt")).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(got, files[0].1);
    let got = std::fs::read(f.path().join("fixtures/logo.bin")).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(got, files[1].1);
}

/// The files in the scratch's `kept/`, by name (D118).
fn kept(area: &Path) -> Vec<PathBuf> {
    let dir = area.join(format!("repo-{STEM}")).join("kept");
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    files.sort();
    files
}

/// How many run folders the fixture's scratch for [`STEM`] holds under `r/` (D113, D114);
/// `None` without `r/`.
fn runs(area: &Path) -> Option<usize> {
    let dir = area.join(format!("repo-{STEM}")).join("r");
    std::fs::read_dir(dir).ok().map(|d| d.count())
}

/// How many worktrees the clone has registered, its own included.
fn worktrees(f: &Fixture, clone: &Path) -> usize {
    git(f, clone, &["worktree", "list", "--porcelain"])
        .lines()
        .filter(|l| l.starts_with("worktree "))
        .count()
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

#[test]
fn since_reuses_the_unchanged_leading_task_after_a_fixup() {
    if !pwsh() {
        return;
    }
    let f = Fixture::greeter(false);
    let (clone, base) = scratch(&f, GATE);
    let range = format!("{base}..HEAD");
    let plan = plan_path();
    let args = ["generate", &range, "--scratch", STEM, "-o", &plan];
    let (code, out) = planrun(&f, f.path(), &args);
    assert_eq!(code, 0, "{out}");
    std::fs::write(clone.join("NOTES.txt"), "notes\n").unwrap_or_else(|e| panic!("{e}"));
    git(&f, &clone, &["add", "-A"]);
    git(&f, &clone, &["commit", "-q", "--amend", "--no-edit"]);
    let (code, out) = planrun(
        &f,
        f.path(),
        &[&args[..], &["--since", &plan, "--json"]].concat(),
    );
    assert_eq!(code, 0, "{out}");
    // D122: `--since` wins over the ledger, which holds both tasks of the first run.
    assert!(
        out.contains("\"reused\":1,\"reused_from\":\"since\""),
        "{out}"
    );
    let text = std::fs::read_to_string(f.path().join(&plan)).unwrap_or_else(|e| panic!("{e}"));
    assert!(text.contains(" reused=1 "), "{text}");
    assert!(text.contains("- Create `NOTES.txt` (blob `"), "{text}");
    git(&f, f.path(), &["add", "--", &plan]);
    git(&f, f.path(), &["commit", "-q", "-m", "the plan"]);
    let (code, out) = planrun(&f, f.path(), &["run", &plan, "--auto", "read,build,modify"]);
    assert_eq!(code, 0, "{out}");
}

/// A module named DevReady with a `replace` that rewrites the files of `-Path` with `-All`.
const MODULE: &str = r#"function replace {
    param([string]$Old, [string]$New, [string]$Path, [switch]$All, [switch]$DryRun)
    $files = if (Test-Path $Path -PathType Leaf) { Get-Item $Path } else { Get-ChildItem $Path -Recurse -File }
    foreach ($file in $files) {
        $text = [IO.File]::ReadAllText($file.FullName)
        if ($All -and $text.Contains($Old)) {
            [IO.File]::WriteAllText($file.FullName, $text.Replace($Old, $New))
            "wrote $($file.Name)"
        }
    }
}
"#;

#[test]
fn a_devready_replace_is_one_derived_step_that_runs_unattended() {
    if !pwsh() {
        return;
    }
    let f = Fixture::greeter(false);
    let modules = f.outside().join("modules");
    std::fs::create_dir_all(modules.join("DevReady")).unwrap_or_else(|e| panic!("{e}"));
    std::fs::write(modules.join("DevReady").join("DevReady.psm1"), MODULE)
        .unwrap_or_else(|e| panic!("{e}"));
    let sep = if cfg!(windows) { ";" } else { ":" };
    let inherited = std::env::var("PSModulePath").unwrap_or_default();
    let module_path = format!("{}{sep}{inherited}", modules.display());
    let (code, out) = planrun_with(&f, f.path(), &["scratch", "new", STEM], &module_path);
    assert_eq!(code, 0, "{out}");
    let name = f
        .path()
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let dir = f.scratch_area().join(format!("{name}-{STEM}"));
    let clone = dir.join("clone");
    let base = git(&f, &clone, &["rev-parse", "HEAD"]);
    let command = "replace 'greeting' 'salute' -Path src/lib.rs -All";
    let ran = Command::new("pwsh")
        .args([
            "-NoProfile",
            "-Command",
            &format!("Import-Module DevReady; {command}"),
        ])
        .current_dir(&clone)
        .envs(f.env())
        .env("PSModulePath", &module_path)
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(
        ran.status.success(),
        "{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    git(&f, &clone, &["add", "-A"]);
    git(
        &f,
        &clone,
        &["commit", "-q", "-m", "P1-T1: rename greeting"],
    );
    let prose = format!(
        r#"title = "Greeter — rename"
goal = "Rename greeting."
intro = "**Base:** the fixture."

[tasks."P1-T1"]
goal = "Rename greeting to salute."
commands = [["Gate", {GATE:?}]]

[[tasks."P1-T1".derived]]
run = {command:?}
paths = ["src/lib.rs"]
"#
    );
    std::fs::write(dir.join("prose.toml"), prose).unwrap_or_else(|e| panic!("{e}"));
    let range = format!("{base}..HEAD");
    let plan = plan_path();
    let (code, out) = planrun_with(
        &f,
        f.path(),
        &["generate", &range, "--scratch", STEM, "-o", &plan],
        &module_path,
    );
    assert_eq!(code, 0, "{out}");
    let text = std::fs::read_to_string(f.path().join(&plan)).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        text.contains("Import-Module DevReady\nreplace 'greeting' 'salute'"),
        "{text}"
    );
    assert!(text.contains("- Generated `src/lib.rs` (blob `"), "{text}");
    assert!(!text.contains("File `src/lib.rs`"), "{text}");
    git(&f, f.path(), &["add", "--", &plan]);
    git(&f, f.path(), &["commit", "-q", "-m", "the plan"]);
    let (code, out) = planrun_with(
        &f,
        f.path(),
        &["run", &plan, "--auto", "read,build,modify"],
        &module_path,
    );
    assert_eq!(code, 0, "{out}");
    assert_eq!(
        git(&f, f.path(), &["rev-parse", "HEAD:src/lib.rs"]),
        git(&f, &clone, &["rev-parse", "HEAD:src/lib.rs"])
    );
}

/// [`planrun`] with `PSModulePath` set.
fn planrun_with(f: &Fixture, dir: &Path, args: &[&str], module_path: &str) -> (i32, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_planrun"))
        .args(args)
        .current_dir(dir)
        .envs(f.env())
        .env("PLANRUN_CONFIG_DIR", f.outside().join("no-config"))
        .env("PSModulePath", module_path)
        .stdin(Stdio::null())
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    (output.status.code().unwrap_or(-1), text)
}

/// D110: `generate` runs its plan through planrun-exec, not through `planrun run`, so Claude
/// Code's `CLAUDECODE` does not stop it.
#[test]
fn generate_runs_under_claude_code() {
    if !pwsh() {
        return;
    }
    let f = Fixture::greeter(false);
    let (_, base) = scratch(&f, GATE);
    let range = format!("{base}..HEAD");
    let plan = plan_path();
    let output = Command::new(env!("CARGO_BIN_EXE_planrun"))
        .args(["generate", &range, "--scratch", STEM, "-o", &plan, "--json"])
        .current_dir(f.path())
        .envs(f.env())
        .env("PLANRUN_CONFIG_DIR", f.outside().join("no-config"))
        .env("CLAUDECODE", "1")
        .stdin(Stdio::null())
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    assert_eq!(output.status.code(), Some(0), "{text}");
    assert!(text.contains("\"ok\":true"), "{text}");
}

/// D113: under the default scratch root (`%LOCALAPPDATA%\planrun\scratch`, padded here so the
/// lengths are known), the run's worktree sits beside the clone. A tracked path that puts the
/// worktree's longest file at 236 characters runs; in the layout before D113 (inside
/// `clone\.git`) the same file would have been at 262, past Windows' 260.
#[cfg(windows)]
#[test]
fn the_default_root_runs_a_long_tracked_path_beside_the_clone() {
    if !pwsh() {
        return;
    }
    let f = Fixture::greeter(false);
    let (area, extra) = default_root(&f);
    let long = long_path(&f, &area, 236);
    f.write(&long, b"long\n");
    f.git(&["add", "-A"]);
    f.git(&["commit", "-q", "-m", "a long path"]);
    let (_, base) = scratch_in(&f, GATE, &area, &extra);
    let range = format!("{base}..HEAD");
    let plan = plan_path();
    let args = ["generate", &range, "--scratch", STEM, "-o", &plan, "--json"];
    let (code, out) = planrun_env(&f, f.path(), &args, &extra);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("\"ok\":true"), "{out}");
    let before = area
        .join(format!("repo-{STEM}"))
        .join("clone")
        .join(".git")
        .join("planrun");
    // The run went beside the clone and was removed when it ended (D114).
    assert_eq!(runs(&area), Some(0), "no emptied r/ beside the clone");
    assert!(
        !before.join("generate").exists(),
        "the run is still inside the clone"
    );
}

/// D113: one character more than the budget allows is refused before any worktree is made, with
/// one error that names `PLANRUN_SCRATCH_DIR`.
#[cfg(windows)]
#[test]
fn the_default_root_refuses_a_path_past_the_budget_up_front() {
    if !pwsh() {
        return;
    }
    let f = Fixture::greeter(false);
    let (area, extra) = default_root(&f);
    let long = long_path(&f, &area, 241);
    f.write(&long, b"long\n");
    f.git(&["add", "-A"]);
    f.git(&["commit", "-q", "-m", "a long path"]);
    let (_, base) = scratch_in(&f, GATE, &area, &extra);
    let range = format!("{base}..HEAD");
    let plan = plan_path();
    let args = ["generate", &range, "--scratch", STEM, "-o", &plan, "--json"];
    let (code, out) = planrun_env(&f, f.path(), &args, &extra);
    assert_ne!(code, 0, "{out}");
    assert!(out.contains("path-too-long"), "{out}");
    assert!(out.contains("241 characters"), "{out}");
    assert!(out.contains("PLANRUN_SCRATCH_DIR"), "{out}");
    assert!(
        !area.join(format!("repo-{STEM}")).join("r").exists(),
        "a run folder was made"
    );
    assert!(!f.path().join(&plan).exists(), "a plan was written");
}

/// The default scratch root under a `LOCALAPPDATA` of the fixture's own (D99), with
/// `PLANRUN_SCRATCH_DIR` blanked (empty counts as unset).
#[cfg(windows)]
fn default_root(f: &Fixture) -> (PathBuf, Vec<(&'static str, OsString)>) {
    let local = f.outside().join("AppData-Local");
    let area = local.join("planrun").join("scratch");
    let extra = vec![
        ("LOCALAPPDATA", local.into_os_string()),
        ("PLANRUN_SCRATCH_DIR", OsString::new()),
    ];
    (area, extra)
}

/// A tracked path whose file sits `total` characters deep in the run's worktree:
/// `<area>\repo-<stem>\r\<8 hex>\wt\<path>`.
#[cfg(windows)]
fn long_path(f: &Fixture, area: &Path, total: usize) -> String {
    assert_eq!(f.path().file_name().and_then(|n| n.to_str()), Some("repo"));
    // `\repo-<stem>`, then `\r`, `\<8 hex>` and `\wt`.
    let worktree = area.to_string_lossy().chars().count() + 6 + STEM.len() + 2 + 9 + 3;
    let length = total - worktree - 1;
    format!("deep/{}.md", "n".repeat(length - "deep/.md".len()))
}
