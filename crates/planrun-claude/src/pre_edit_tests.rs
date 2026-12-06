//! plan-gate with planrun's rules: cases M and N, the exceptions, deny-once and Edit texts.

use std::path::PathBuf;
use std::time::Instant;

use serde_json::json;

use super::*;
use crate::rules::{EMBEDDED, Rules};

struct Fx {
    dir: PathBuf,
    config: Config,
}

impl Drop for Fx {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn fx(name: &str) -> Fx {
    let dir =
        std::env::temp_dir().join(format!("planrun-claude-gate-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("repo/docs/plans")).unwrap_or_else(|e| panic!("{e}"));
    let config = Config {
        log: dir.join("hooks.log"),
        state_dir: dir.join("state"),
        version: "0.0.0".to_owned(),
        rules: Rules::parse(EMBEDDED).unwrap_or_else(|e| panic!("{e}")),
        capable: true,
        started: Instant::now(),
    };
    Fx { dir, config }
}

impl Fx {
    fn path(&self, rel: &str) -> String {
        self.dir
            .join("repo")
            .join(rel)
            .to_string_lossy()
            .into_owned()
    }

    fn write(&self, rel: &str, text: &str) {
        std::fs::write(self.path(rel), text).unwrap_or_else(|e| panic!("{e}"));
    }

    fn run(&self, payload: &Value) -> Outcome {
        run(&self.config, Some(payload))
    }
}

fn write(session: &str, path: &str, content: &str) -> Value {
    json!({"session_id": session, "hook_event_name": "PreToolUse", "tool_name": "Write",
           "tool_use_id": "t", "tool_input": {"file_path": path, "content": content}})
}

fn edit(session: &str, path: &str, old: &str, new: &str) -> Value {
    json!({"session_id": session, "hook_event_name": "PreToolUse", "tool_name": "Edit",
           "tool_use_id": "t", "tool_input": {"file_path": path, "old_string": old, "new_string": new}})
}

fn reason(outcome: &Outcome) -> String {
    let out: Value = serde_json::from_str(&outcome.stdout).unwrap_or_else(|e| panic!("{e}"));
    out["hookSpecificOutput"]["permissionDecisionReason"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

const MARKED: &str = "<!-- planrun-generate v1 format=assay -->\n# Plan\n";

#[test]
fn case_n_a_new_hand_written_plan_is_denied_once() {
    let f = fx("n");
    let plan = f.path("docs/plans/p9.md");
    let first = f.run(&write("s", &plan, "# Plan\n"));
    assert_eq!(first.decision, Decision::Deny);
    assert_eq!(first.rule.as_deref(), Some("plan-generated"));
    let text = reason(&first);
    assert!(text.starts_with("planrun: plans are generated"), "{text}");
    assert!(text.contains("planrun scratch new"), "{text}");
    let again = f.run(&write("s", &plan, "# Plan\n"));
    assert_eq!(
        (again.decision, again.stdout.as_str()),
        (Decision::Retry, "")
    );
    let other_session = f.run(&write("s2", &plan, "# Plan\n"));
    assert_eq!(other_session.decision, Decision::Deny);
}

#[test]
fn case_m_a_generated_plan_is_denied_wherever_it_is() {
    let f = fx("m");
    f.write("notes.md", MARKED);
    let path = f.path("notes.md");
    let out = f.run(&edit("s", &path, "# Plan", "# Plan!"));
    assert_eq!(out.decision, Decision::Deny);
    assert!(
        reason(&out).contains("written by planrun generate"),
        "{}",
        reason(&out)
    );
    let overwrite = f.run(&write("s2", &path, "# by hand\n"));
    assert_eq!(overwrite.decision, Decision::Deny);
}

#[test]
fn what_the_gate_lets_through() {
    let f = fx("allow");
    f.write("docs/plans/old.md", "# A hand-written plan\n");
    let cases = [
        // An existing hand-written plan (proposal 6.3: only a new one).
        edit("s", &f.path("docs/plans/old.md"), "A hand", "An old hand"),
        // A README under the plan globs.
        write("s", &f.path("docs/plans/README.md"), "# Plans\n"),
        // A new file that already carries the marker.
        write("s", &f.path("docs/plans/p10.md"), MARKED),
        // Not a plan path, not a generated plan.
        write("s", &f.path("src/lib.md"), "# x\n"),
        // No session id: deny-once cannot be kept.
        json!({"tool_name": "Write", "tool_input": {"file_path": f.path("docs/plans/p11.md"), "content": "x"}}),
        // An Edit whose old_string is not there fails by itself.
        edit("s", &f.path("docs/plans/old.md"), "missing", "x"),
    ];
    for payload in &cases {
        let out = f.run(payload);
        assert_eq!(out.decision, Decision::None, "{payload}");
        assert_eq!(out.stdout, "", "{payload}");
    }
}

#[test]
fn without_the_capability_nothing_is_denied() {
    let mut f = fx("incapable");
    f.config.capable = false;
    let out = f.run(&write("s", &f.path("docs/plans/p9.md"), "# Plan\n"));
    assert_eq!(out.decision, Decision::None);
}

#[test]
fn the_plan_globs_match_absolute_paths_in_any_case() {
    let rules = Rules::parse(EMBEDDED).unwrap_or_else(|e| panic!("{e}"));
    let gate = rules.plan_gate.unwrap_or_else(|| panic!("no plan gate"));
    let matches = |p: &str| gate.globs.iter().any(|g| g.is_match(p));
    assert!(matches("C:/Users/x/repo/docs/plans/p13.md"));
    assert!(matches("c:/x/Docs/Plans/P13.MD"));
    assert!(matches(
        "/home/x/repo/docs/superpowers/plans/2026-12-06-kit.md"
    ));
    assert!(matches("/w/other/plans/a.md"));
    assert!(!matches("/w/docs/plans/sub/a.md"));
    assert!(!matches("/w/docs/plans.md"));
}

#[test]
fn after_tool_applies_edits_in_order_over_lf() {
    let f = fx("edits");
    f.write("a.md", "one\r\ntwo\r\ntwo\r\n");
    let path = f.path("a.md");
    let multi = json!({"file_path": path, "edits": [
        {"old_string": "one\r\n", "new_string": "1\n"},
        {"old_string": "two", "new_string": "2", "replace_all": true}
    ]});
    assert_eq!(
        after_tool("MultiEdit", &multi, &path).as_deref(),
        Some("1\n2\n2\n")
    );
    let single = json!({"file_path": path, "old_string": "two", "new_string": "2"});
    assert_eq!(
        after_tool("Edit", &single, &path).as_deref(),
        Some("one\n2\ntwo\n")
    );
    let empty = json!({"file_path": path, "old_string": "", "new_string": "x"});
    assert_eq!(after_tool("Edit", &empty, &path), None);
    let missing = json!({"file_path": f.path("none.md"), "old_string": "a", "new_string": "b"});
    assert_eq!(after_tool("Edit", &missing, &f.path("none.md")), None);
}
