//! Windows' path limit and the run's worktree (D113): `generate` refuses up front when the
//! worktree's path plus the longest path the run checks out would pass the budget, instead of
//! failing later in git or a build tool.

use std::path::Path;

use planrun_exec::git::Git;

use crate::GenerateError;

/// Windows' limit of 260 characters, less room for git's lock files and the temporary names
/// build tools add.
pub const BUDGET: usize = 240;

/// The budget on this platform: [`BUDGET`] on Windows, none elsewhere.
pub fn budget() -> Option<usize> {
    cfg!(windows).then_some(BUDGET)
}

/// The longest path tracked at any of `revs`.
pub fn longest_tracked(git: &Git, revs: &[&str]) -> Result<String, GenerateError> {
    let mut longest = String::new();
    for rev in revs {
        let out = git.run(&["ls-tree", "-r", "-z", "--name-only", rev], None, &[])?;
        for name in out.split(|b| *b == 0) {
            let name = String::from_utf8_lossy(name);
            if name.chars().count() > longest.chars().count() {
                longest = name.into_owned();
            }
        }
    }
    Ok(longest)
}

/// Refuses when `worktree`, a separator and `longest` pass `budget` characters.
pub fn check(worktree: &Path, longest: &str, budget: usize) -> Result<(), GenerateError> {
    let length = worktree.to_string_lossy().chars().count() + 1 + longest.chars().count();
    if length <= budget {
        return Ok(());
    }
    Err(GenerateError::PathTooLong(format!(
        "the run's worktree {} plus the longest tracked path ({longest}) is {length} characters, \
         over {budget} (Windows' limit is 260): make the scratch again under a short \
         PLANRUN_SCRATCH_DIR (for example C:\\ps)",
        worktree.display()
    )))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use planrun_exec::scratch::{Info, Scratch};

    use super::*;

    /// The default scratch root on Rens' machine, `%LOCALAPPDATA%\planrun\scratch`.
    const ROOT: &str = r"C:\Users\rens_\AppData\Local\planrun\scratch";
    /// planrun's longest tracked path at 0.3.0 (125 characters).
    const LONGEST: &str = "crates/planrun-tui/tests/snapshots/resume__a_crashed_run_shows_in_history_its_preview_reads_only_and_resume_completes_it.snap";

    fn worktree(stem: &str) -> PathBuf {
        let scratch = Scratch {
            dir: PathBuf::from(ROOT).join(format!("planrun-{stem}")),
            info: Info {
                schema: 1,
                origin: "/r".to_owned(),
                origin_url: None,
                base: "0".repeat(40),
                plan: stem.to_owned(),
                created: 1,
            },
        };
        scratch.run_dir(stem).join("wt")
    }

    #[test]
    fn the_default_root_takes_a_47_character_stem_and_refuses_48() {
        assert_eq!(LONGEST.len(), 125);
        assert!(check(&worktree(&"s".repeat(47)), LONGEST, BUDGET).is_ok());
        let refused = check(&worktree(&"s".repeat(48)), LONGEST, BUDGET);
        let Err(e) = refused else {
            panic!("a 48-character stem passed");
        };
        assert_eq!(e.code(), "path-too-long");
        let text = e.to_string();
        assert!(text.contains("241 characters"), "{text}");
        assert!(text.contains("PLANRUN_SCRATCH_DIR"), "{text}");
    }

    #[test]
    fn p13s_scratch_fits_beside_the_clone() {
        let wt = worktree("2026-12-06-p13-claude-plugin");
        assert!(check(&wt, LONGEST, BUDGET).is_ok(), "{}", wt.display());
    }
}
