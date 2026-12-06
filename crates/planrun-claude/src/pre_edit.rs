//! pre-edit: plan-gate (hook-io.md, Decisions; D111). On a Write, Edit or MultiEdit of a plan
//! file the verdict denies once per file per session, then allows (`retry`). planrun's verdict,
//! `GeneratedPlan`, has two cases:
//!
//! - M: the target exists and its first line is a `planrun generate` marker, wherever it is;
//! - N: the target does not exist yet, matches a plan glob, is not a `README.md`, and the text to
//!   be written has no marker.
//!
//! Only the target's first line is read; nothing of the repository is. Without a session id,
//! deny-once cannot be kept, and the call is allowed.

use std::io::Read;
use std::path::Path;

use planrun_parse::marker;
use serde_json::Value;

use crate::input::text;
use crate::rules::{PlanGate, Verdict};
use crate::{Config, Decision, Outcome, state};

/// The lines of case M.
const GENERATED: &str = "This plan was written by planrun generate: change the commits or prose.toml in its scratch, then run planrun generate again with --since.";

/// The lines of case N.
const HAND_WRITTEN: &str = "Implement in a planrun scratch clone (planrun scratch new), one commit per task, write prose.toml, then run planrun generate (skill planrun-generate).";

/// The hook.
pub(crate) fn run(config: &Config, payload: Option<&Value>) -> Outcome {
    let Some(gate) = &config.rules.plan_gate else {
        return Outcome::none();
    };
    if !config.capable {
        return Outcome::none();
    }
    let Some(input) = payload
        .and_then(|p| p.get("tool_input"))
        .filter(|i| i.is_object())
    else {
        return Outcome::none();
    };
    let (Some(path), Some(session)) = (
        input
            .get("file_path")
            .and_then(Value::as_str)
            .filter(|p| !p.is_empty()),
        text(payload, "session_id"),
    ) else {
        return Outcome::none();
    };
    let target = Target::of(gate, path);
    if !target.is_plan && !target.generated {
        return Outcome::none();
    }
    let tool = text(payload, "tool_name").unwrap_or("");
    let key = target.norm.to_lowercase();
    state::with_session(&config.state_dir, session, |state| {
        if state.plan_gate_denied.contains(&key) {
            return (
                Outcome::silent(Decision::Retry, Some(gate.rule.clone())),
                false,
            );
        }
        let Some(after) = after_tool(tool, input, path).filter(|t| !t.is_empty()) else {
            return (Outcome::none(), false);
        };
        let lines = verdict(gate.verdict, &target, &after);
        if lines.is_empty() {
            return (Outcome::none(), false);
        }
        state.plan_gate_denied.push(key.clone());
        let mut reason = vec![gate.message.clone()];
        reason.extend(lines);
        reason.push(gate.retry.clone());
        (Outcome::deny(&reason, Some(gate.rule.clone())), true)
    })
}

/// What the gate knows about the target file.
#[derive(Debug)]
struct Target {
    /// The path with `/` separators.
    norm: String,
    /// It matches a plan glob.
    is_plan: bool,
    /// It exists.
    exists: bool,
    /// It exists and starts with a `planrun generate` marker (case M).
    generated: bool,
}

impl Target {
    fn of(gate: &PlanGate, path: &str) -> Target {
        let norm = path.replace('\\', "/");
        let is_plan = gate.globs.iter().any(|g| g.is_match(&norm));
        let exists = Path::new(path).is_file();
        let markdown = norm.to_lowercase().ends_with(".md");
        let generated = gate.verdict == Verdict::GeneratedPlan
            && exists
            && markdown
            && starts_with_marker(path);
        Target {
            norm,
            is_plan,
            exists,
            generated,
        }
    }

    fn readme(&self) -> bool {
        self.norm
            .rsplit('/')
            .next()
            .is_some_and(|name| name.eq_ignore_ascii_case("README.md"))
    }
}

/// Whether the file's first line starts like a marker (the prefix `bad-marker` also uses).
fn starts_with_marker(path: &str) -> bool {
    let mut head = Vec::new();
    let read = std::fs::File::open(path).and_then(|f| f.take(256).read_to_end(&mut head));
    if read.is_err() {
        return false;
    }
    let head = head.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&head);
    head.starts_with(marker::PREFIX.as_bytes())
}

/// The verdict's lines between the rule's message and retry; none allows.
fn verdict(verdict: Verdict, target: &Target, after: &str) -> Vec<String> {
    match verdict {
        Verdict::GeneratedPlan => generated_plan(target, after),
        #[cfg(feature = "conformance")]
        Verdict::FixtureLint => fixture_lint(target, after),
    }
}

fn generated_plan(target: &Target, after: &str) -> Vec<String> {
    if target.generated {
        return vec![GENERATED.to_owned()];
    }
    let new_plan = !target.exists && target.is_plan && !target.readme();
    if new_plan && !after.starts_with(marker::PREFIX) {
        return vec![HAND_WRITTEN.to_owned()];
    }
    Vec::new()
}

#[cfg(feature = "conformance")]
fn fixture_lint(target: &Target, after: &str) -> Vec<String> {
    if target.is_plan && after.contains("COLLAPSE") {
        return vec!["Verdict: collapsible.".to_owned()];
    }
    Vec::new()
}

/// The file as it will be after the tool call: a Write's content; an Edit's or MultiEdit's
/// edits applied in order to the file (CRLF read as LF). `None` when it cannot be known: a
/// missing file, or an `old_string` that is empty or not there (the edit itself will fail).
fn after_tool(tool: &str, input: &Value, path: &str) -> Option<String> {
    if tool == "Write" {
        return Some(
            input
                .get("content")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
        );
    }
    let mut text = std::fs::read_to_string(path).ok()?.replace("\r\n", "\n");
    let single = [input.clone()];
    let edits = match input.get("edits").and_then(Value::as_array) {
        Some(edits) if tool == "MultiEdit" => edits.as_slice(),
        _ => &single[..],
    };
    for edit in edits {
        let old = edit
            .get("old_string")
            .and_then(Value::as_str)?
            .replace("\r\n", "\n");
        let new = edit
            .get("new_string")
            .and_then(Value::as_str)
            .unwrap_or("")
            .replace("\r\n", "\n");
        if old.is_empty() || !text.contains(&old) {
            return None;
        }
        let all = edit
            .get("replace_all")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        text = if all {
            text.replace(&old, &new)
        } else {
            text.replacen(&old, &new, 1)
        };
    }
    Some(text)
}

#[cfg(test)]
#[path = "pre_edit_tests.rs"]
mod tests;
