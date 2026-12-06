//! The first line of a plan that `planrun generate` wrote (decision D103).

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::ids::ObjectId;

/// What the marker line of a generated plan says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GeneratedMarker {
    /// The built-in format the plan is written in (`assay`).
    pub format: Box<str>,
    /// The version of the planrun that wrote it.
    pub planrun: Box<str>,
    /// The commit the plan starts from.
    pub base: ObjectId,
    /// The last commit the plan was generated from.
    pub head: ObjectId,
    /// The SHA-256 of the prose file, 64 lowercase hex.
    pub prose: Box<str>,
    /// One fingerprint per task, 12 lowercase hex each (`--since`).
    pub tasks: Vec<Box<str>>,
    /// False for a `--no-replay` draft: nothing was run.
    pub verified: bool,
    /// How many leading tasks `--since` took from an earlier plan.
    pub reused: u32,
    /// The SHA-256 of the text after the marker line, line endings as LF, 64 lowercase hex.
    pub sha256: Box<str>,
}

impl GeneratedMarker {
    /// The marker line, without its line ending.
    pub fn line(&self) -> String {
        let mut line = String::from("<!-- planrun-generate v1");
        let _ = write!(
            line,
            " format={} planrun={} base={} head={} prose={} tasks={} verified={} reused={} \
             sha256={} -->",
            self.format,
            self.planrun,
            self.base,
            self.head,
            self.prose,
            self.tasks.join(","),
            if self.verified { "yes" } else { "no" },
            self.reused,
            self.sha256
        );
        line
    }
}
