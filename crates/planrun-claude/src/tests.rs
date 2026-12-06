//! Whole hook runs: output, stderr and the log line, against a state folder and log of their own.

use std::path::PathBuf;
use std::time::Instant;

use super::*;

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn config(name: &str, capable: bool) -> (Config, Dir) {
    let dir =
        std::env::temp_dir().join(format!("planrun-claude-run-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let config = Config {
        log: dir.join("hooks.log"),
        state_dir: dir.join("state"),
        version: "9.8.7".to_owned(),
        rules: Rules::parse(r#"{"version":1,"contextLines":["planrun {version} is here."],"planRule":"Plans are generated."}"#)
            .unwrap_or_else(|e| panic!("{e}")),
        capable,
        started: Instant::now(),
    };
    (config, Dir(dir))
}

fn log_lines(config: &Config) -> Vec<Value> {
    std::fs::read_to_string(&config.log)
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{e}: {l}")))
        .collect()
}

#[test]
fn session_start_injects_the_lines_and_logs_context() {
    let (config, _dir) = config("start", true);
    let ran = run(
        &config,
        "session-start",
        None,
        &[],
        br#"{"session_id":"s1","hook_event_name":"SessionStart"}"#,
    );
    let out: Value = serde_json::from_str(&ran.stdout).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(out["hookSpecificOutput"]["hookEventName"], "SessionStart");
    assert_eq!(
        out["hookSpecificOutput"]["additionalContext"],
        "planrun 9.8.7 is here.\nPlans are generated."
    );
    assert_eq!(ran.stderr, "");
    let log = log_lines(&config);
    assert_eq!(log.len(), 1);
    assert_eq!(log[0]["decision"], "context");
    assert_eq!(log[0]["hook"], "session-start");
    assert_eq!(log[0]["sid"], "s1");
    assert_eq!(log[0]["v"], "9.8.7");
}

#[test]
fn without_the_capability_nothing_is_injected_but_the_run_is_logged() {
    let (config, _dir) = config("incapable", false);
    let ran = run(&config, "session-start", None, &[], b"");
    assert_eq!(ran, Ran::default());
    assert_eq!(log_lines(&config)[0]["decision"], "none");
}

#[test]
fn an_unknown_hook_is_an_error_line_and_no_output() {
    let (config, _dir) = config("unknown", true);
    let ran = run(&config, "future-hook", Some("x"), &[], b"{}");
    assert_eq!(ran.stdout, "");
    assert_eq!(ran.stderr, "planrun hook: unknown hook `future-hook`\n");
    let log = log_lines(&config);
    assert_eq!(log[0]["decision"], "error");
    assert_eq!(log[0]["arg"], "x");
}

#[test]
fn unknown_arguments_are_logged_once_per_session() {
    let (config, _dir) = config("args", true);
    let ignored = ["--future-flag".to_owned(), "x".to_owned()];
    let payload = br#"{"session_id":"s2","hook_event_name":"PreToolUse","tool_use_id":"t1"}"#;
    let ran = run(&config, "pre-edit", None, &ignored, payload);
    assert_eq!(ran, Ran::default());
    let later = br#"{"session_id":"s2","hook_event_name":"PreToolUse","tool_use_id":"t2"}"#;
    run(&config, "pre-edit", None, &ignored, later);
    let log = log_lines(&config);
    let notes: Vec<&Value> = log.iter().filter(|l| l["rule"] == "unknown-args").collect();
    assert_eq!(notes.len(), 1, "{log:?}");
    assert_eq!(notes[0]["decision"], "none");
    assert_eq!(notes[0]["arg"], "--future-flag x");
    assert_eq!(log.len(), 3);
}

#[test]
fn session_lines_fill_in_the_version() {
    let (config, _dir) = config("lines", false);
    let lines = session_lines(&config);
    assert_eq!(lines[0], "planrun 9.8.7 is here.");
}
