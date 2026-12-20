//! The JSON verdict of `planrun generate --json` (D105): what the eval judges and an MCP tool
//! read.

use serde::Serialize;

/// The whole verdict.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Verdict {
    /// Always 1.
    pub schema: u32,
    /// A plan was written.
    pub ok: bool,
    /// The plan's path, when one was written.
    pub plan: Option<String>,
    /// The plan ran (false for a `--no-replay` draft).
    pub verified: bool,
    /// Leading tasks taken from an earlier plan (`--since`) or an earlier run (the ledger).
    pub reused: u32,
    /// Where the reused tasks come from: `since` or `ledger` (D122); absent when none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reused_from: Option<String>,
    /// The DevReady version whose effects file classed the run, when there was one.
    pub devready: Option<String>,
    /// Per task, in plan order.
    pub tasks: Vec<TaskVerdict>,
    /// Why no plan was written.
    pub error: Option<ErrorVerdict>,
    /// The files that keep a failing script's full output (D118); absent when none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kept: Vec<String>,
}

/// One task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TaskVerdict {
    /// Its id.
    pub id: String,
    /// Its fingerprint (12 hex).
    pub fingerprint: String,
    /// Taken from an earlier plan or an earlier run.
    pub reused: bool,
    /// The commands the run skipped, by index, with why.
    pub skipped: Vec<(usize, String)>,
}

/// Why no plan was written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ErrorVerdict {
    /// The stable code.
    pub code: String,
    /// The message.
    pub message: String,
}

impl Verdict {
    /// The verdict of a failure.
    pub fn failed(code: &str, message: String) -> Verdict {
        Verdict {
            schema: 1,
            ok: false,
            plan: None,
            verified: false,
            reused: 0,
            reused_from: None,
            devready: None,
            tasks: Vec::new(),
            error: Some(ErrorVerdict {
                code: code.to_owned(),
                message,
            }),
            kept: Vec::new(),
        }
    }

    /// As one line of JSON.
    pub fn json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|e| {
            format!(
                "{{\"schema\":1,\"ok\":false,\"error\":{{\"code\":\"json\",\"message\":\"{e}\"}}}}"
            )
        })
    }
}
