//! The prose file (`prose.toml`, D105): everything about a plan that git cannot know. Strict:
//! an unknown key is an error.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::GenerateError;

/// The whole file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prose {
    /// The plan's title, its level-1 heading.
    pub title: String,
    /// One sentence: what the plan does.
    pub goal: String,
    /// Markdown before the stated decisions: base, environment, how it was verified.
    pub intro: String,
    /// Markdown after the tasks; starts with a level-2 heading.
    #[serde(default)]
    pub outro: Option<String>,
    /// The stated decisions, one item each.
    #[serde(default)]
    pub decisions: Vec<String>,
    /// The prefixes of the summary lines a run's output keeps; the default list when absent.
    #[serde(default)]
    pub summary: Option<Vec<String>>,
    /// Per task id.
    #[serde(default)]
    pub tasks: BTreeMap<String, ProseTask>,
}

/// One task's entry.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProseTask {
    /// What the task does.
    pub goal: String,
    /// Markdown after the goal; each paragraph a Note.
    #[serde(default)]
    pub notes: Option<String>,
    /// Manual Markdown before the files; each paragraph must say "by hand" or "manual step".
    #[serde(default)]
    pub pre: Option<String>,
    /// The verify commands, `[label, command]`; the last one sets `$gate`.
    #[serde(default)]
    pub commands: Vec<(String, String)>,
    /// `none: <reason>` when the task has no command.
    #[serde(default)]
    pub verify: Option<String>,
    /// Paths written as full contents whatever their length.
    #[serde(default)]
    pub full: Vec<String>,
    /// Paths written as a diff whatever their length.
    #[serde(default)]
    pub diff: Vec<String>,
    /// Commands the run skips: their index in `commands` and why.
    #[serde(default)]
    pub skip: Vec<Skip>,
    /// Commands that produce some of the commit's paths.
    #[serde(default)]
    pub derived: Vec<Derived>,
    /// False for a task with no commit: its id and title come from here.
    #[serde(default = "yes")]
    pub commit: bool,
    /// The title of a task with no commit.
    #[serde(default)]
    pub title: Option<String>,
}

fn yes() -> bool {
    true
}

/// A command the run skips.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Skip {
    /// Its index in `commands`, from 0.
    pub command: usize,
    /// Why it cannot run here (it installs something on the machine, …).
    pub reason: String,
}

/// A command that produces paths of the commit (D105).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Derived {
    /// The PowerShell command.
    pub run: String,
    /// Globs over the commit's changed paths: the paths it produces.
    pub paths: Vec<String>,
}

/// planbuild's summary-line prefixes, the default (D105).
pub const DEFAULT_SUMMARY: &[&str] = &[
    "test result: ",
    "gate exit code: ",
    "committed ",
    "==> check",
    "wrote ",
    "Tests ",
    "Test Files ",
];

/// Reads the prose file's text.
pub fn parse(text: &str) -> Result<Prose, GenerateError> {
    toml::from_str(text).map_err(|e| GenerateError::Prose(e.to_string()))
}

impl Prose {
    /// The summary-line prefixes.
    pub fn summary(&self) -> Vec<String> {
        self.summary
            .clone()
            .unwrap_or_else(|| DEFAULT_SUMMARY.iter().map(|s| (*s).to_owned()).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_prose_file_reads_with_its_defaults_and_refuses_unknown_keys() {
        let text = r#"
title = "t"
goal = "g"
intro = "i"

[tasks."P1-T1"]
goal = "a"
commands = [["Gate", "cargo test; $gate = $LASTEXITCODE"]]
skip = [{ command = 0, reason = "r" }]

[[tasks."P1-T1".derived]]
run = "cargo fmt"
paths = ["src/**"]
"#;
        let prose = parse(text).unwrap_or_else(|e| panic!("{e}"));
        let task = &prose.tasks["P1-T1"];
        assert!(task.commit);
        assert_eq!(task.commands[0].0, "Gate");
        assert_eq!(task.derived[0].paths, ["src/**"]);
        assert_eq!(prose.summary()[0], "test result: ");
        assert!(parse(&format!("{text}\nextra = 1\n")).is_err());
        assert!(parse("title = \"t\"\n").is_err());
    }
}
