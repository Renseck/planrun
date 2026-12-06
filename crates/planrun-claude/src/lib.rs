//! planrun's Claude Code hooks (D109): the integration-kit's runtime B. `planrun claude hook
//! <hook> [arg]` reads Claude Code's payload on stdin and answers with one JSON object or
//! nothing, exactly as the kit's `contract/hook-io.md` says: input, output, decisions, state,
//! locks, the log and its seams, fail-open. Rules come from `claude-plugin/rules.json`, compiled
//! in; the hooks never start anything and read only the payload, the capability file, their own
//! state and, for plan-gate, the first line of the target file.
//!
//! A hook never fails the tool call: whatever happens, it exits 0 (Claude Code blocks a
//! PreToolUse call on exit 2; kit runtime-b.md "Never a blocking exit").

mod capability;
mod command_rules;
mod input;
mod lock;
mod log;
mod pre_edit;
mod rules;
mod session;
mod state;
mod time;

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::time::Instant;

use serde_json::Value;

pub use capability::{FILE as CAPABILITY_FILE, capable_from_text};
pub use rules::{EMBEDDED as RULES_JSON, Rules, RulesError};

/// Everything a hook run needs from outside: where it logs and keeps state, the version it
/// reports, its rules, and whether planrun may act (the capability file, D108).
#[derive(Debug)]
pub struct Config {
    /// The hook log (`PLANRUN_HOOK_LOG`, else `~/.planrun/claude-hooks.log`).
    pub log: PathBuf,
    /// The session state folder (`PLANRUN_HOOK_STATE_DIR`, else `<temp>/planrun-claude`).
    pub state_dir: PathBuf,
    /// The version in the log and the SessionStart line.
    pub version: String,
    /// The compiled rules.
    pub rules: Rules,
    /// Whether the capability file beside the executable says `generate`.
    pub capable: bool,
    /// When the process started: the log's `ms`.
    pub started: Instant,
}

impl Config {
    /// The configuration of this process: the environment's seams, the embedded rules and the
    /// capability file beside the executable. Under the `conformance` feature only,
    /// `PLANRUN_HOOK_RULES` and `PLANRUN_HOOK_VERSION` replace the rules and the version, and
    /// the capability counts as present.
    pub fn from_env(started: Instant) -> Result<Config, RulesError> {
        let log = std::env::var_os("PLANRUN_HOOK_LOG")
            .filter(|v| !v.is_empty())
            .map_or_else(log::default_path, PathBuf::from);
        let state_dir = std::env::var_os("PLANRUN_HOOK_STATE_DIR")
            .filter(|v| !v.is_empty())
            .map_or_else(
                || std::env::temp_dir().join("planrun-claude"),
                PathBuf::from,
            );
        Ok(Config {
            log,
            state_dir,
            version: rules::version(),
            rules: rules::load()?,
            capable: capability::present(),
            started,
        })
    }
}

/// What a hook run prints.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Ran {
    /// stdout: one JSON object, or nothing.
    pub stdout: String,
    /// stderr: one line on an internal error, else nothing.
    pub stderr: String,
}

/// The decision a hook logs (hook-io.md, Log).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Decision {
    None,
    Context,
    Deny,
    Retry,
    Repeat,
    Dup,
    Error,
}

impl Decision {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Decision::None => "none",
            Decision::Context => "context",
            Decision::Deny => "deny",
            Decision::Retry => "retry",
            Decision::Repeat => "repeat",
            Decision::Dup => "dup",
            Decision::Error => "error",
        }
    }
}

/// One hook run's result, before it is printed and logged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Outcome {
    pub(crate) decision: Decision,
    pub(crate) rule: Option<String>,
    pub(crate) stdout: String,
}

impl Outcome {
    pub(crate) fn none() -> Outcome {
        Outcome {
            decision: Decision::None,
            rule: None,
            stdout: String::new(),
        }
    }

    /// additionalContext for `event`; nothing when there are no lines.
    pub(crate) fn context(event: &str, lines: &[String], rule: Option<String>) -> Outcome {
        if lines.is_empty() {
            return Outcome {
                rule,
                ..Outcome::none()
            };
        }
        let body = serde_json::json!({
            "hookSpecificOutput": { "hookEventName": event, "additionalContext": lines.join("\n") }
        });
        Outcome {
            decision: Decision::Context,
            rule,
            stdout: body.to_string(),
        }
    }

    /// A PreToolUse deny with `reason`.
    pub(crate) fn deny(reason: &[String], rule: Option<String>) -> Outcome {
        let body = serde_json::json!({
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "permissionDecision": "deny",
                "permissionDecisionReason": reason.join("\n"),
            }
        });
        Outcome {
            decision: Decision::Deny,
            rule,
            stdout: body.to_string(),
        }
    }

    /// No output, `decision` and `rule` logged.
    pub(crate) fn silent(decision: Decision, rule: Option<String>) -> Outcome {
        Outcome {
            decision,
            rule,
            stdout: String::new(),
        }
    }
}

/// The SessionStart lines: the rules' context lines (with `{version}`), the plan rule, the
/// resolved context hints, and under the `conformance` feature the kit fixture's project line.
pub fn session_lines(config: &Config) -> Vec<String> {
    session::lines(config)
}

/// Runs one hook: `hook` is the name hooks.json gives (`session-start`, `pre-edit`,
/// `command-rules`, …), `arg` its argument, `ignored` the arguments the command line had beyond
/// those (logged once per session as `unknown-args`), `stdin` the payload's bytes. Writes the
/// state and the log line; never panics and never fails.
pub fn run(
    config: &Config,
    hook: &str,
    arg: Option<&str>,
    ignored: &[String],
    stdin: &[u8],
) -> Ran {
    let payload = input::parse(stdin);
    let result = catch_unwind(AssertUnwindSafe(|| {
        dispatch(config, hook, arg, payload.as_ref())
    }));
    let (outcome, stderr) = match result {
        Ok(Ok(outcome)) => (outcome, String::new()),
        Ok(Err(message)) => (
            Outcome::silent(Decision::Error, None),
            format!("planrun hook: {message}\n"),
        ),
        Err(_) => (
            Outcome::silent(Decision::Error, None),
            "planrun hook: internal error\n".to_owned(),
        ),
    };
    if !ignored.is_empty() {
        log_unknown_args(config, hook, payload.as_ref(), ignored);
    }
    let line = log::Line {
        version: &config.version,
        hook,
        payload: payload.as_ref(),
        rule: outcome.rule.as_deref(),
        decision: outcome.decision,
        arg,
        ms: config.started.elapsed().as_millis(),
    };
    log::write(&config.log, &line);
    Ran {
        stdout: outcome.stdout,
        stderr,
    }
}

fn dispatch(
    config: &Config,
    hook: &str,
    arg: Option<&str>,
    payload: Option<&Value>,
) -> Result<Outcome, String> {
    match hook {
        "session-start" => Ok(session::start(config)),
        "pre-edit" => Ok(pre_edit::run(config, payload)),
        "command-rules" => Ok(command_rules::run(config, arg, payload)),
        // The kit's hooks planrun does not register (its `conformance` list): nothing to do.
        "prompt-nudge" | "skill-nudge" => Ok(Outcome::none()),
        other => Err(format!("unknown hook `{other}`")),
    }
}

/// The once-per-session note that this binary got arguments it does not know (a newer plugin):
/// one log line, decision `none`, rule `unknown-args`, the arguments in `arg`.
fn log_unknown_args(config: &Config, hook: &str, payload: Option<&Value>, ignored: &[String]) {
    let session = payload
        .and_then(|p| p.get("session_id"))
        .and_then(Value::as_str);
    if let Some(session) = session.filter(|s| !s.is_empty()) {
        let call = payload
            .and_then(|p| p.get("tool_use_id"))
            .and_then(Value::as_str);
        if state::once(&config.state_dir, session, "unknown-args", call) != state::Once::First {
            return;
        }
    }
    let joined = ignored.join(" ");
    let line = log::Line {
        version: &config.version,
        hook,
        payload,
        rule: Some("unknown-args"),
        decision: Decision::None,
        arg: Some(&joined),
        ms: config.started.elapsed().as_millis(),
    };
    log::write(&config.log, &line);
}

#[cfg(test)]
mod tests;
