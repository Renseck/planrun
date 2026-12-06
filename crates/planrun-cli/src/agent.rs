//! Agent modes (D112): what Claude may run. Each visible leaf command carries
//! `after_help = "Agent: <mode>. <note>"`, so the mode shows in `--help`; this module reads them
//! back from clap's command tree, for the `planrun` skill's generated block and its drift test.

use clap::CommandFactory;

/// What Claude may do with a command (the integration-kit's agent contract, C4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Claude may run it.
    Safe,
    /// Claude runs only its preview form; Rens applies.
    DryRunOnly,
    /// Claude does not run it; it gives Rens the command.
    Interactive,
}

impl Mode {
    /// The contract's word for the mode.
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Safe => "safe",
            Mode::DryRunOnly => "dry-run-only",
            Mode::Interactive => "interactive",
        }
    }

    fn parse(word: &str) -> Option<Mode> {
        match word {
            "safe" => Some(Mode::Safe),
            "dry-run-only" => Some(Mode::DryRunOnly),
            "interactive" => Some(Mode::Interactive),
            _ => None,
        }
    }
}

/// One visible leaf command and its agent line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The command words after `planrun`: `check`, `scratch new`.
    pub path: String,
    /// Its usage line, `planrun check [OPTIONS] <PLAN>`.
    pub usage: String,
    /// Its one-line description.
    pub about: String,
    /// The mode, or `None` when the line is missing or names no mode.
    pub mode: Option<Mode>,
    /// The text after the mode, without the leading `. `.
    pub note: String,
}

/// Every visible leaf command of `planrun`, in clap's order.
pub fn entries() -> Vec<Entry> {
    let mut root = crate::Cli::command();
    root.build();
    let mut out = Vec::new();
    collect(&root, "", &mut out);
    out
}

fn collect(cmd: &clap::Command, prefix: &str, out: &mut Vec<Entry>) {
    for sub in cmd.get_subcommands() {
        if sub.is_hide_set() || sub.get_name() == "help" {
            continue;
        }
        let path = if prefix.is_empty() {
            sub.get_name().to_owned()
        } else {
            format!("{prefix} {}", sub.get_name())
        };
        if sub.has_subcommands() {
            collect(sub, &path, out);
            continue;
        }
        out.push(entry(sub, path));
    }
}

fn entry(cmd: &clap::Command, path: String) -> Entry {
    let after = cmd
        .get_after_help()
        .map(|s| s.to_string())
        .unwrap_or_default();
    let (mode, note) = parse_line(&after);
    let usage = cmd
        .clone()
        .render_usage()
        .to_string()
        .trim_start_matches("Usage: ")
        .replace("planrun.exe", "planrun");
    let about = cmd.get_about().map(|s| s.to_string()).unwrap_or_default();
    Entry {
        path,
        usage,
        about,
        mode,
        note,
    }
}

/// `Agent: <mode>.` or `Agent: <mode>. <note>`.
fn parse_line(text: &str) -> (Option<Mode>, String) {
    let Some(rest) = text.trim().strip_prefix("Agent: ") else {
        return (None, String::new());
    };
    let (word, note) = rest.split_once('.').unwrap_or((rest, ""));
    (Mode::parse(word), note.trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D112: every visible leaf command has a valid agent line, and the modes are the ones the
    /// spec gives (docs/superpowers/specs/2026-12-06-planrun-claude-integration-design.md §7).
    #[rustfmt::skip]
    #[test]
    fn every_command_has_its_agent_mode() {
        let want = [
            ("check", Mode::Safe), ("show", Mode::Safe), ("run", Mode::DryRunOnly),
            ("resume", Mode::Interactive), ("status", Mode::Safe), ("list", Mode::Safe),
            ("tui", Mode::Interactive), ("generate", Mode::Safe), ("scratch new", Mode::Safe),
            ("scratch list", Mode::Safe), ("scratch prune", Mode::DryRunOnly),
            ("capabilities", Mode::DryRunOnly), ("update", Mode::Interactive),
        ];
        let got: Vec<(String, Option<Mode>)> = entries().into_iter().map(|e| (e.path, e.mode)).collect();
        let want: Vec<(String, Option<Mode>)> = want.iter().map(|(p, m)| ((*p).to_owned(), Some(*m))).collect();
        assert_eq!(got, want);
    }

    #[test]
    fn the_line_parses_with_and_without_a_note() {
        assert_eq!(
            parse_line("Agent: safe."),
            (Some(Mode::Safe), String::new())
        );
        assert_eq!(
            parse_line("Agent: dry-run-only. Only without --apply."),
            (Some(Mode::DryRunOnly), "Only without --apply.".to_owned())
        );
        assert_eq!(parse_line("Agent: careful."), (None, String::new()));
        for mode in [Mode::Safe, Mode::DryRunOnly, Mode::Interactive] {
            assert_eq!(Mode::parse(mode.as_str()), Some(mode));
        }
        assert_eq!(parse_line(""), (None, String::new()));
    }

    #[test]
    fn an_entry_has_its_usage_and_about() {
        let all = entries();
        let check = all.iter().find(|e| e.path == "check");
        let check = check.unwrap_or_else(|| panic!("no check"));
        assert!(check.usage.starts_with("planrun check "), "{}", check.usage);
        assert!(
            check.about.starts_with("Parse and check a plan"),
            "{}",
            check.about
        );
    }
}
