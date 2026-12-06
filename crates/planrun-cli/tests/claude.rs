//! `planrun claude` from the outside (D109): the hook path never fails on arguments it does not
//! know, and a build without the `conformance` feature ignores that feature's seams.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// A temporary folder for one test's log and state.
struct Temp(PathBuf);

impl Temp {
    fn new(name: &str) -> Temp {
        let dir =
            std::env::temp_dir().join(format!("planrun-claude-cli-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
        Temp(dir)
    }

    fn log(&self) -> PathBuf {
        self.0.join("hooks.log")
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn planrun(temp: &Temp, args: &[&str], stdin: &[u8], env: &[(&str, &Path)]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_planrun"))
        .args(args)
        .env("PLANRUN_HOOK_LOG", temp.log())
        .env("PLANRUN_HOOK_STATE_DIR", temp.0.join("state"))
        .envs(env.iter().map(|(k, v)| (*k, *v)))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("{e}"));
    if let Some(mut pipe) = child.stdin.take() {
        pipe.write_all(stdin).unwrap_or_else(|e| panic!("{e}"));
    }
    child.wait_with_output().unwrap_or_else(|e| panic!("{e}"))
}

/// Spec approval condition (2026-12-06): a flag a newer plugin passes, before or after the hook
/// name, never reaches clap; exit 0, nothing printed.
#[test]
fn unknown_arguments_exit_0_and_print_nothing() {
    let temp = Temp::new("args");
    for args in [
        &["claude", "hook", "pre-edit", "--future-flag", "x", "y"][..],
        &["--future-global", "claude", "hook", "pre-edit"][..],
    ] {
        let out = planrun(&temp, args, b"", &[]);
        assert_eq!(out.status.code(), Some(0), "{args:?}");
        assert!(
            out.stdout.is_empty(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stdout)
        );
        assert!(
            out.stderr.is_empty(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let log = std::fs::read_to_string(temp.log()).unwrap_or_default();
    assert_eq!(log.lines().count(), 4, "{log}");
    assert!(log.contains("\"rule\":\"unknown-args\""), "{log}");
}

/// Kit runtime-b.md: only the conformance build reads `PLANRUN_HOOK_RULES` and
/// `PLANRUN_HOOK_VERSION`; a release build keeps its own rules and version.
#[cfg(not(feature = "conformance"))]
#[test]
fn a_release_build_ignores_the_conformance_seams() {
    let temp = Temp::new("seams");
    let rules = temp.0.join("rules.json");
    std::fs::write(
        &rules,
        r#"{"version":1,"contextLines":["Fixture {version} is installed."]}"#,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let version = Path::new("9.9.9");
    let env = [
        ("PLANRUN_HOOK_RULES", rules.as_path()),
        ("PLANRUN_HOOK_VERSION", version),
    ];
    let out = planrun(&temp, &["claude", "context"], b"", &env);
    assert_eq!(out.status.code(), Some(0));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.starts_with("Plans are generated"), "{text}");
    assert!(!text.contains("Fixture"), "{text}");
    let payload = br#"{"session_id":"s","hook_event_name":"SessionStart"}"#;
    let out = planrun(&temp, &["claude", "hook", "session-start"], payload, &env);
    assert_eq!(out.status.code(), Some(0));
    let log = std::fs::read_to_string(temp.log()).unwrap_or_default();
    let want = format!("\"v\":\"{}\"", env!("CARGO_PKG_VERSION"));
    assert!(log.contains(&want), "{log}");
}

/// The kit's own pwsh tool, from the repository root; `None` (and a SKIPPED line) without pwsh,
/// unless `PLANRUN_REQUIRE_SHELLS` is set (D63).
fn kit(args: &[&str]) -> Option<(i32, String)> {
    let pwsh = Command::new("pwsh")
        .args(["-NoProfile", "-Command", "exit 0"])
        .status();
    if !pwsh.is_ok_and(|s| s.success()) {
        assert!(
            std::env::var_os("PLANRUN_REQUIRE_SHELLS").is_none(),
            "pwsh is required"
        );
        eprintln!("SKIPPED: no pwsh");
        return None;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = Command::new("pwsh")
        .args(["-NoProfile", "-File"])
        .arg(root.join("claude-kit/tools/Invoke-Kit.ps1"))
        .args(args)
        .current_dir(&root)
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    Some((output.status.code().unwrap_or(-1), text))
}

/// kit drift guard: the vendored kit matches its kit.json (never edited in place).
#[test]
fn the_vendored_kit_is_unmodified() {
    let Some((code, text)) = kit(&["verify", "-Path", "claude-kit"]) else {
        return;
    };
    assert_eq!(code, 0, "{text}");
}

/// kit drift guard: the audit passes C0-C9 (C3's generator check is the plugin's own drift test,
/// so the audit runs without `-Run`).
#[test]
fn the_kit_audit_passes() {
    let Some((code, text)) = kit(&["audit", "-Project", "."]) else {
        return;
    };
    assert_eq!(code, 0, "{text}");
    assert!(text.contains(" 0 fail"), "{text}");
}
