//! Why `planrun generate` wrote no plan. Each kind has a stable kebab-case code for the JSON
//! verdict.

use planrun_exec::git::GitError;

/// Why no plan was written (D3: no partial plan).
#[derive(Debug, thiserror::Error)]
pub enum GenerateError {
    /// The prose file does not read.
    #[error("the prose file: {0}")]
    Prose(String),
    /// The range holds something that is not one commit per task.
    #[error("{0}")]
    Range(String),
    /// The prose file and the commits do not describe the same tasks, or a task lacks what the
    /// quality floor asks (D105).
    #[error("{0}")]
    Refused(String),
    /// A file cannot be written as plan text.
    #[error("{path} in {task}: {why}")]
    Content {
        /// The task.
        task: String,
        /// The path.
        path: String,
        /// Why.
        why: String,
    },
    /// Commands the run would stop on: Destructive scripts the prose file does not skip
    /// (D119), one line each.
    #[error("{} would stop the run (--auto read,build,modify): skip them in the prose file or \
             change them:\n  {}", count(.0.len(), "command"), .0.join("\n  "))]
    NeedsQuestion(Vec<String>),
    /// The run's worktree plus the longest tracked path would pass Windows' path limit (D113).
    #[error("{0}")]
    PathTooLong(String),
    /// The run stopped, or what it produced is not the commits'.
    #[error("{0}")]
    Run(String),
    /// The written plan does not read back as the plan that ran.
    #[error("the round trip failed: {0}")]
    RoundTrip(String),
    /// A git call failed.
    #[error(transparent)]
    Git(#[from] GitError),
    /// A file operation failed.
    #[error("{0}")]
    Io(String),
}

/// `1 command`, `2 commands`.
fn count(n: usize, noun: &str) -> String {
    if n == 1 {
        format!("1 {noun}")
    } else {
        format!("{n} {noun}s")
    }
}

impl GenerateError {
    /// The stable code.
    pub fn code(&self) -> &'static str {
        match self {
            GenerateError::Prose(_) => "bad-prose",
            GenerateError::Range(_) => "bad-range",
            GenerateError::Refused(_) => "refused",
            GenerateError::Content { .. } => "unwritable-content",
            GenerateError::NeedsQuestion(_) => "needs-question",
            GenerateError::PathTooLong(_) => "path-too-long",
            GenerateError::Run(_) => "run-failed",
            GenerateError::RoundTrip(_) => "round-trip",
            GenerateError::Git(_) => "git",
            GenerateError::Io(_) => "io",
        }
    }
}
