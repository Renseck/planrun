//! command-rules (hook-io.md, Decisions; kit contract C5): a hint when Claude hand-rolls what a
//! planrun command does. Mode context: additionalContext the first time a rule matches in a
//! session, `repeat` later (two repeats are a promotion candidate, R2.1). Mode deny: deny once,
//! then `retry`. The handlers of one tool call share a once-marker (`dup`).

use serde_json::Value;

use crate::input::text;
use crate::rules::{CommandRule, Mode};
use crate::state::{self, Once};
use crate::{Config, Decision, Outcome};

/// The hook. `arg` limits it to one rule (runtime A's one-handler-per-`if` layout); without it,
/// every rule for the tool is tried and the first match wins.
pub(crate) fn run(config: &Config, arg: Option<&str>, payload: Option<&Value>) -> Outcome {
    if !config.capable {
        return Outcome::none();
    }
    let Some(command) = payload
        .and_then(|p| p.get("tool_input"))
        .and_then(|i| i.get("command"))
        .and_then(Value::as_str)
        .filter(|c| !c.is_empty())
    else {
        return Outcome::none();
    };
    let tool = text(payload, "tool_name").unwrap_or("");
    let rules = &config.rules;
    let candidates: Vec<&CommandRule> = rules
        .command_rules
        .iter()
        .filter(|r| arg.is_none_or(|a| a == r.id) && r.tools.iter().any(|t| t == tool))
        .collect();
    if candidates.is_empty() {
        return Outcome::none();
    }
    let command = without_heredocs(command);
    if rules.own_calls.iter().any(|rx| rx.is_match(&command)) {
        return Outcome::none();
    }
    let Some(rule) = candidates.into_iter().find(|r| r.matches(&command)) else {
        return Outcome::none();
    };
    decide(config, rule, payload)
}

fn decide(config: &Config, rule: &CommandRule, payload: Option<&Value>) -> Outcome {
    let id = Some(rule.id.clone());
    let event = text(payload, "hook_event_name").unwrap_or("");
    let mut deny = rule.mode == Mode::Deny && event == "PreToolUse";
    match text(payload, "session_id") {
        Some(session) => {
            let call = text(payload, "tool_use_id");
            match state::once(
                &config.state_dir,
                session,
                &format!("rule-{}", rule.id),
                call,
            ) {
                Once::First => {}
                Once::SameCall => return Outcome::silent(Decision::Dup, id),
                Once::Again if deny => return Outcome::silent(Decision::Retry, id),
                Once::Again => return Outcome::silent(Decision::Repeat, id),
            }
        }
        // Deny-once needs state: without a session id, only remind.
        None => deny = false,
    }
    if deny {
        let mut reason = rule.lines.clone();
        reason.push(config.rules.command_retry.clone());
        return Outcome::deny(&reason, id);
    }
    Outcome::context(event, &rule.lines, id)
}

/// The command without heredoc bodies (`cat > f <<'EOF' ... EOF`): their text is data.
pub(crate) fn without_heredocs(command: &str) -> String {
    let opener = regex::Regex::new(r#"<<-?\s*(['"]?)([A-Za-z_][A-Za-z0-9_]*)['"]?"#).ok();
    let mut out = Vec::new();
    let mut end: Option<String> = None;
    for line in command.replace("\r\n", "\n").split('\n') {
        if let Some(word) = &end {
            if line.trim() == word {
                end = None;
            }
            continue;
        }
        if let Some(caps) = opener.as_ref().and_then(|rx| rx.captures(line)) {
            end = caps.get(2).map(|m| m.as_str().to_owned());
        }
        out.push(line.to_owned());
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;
    use crate::rules::{EMBEDDED, Rules};

    #[test]
    fn heredoc_bodies_are_dropped() {
        let text = "cat > a.sh <<'EOF'\ngit clone x y\nEOF\nbash a.sh";
        assert_eq!(without_heredocs(text), "cat > a.sh <<'EOF'\nbash a.sh");
        assert_eq!(without_heredocs("a\r\nb"), "a\nb");
    }

    /// Kit C5: every committed evidence row gets its `expect` from planrun's own rules.
    #[test]
    fn the_evidence_rows_get_their_expected_rule() {
        let rules = Rules::parse(EMBEDDED).unwrap_or_else(|e| panic!("{e}"));
        let rows: Vec<Value> = serde_json::from_str(include_str!(
            "../../../tests/claude/command-rules/commands.json"
        ))
        .unwrap_or_else(|e| panic!("{e}"));
        let dir =
            std::env::temp_dir().join(format!("planrun-claude-evidence-{}", std::process::id()));
        for (n, row) in rows.iter().enumerate() {
            let config = Config {
                log: dir.join("hooks.log"),
                state_dir: dir.join("state"),
                version: "0.0.0".to_owned(),
                rules: rules.clone(),
                capable: true,
                started: Instant::now(),
            };
            let payload = serde_json::json!({
                "session_id": format!("evidence-{n}"), "hook_event_name": "PreToolUse",
                "tool_name": row["tool"], "tool_use_id": "t", "tool_input": {"command": row["command"]},
            });
            let out = run(&config, None, Some(&payload));
            let got = out.rule.unwrap_or_default();
            assert_eq!(got, row["expect"].as_str().unwrap_or_default(), "{row}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
