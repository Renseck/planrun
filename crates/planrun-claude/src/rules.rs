//! The rules (kit `schema/rules.schema.json`): `claude-plugin/rules.json`, compiled into the
//! binary, so the hooks are locked to the binary's version (kit runtime-b.md). They are
//! validated here, once, by a unit test of the embedded file; a release build never reads
//! another file. Under the `conformance` feature, `PLANRUN_HOOK_RULES` names the kit fixture's.

use serde::Deserialize;

/// planrun's rules, as the repository holds them.
pub const EMBEDDED: &str = include_str!("../../../claude-plugin/rules.json");

/// Why the rules cannot be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RulesError(pub String);

impl std::fmt::Display for RulesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the hook rules: {}", self.0)
    }
}

impl std::error::Error for RulesError {}

/// The fields of rules.json the hooks use.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct File {
    #[serde(default)]
    context_lines: Vec<String>,
    #[serde(default)]
    plan_rule: Option<String>,
    #[serde(default)]
    context_hints: Vec<String>,
    #[serde(default)]
    plan_globs: Vec<String>,
    #[serde(default)]
    plan_rules: Vec<PlanRuleFile>,
    #[serde(default)]
    command_rules: Vec<CommandRuleFile>,
    #[serde(default)]
    own_calls: Vec<String>,
    #[serde(default)]
    command_retry: String,
}

/// One `commandRules` entry.
#[derive(Debug, Deserialize)]
struct CommandRuleFile {
    id: String,
    mode: String,
    tools: Vec<String>,
    #[serde(rename = "match")]
    matches: Vec<String>,
    #[serde(default)]
    unless: Vec<String>,
    #[serde(default)]
    script: Option<String>,
    message: String,
}

/// A command rule's mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// additionalContext once per session.
    Context,
    /// Deny once per session (after the same correction twice, R2.1).
    Deny,
}

/// A compiled command rule.
#[derive(Debug, Clone)]
pub struct CommandRule {
    /// The rule id, logged as `rule`.
    pub id: String,
    /// Its mode.
    pub mode: Mode,
    /// The tools it applies to: `Bash`, `PowerShell`.
    pub tools: Vec<String>,
    /// Regexes that must all match, ignoring case.
    pub matches: Vec<regex::Regex>,
    /// Regexes none of which may match, ignoring case.
    pub unless: Vec<regex::Regex>,
    /// A named matcher planrun does not build (the kit fixture's `SedBulk`): the rule never
    /// matches. Conformance build only.
    pub unbuilt_script: bool,
    /// The lines it injects.
    pub lines: Vec<String>,
}

impl CommandRule {
    /// Whether the command (heredoc bodies removed) is one this rule catches.
    pub fn matches(&self, command: &str) -> bool {
        !self.unbuilt_script
            && self.matches.iter().all(|rx| rx.is_match(command))
            && !self.unless.iter().any(|rx| rx.is_match(command))
    }
}

/// One `planRules` entry.
#[derive(Debug, Deserialize)]
struct PlanRuleFile {
    id: String,
    #[serde(rename = "type")]
    kind: String,
    script: String,
    message: String,
    retry: String,
}

/// The plan verdict a `planRules` entry names (kit runtime-b.md: native functions).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// planrun's guard (D111): a generated plan, or a new plan file without the marker.
    GeneratedPlan,
    /// The kit fixture's: `COLLAPSE` in the text denies. Conformance build only.
    #[cfg(feature = "conformance")]
    FixtureLint,
}

impl Verdict {
    fn named(script: &str) -> Option<Verdict> {
        match script {
            "GeneratedPlan" => Some(Verdict::GeneratedPlan),
            #[cfg(feature = "conformance")]
            "FixtureLint" => Some(Verdict::FixtureLint),
            _ => None,
        }
    }
}

/// plan-gate's rule: where it applies, its verdict and its words.
#[derive(Debug, Clone)]
pub struct PlanGate {
    /// The rule id, logged as `rule`.
    pub rule: String,
    /// `planGlobs` as case-insensitive regexes over `/`-separated paths.
    pub globs: Vec<regex::Regex>,
    /// The verdict.
    pub verdict: Verdict,
    /// The deny's first line.
    pub message: String,
    /// The deny's last line.
    pub retry: String,
}

/// The compiled rules.
#[derive(Debug, Clone)]
pub struct Rules {
    /// The SessionStart lines; `{version}` is filled in when they are written.
    pub session: Vec<String>,
    /// plan-gate, when the rules have a plan rule.
    pub plan_gate: Option<PlanGate>,
    /// The command rules, in order.
    pub command_rules: Vec<CommandRule>,
    /// planrun's own calls, never nudged.
    pub own_calls: Vec<regex::Regex>,
    /// The last line of a command rule's deny.
    pub command_retry: String,
}

impl Rules {
    /// Parses and validates rules.json's text.
    pub fn parse(text: &str) -> Result<Rules, RulesError> {
        let file: File = serde_json::from_str(text).map_err(|e| RulesError(e.to_string()))?;
        let mut session = file.context_lines;
        session.extend(file.plan_rule);
        for name in &file.context_hints {
            let hint = hint(name)
                .ok_or_else(|| RulesError(format!("contextHints: no command `{name}`")))?;
            session.push(hint);
        }
        if let Some(bad) = session.iter().find(|l| !plain(l)) {
            return Err(RulesError(format!(
                "not plain ASCII without backticks: {bad}"
            )));
        }
        let plan_gate = plan_gate(&file.plan_globs, &file.plan_rules)?;
        let command_rules = file
            .command_rules
            .iter()
            .map(command_rule)
            .collect::<Result<Vec<_>, _>>()?;
        if !command_rules.is_empty() && !plain(&file.command_retry) {
            return Err(RulesError("commandRetry: not plain ASCII".to_owned()));
        }
        let own_calls = file
            .own_calls
            .iter()
            .map(|p| regex_ci(p, "ownCalls"))
            .collect::<Result<_, _>>()?;
        Ok(Rules {
            session,
            plan_gate,
            command_rules,
            own_calls,
            command_retry: file.command_retry,
        })
    }
}

fn command_rule(rule: &CommandRuleFile) -> Result<CommandRule, RulesError> {
    let id = &rule.id;
    let mode = match rule.mode.as_str() {
        "context" => Mode::Context,
        "deny" => Mode::Deny,
        other => return Err(RulesError(format!("commandRules `{id}`: mode `{other}`"))),
    };
    let unbuilt_script = match rule.script.as_deref() {
        None => false,
        Some("SedBulk") if cfg!(feature = "conformance") => true,
        Some(other) => {
            return Err(RulesError(format!(
                "commandRules `{id}`: no script `{other}`"
            )));
        }
    };
    if !plain(&rule.message) {
        return Err(RulesError(format!("commandRules `{id}`: not plain ASCII")));
    }
    let what = format!("commandRules `{id}`");
    Ok(CommandRule {
        id: id.clone(),
        mode,
        tools: rule.tools.clone(),
        matches: rule
            .matches
            .iter()
            .map(|p| regex_ci(p, &what))
            .collect::<Result<_, _>>()?,
        unless: rule
            .unless
            .iter()
            .map(|p| regex_ci(p, &what))
            .collect::<Result<_, _>>()?,
        unbuilt_script,
        lines: vec![rule.message.clone()],
    })
}

/// A rule regex, ignoring case as the kit's runtime A (PowerShell's `-match`) does.
fn regex_ci(pattern: &str, what: &str) -> Result<regex::Regex, RulesError> {
    regex::RegexBuilder::new(pattern)
        .case_insensitive(true)
        .build()
        .map_err(|e| RulesError(format!("{what}: `{pattern}`: {e}")))
}

fn plan_gate(globs: &[String], rules: &[PlanRuleFile]) -> Result<Option<PlanGate>, RulesError> {
    let [rule] = rules else {
        if rules.is_empty() {
            return Ok(None);
        }
        return Err(RulesError("planRules: exactly one rule".to_owned()));
    };
    let verdict = Verdict::named(&rule.script)
        .filter(|_| rule.kind == "script")
        .ok_or_else(|| {
            RulesError(format!(
                "planRules `{}`: no script `{}`",
                rule.id, rule.script
            ))
        })?;
    if globs.is_empty() {
        return Err(RulesError("planGlobs is empty".to_owned()));
    }
    if !plain(&rule.message) || !plain(&rule.retry) {
        return Err(RulesError(format!(
            "planRules `{}`: not plain ASCII",
            rule.id
        )));
    }
    let globs = globs.iter().map(|g| glob(g)).collect::<Result<_, _>>()?;
    Ok(Some(PlanGate {
        rule: rule.id.clone(),
        globs,
        verdict,
        message: rule.message.clone(),
        retry: rule.retry.clone(),
    }))
}

/// A plan glob as the kit's runtime A reads it: `**/` spans folders (or none), `*` and `?` stay
/// within one; matched case-insensitively against the whole `/`-separated path.
fn glob(text: &str) -> Result<regex::Regex, RulesError> {
    let rx = regex::escape(text)
        .replace(r"\*\*/", "(?:.*/)?")
        .replace(r"\*", "[^/]*")
        .replace(r"\?", "[^/]");
    regex::RegexBuilder::new(&format!("^{rx}$"))
        .case_insensitive(true)
        .build()
        .map_err(|e| RulesError(format!("planGlobs `{text}`: {e}")))
}

/// Printable ASCII and no backticks: lines are injected verbatim (hook-io.md, Output).
pub(crate) fn plain(line: &str) -> bool {
    line.bytes().all(|b| (0x20..0x7f).contains(&b) && b != b'`')
}

/// A context hint's line for a command name. planrun's rules name none; the kit fixture's do.
fn hint(name: &str) -> Option<String> {
    if cfg!(feature = "conformance") {
        return match name {
            "fixcmd" => Some("fixcmd (safe): Fixture hint.".to_owned()),
            "othercmd" => Some("othercmd (safe): Other hint.".to_owned()),
            _ => None,
        };
    }
    None
}

/// The rules this binary uses.
pub(crate) fn load() -> Result<Rules, RulesError> {
    if cfg!(feature = "conformance")
        && let Some(path) = std::env::var_os("PLANRUN_HOOK_RULES").filter(|v| !v.is_empty())
    {
        let text = std::fs::read_to_string(&path).map_err(|e| RulesError(e.to_string()))?;
        return Rules::parse(&text);
    }
    Rules::parse(EMBEDDED)
}

/// The version this binary reports.
pub(crate) fn version() -> String {
    if cfg!(feature = "conformance")
        && let Some(v) = std::env::var("PLANRUN_HOOK_VERSION")
            .ok()
            .filter(|v| !v.is_empty())
    {
        return v;
    }
    env!("CARGO_PKG_VERSION").to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_embedded_rules_compile_to_one_session_line() {
        let rules = Rules::parse(EMBEDDED).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(rules.session.len(), 1, "{:?}", rules.session);
        assert!(
            rules.session[0].starts_with("Plans are generated"),
            "{:?}",
            rules.session
        );
    }

    #[test]
    fn a_line_with_a_backtick_or_non_ascii_is_refused() {
        assert!(Rules::parse(r#"{"version":1,"planRule":"use `x`"}"#).is_err());
        assert!(Rules::parse(r#"{"version":1,"contextLines":["café"]}"#).is_err());
        assert!(
            Rules::parse(r#"{"version":1,"contextLines":["a {version}"],"planRule":"b"}"#).is_ok()
        );
    }

    /// R2.2 (spec 2026-12-06 section 9): every command rule ships with a labelled sample whose
    /// precision is at least 0.80 (tests/claude/command-rules/labels.json, Export-Evidence.ps1).
    #[test]
    fn every_command_rule_has_its_labelled_evidence() {
        let labels: serde_json::Value = serde_json::from_str(include_str!(
            "../../../tests/claude/command-rules/labels.json"
        ))
        .unwrap_or_else(|e| panic!("{e}"));
        let rules: serde_json::Value =
            serde_json::from_str(EMBEDDED).unwrap_or_else(|e| panic!("{e}"));
        let ids = rules["commandRules"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        assert!(!ids.is_empty());
        for rule in ids {
            let id = rule["id"].as_str().unwrap_or_default();
            let sample = labels[id]["sample"].as_array().cloned().unwrap_or_default();
            let hits = sample.iter().filter(|r| r["label"] == "hit").count();
            assert!(!sample.is_empty(), "{id}: no labelled sample");
            #[allow(clippy::cast_precision_loss)]
            let precision = hits as f64 / sample.len() as f64;
            assert!(precision >= 0.8, "{id}: precision {precision}");
            assert_eq!(
                rule["mode"], "context",
                "{id}: promotion to deny needs the same correction twice (R2.1)"
            );
        }
    }
}
