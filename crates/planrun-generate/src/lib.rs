//! `planrun generate` (decision D105): a plan written from verified commits and a prose file,
//! run once in a worktree at the base, and proved by a round trip through the parser.
//!
//! This crate joins what D2 keeps apart: it reads git and runs the plan through planrun-exec,
//! and writes and reads it through planrun-parse. Neither of those depends on it.
//!
//! - [`prose`]: the prose file, everything git cannot know.
//! - [`history`]: the commits of `<base>..<head>`, one per task.
//! - [`build`]: commits and prose to the draft [`planrun_parse::write::WritePlan`].
//! - [`encode`]: planrun's derived step for a file plan text cannot carry (D123).
//! - [`limit`]: Windows' path limit, checked before the run's worktree is made (D113).
//! - [`preflight`]: the commands the run would stop on, found before it (D119).
//! - [`run`]: the one run, the recording, the final plan and its checks.
//! - [`kept`]: a failing script's full output, kept in the scratch (D118).
//! - [`ledger`]: the tasks that passed in earlier runs of the scratch, reused (D122).
//! - [`since`]: `--since`, the previous plan's unchanged leading tasks.
//! - [`verdict`]: the JSON verdict.

#![forbid(unsafe_code)]

pub mod build;
pub mod encode;
pub mod error;
pub mod history;
pub mod kept;
pub mod ledger;
pub mod limit;
pub mod preflight;
pub mod prose;
pub mod run;
pub mod since;
pub mod verdict;

pub use error::{ContentRefusal, GenerateError};
