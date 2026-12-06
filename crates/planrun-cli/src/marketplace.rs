//! The planrun plugin's marketplace after `planrun update` (D109, amending D83). A release
//! install registers the marketplace pinned to its tag (`Renseck/planrun#v<version>`), so the
//! plugin never runs ahead of the binary: an older binary answers a newer plugin's hook with
//! clap's exit 2, and Claude Code blocks the tool call on exit 2. After replacing the binary,
//! `update` re-pins: remove, add at the new tag, install (`add` refuses another source for an
//! existing name). A marketplace from a folder (a from-source install) is left alone.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

/// The GitHub repository the release marketplace comes from.
pub const REPO: &str = "Renseck/planrun";

/// How Claude Code knows the `planrun` marketplace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Registered {
    /// It does not, or its settings cannot be read.
    No,
    /// From GitHub (a release install).
    GitHub,
    /// From a folder (a from-source install's staged copy).
    Folder,
}

/// Claude Code's configuration folder: `CLAUDE_CONFIG_DIR`, else `~/.claude`.
pub fn config_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("CLAUDE_CONFIG_DIR").filter(|v| !v.is_empty()) {
        return PathBuf::from(dir);
    }
    let home = std::env::var_os("USERPROFILE")
        .filter(|v| !v.is_empty())
        .or_else(|| std::env::var_os("HOME"))
        .map_or_else(PathBuf::new, PathBuf::from);
    home.join(".claude")
}

/// What `<config>/plugins/known_marketplaces.json` says about `planrun`.
pub fn registered(config: &Path) -> Registered {
    let text = std::fs::read_to_string(config.join("plugins/known_marketplaces.json"));
    let Some(known) = text
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
    else {
        return Registered::No;
    };
    match known["planrun"]["source"]["source"].as_str() {
        Some("github" | "git") => Registered::GitHub,
        Some("directory") => Registered::Folder,
        _ => Registered::No,
    }
}

/// The `claude` calls that pin the marketplace to `tag` and install the plugin from it.
pub fn repin_calls(tag: &str) -> Vec<Vec<String>> {
    let call = |words: &[&str]| words.iter().map(|w| (*w).to_owned()).collect();
    vec![
        call(&["plugin", "marketplace", "remove", "planrun"]),
        call(&["plugin", "marketplace", "add", &format!("{REPO}#{tag}")]),
        call(&["plugin", "install", "planrun@planrun"]),
    ]
}

/// After an update to `tag`: re-pins a GitHub marketplace, notes a folder one, and is silent
/// when the plugin is not registered. A failure is one line; the binary update stands.
pub fn after_update(tag: &str, out: &mut String) {
    match registered(&config_dir()) {
        Registered::No => {}
        Registered::Folder => out.push_str(
            "planrun: the plugin comes from a folder (a from-source install); run the installer to update it\n",
        ),
        Registered::GitHub => repin(tag, out),
    }
}

fn repin(tag: &str, out: &mut String) {
    for call in repin_calls(tag) {
        let ran = Command::new("claude").args(&call).output();
        // `remove` fails harmlessly when nothing is registered under the name any more.
        let ok = ran.is_ok_and(|o| o.status.success()) || call[2] == "remove";
        if !ok {
            out.push_str(&format!(
                "planrun: the plugin was not re-pinned (`claude {}` failed); run the installer\n",
                call.join(" ")
            ));
            return;
        }
    }
    out.push_str(&format!("planrun: the plugin now follows {REPO}#{tag}\n"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_marketplace_source_is_read_from_claude_code_s_settings() {
        let dir = std::env::temp_dir().join(format!("planrun-marketplace-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("plugins")).unwrap_or_else(|e| panic!("{e}"));
        let write = |text: &str| {
            std::fs::write(dir.join("plugins/known_marketplaces.json"), text)
                .unwrap_or_else(|e| panic!("{e}"));
        };
        assert_eq!(registered(&dir.join("none")), Registered::No);
        write(
            r#"{"planrun":{"source":{"source":"github","repo":"Renseck/planrun","ref":"v0.4.0"}}}"#,
        );
        assert_eq!(registered(&dir), Registered::GitHub);
        write(r#"{"planrun":{"source":{"source":"directory","path":"C:\\x"}}}"#);
        assert_eq!(registered(&dir), Registered::Folder);
        write(r#"{"other":{"source":{"source":"github"}}}"#);
        assert_eq!(registered(&dir), Registered::No);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_repin_removes_adds_at_the_tag_and_installs() {
        let calls: Vec<String> = repin_calls("v0.4.1").iter().map(|c| c.join(" ")).collect();
        assert_eq!(
            calls,
            [
                "plugin marketplace remove planrun",
                "plugin marketplace add Renseck/planrun#v0.4.1",
                "plugin install planrun@planrun",
            ]
        );
    }
}
