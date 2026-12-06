//! The plugin's drift guards (kit drift-guards.md): generated, docs and references.

use super::*;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel))
        .unwrap_or_else(|e| panic!("{rel}: {e}"))
        .replace("\r\n", "\n")
}

/// generated: the committed files are what this binary writes (`planrun claude plugin --check`).
#[test]
fn the_generated_files_are_current() {
    let stale = stale(&root()).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        stale.is_empty(),
        "run `cargo run -p planrun-cli -- claude plugin`: {stale:?}"
    );
}

/// generated: plugin.json's version is the release version (C2); every hook command has the
/// runtime B form (C9); injected lines are plain ASCII and SessionStart is one line (R2.3).
#[test]
fn the_plugin_is_runtime_b_at_this_version() {
    let plugin: Value = serde_json::from_str(&read("claude-plugin/.claude-plugin/plugin.json"))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(plugin["version"], env!("CARGO_PKG_VERSION"));
    let hooks = hooks_json().unwrap_or_else(|e| panic!("{e}"));
    let form = regex::Regex::new(r"^planrun claude hook [\w-]+( [\w-]+)?$")
        .unwrap_or_else(|e| panic!("{e}"));
    let mut seen = 0;
    for groups in hooks["hooks"]
        .as_object()
        .into_iter()
        .flat_map(|m| m.values())
    {
        for handler in groups
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|g| g["hooks"].as_array().into_iter().flatten())
        {
            let command = handler["command"].as_str().unwrap_or_default();
            assert!(form.is_match(command), "{command}");
            seen += 1;
        }
    }
    assert!(seen >= 3);
    let rules =
        planrun_claude::Rules::parse(planrun_claude::RULES_JSON).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(rules.session.len(), 1);
    assert!(
        rules
            .session
            .iter()
            .all(|l| l.is_ascii() && !l.contains('`'))
    );
}

/// references: every command a rule `uses` is a planrun command Claude may run.
#[test]
fn the_rules_name_safe_planrun_commands() {
    let rules: Value =
        serde_json::from_str(planrun_claude::RULES_JSON).unwrap_or_else(|e| panic!("{e}"));
    let entries = agent::entries();
    for rule in rules["commandRules"].as_array().into_iter().flatten() {
        for name in rule["uses"].as_array().into_iter().flatten() {
            let name = name.as_str().unwrap_or_default();
            let entry = entries.iter().find(|e| e.path == name);
            let entry = entry.unwrap_or_else(|| panic!("{}: no command `{name}`", rule["id"]));
            assert_eq!(entry.mode, Some(agent::Mode::Safe), "{name}");
        }
    }
}

/// docs: the two skills have their front matter, and the procedure skill names no command's
/// usage or agent mode: those live in the planrun skill only (R4.2).
#[test]
fn the_skills_split_procedure_and_commands() {
    for (rel, name) in [
        ("claude-plugin/skills/planrun/SKILL.md", "planrun"),
        (
            "claude-plugin/skills/planrun-generate/SKILL.md",
            "planrun-generate",
        ),
    ] {
        let text = read(rel);
        assert!(
            text.starts_with(&format!("---\nname: {name}\ndescription: ")),
            "{rel}"
        );
    }
    let procedure = read("claude-plugin/skills/planrun-generate/SKILL.md");
    for word in [
        "(safe)",
        "(dry-run-only)",
        "(interactive)",
        "Agent:",
        "[OPTIONS]",
    ] {
        assert!(!procedure.contains(word), "planrun-generate names `{word}`");
    }
    assert!(procedure.contains("superpowers:writing-plans"));
}
