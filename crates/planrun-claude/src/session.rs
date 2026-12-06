//! SessionStart (hook-io.md, Events): the rules' lines, at most 12; nothing without the
//! capability (D108).

use crate::{Config, Outcome};

/// The kit's SessionStart budget: 11 generated lines plus 1 project line.
pub(crate) const MAX_LINES: usize = 12;

/// The lines `planrun claude context` prints and SessionStart injects.
pub(crate) fn lines(config: &Config) -> Vec<String> {
    let mut lines: Vec<String> = config
        .rules
        .session
        .iter()
        .map(|l| l.replace("{version}", &config.version))
        .collect();
    if cfg!(feature = "conformance") {
        // The kit fixture's project line (kit runtime-b.md, Conformance).
        lines.push(format!("Project line for {}.", config.version));
    }
    lines.truncate(MAX_LINES);
    lines
}

/// The hook: the lines as additionalContext when planrun may act.
pub(crate) fn start(config: &Config) -> Outcome {
    if !config.capable {
        return Outcome::none();
    }
    Outcome::context("SessionStart", &lines(config), None)
}
