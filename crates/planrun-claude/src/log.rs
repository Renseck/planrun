//! The hook log (hook-io.md, Log): `~/.planrun/claude-hooks.log`, JSONL, one line per hook run
//! with the eleven fields in order. Above 1 MB the file is copied to `.log.1` and emptied; the
//! rotation and the append run under a lock of 500 ms. Writing never fails the hook.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;

use crate::Decision;
use crate::input::text;
use crate::{lock, time};

/// Above this size the log rotates.
const ROTATE_AT: u64 = 1_048_576;

/// One log line's fields.
pub(crate) struct Line<'a> {
    pub(crate) version: &'a str,
    pub(crate) hook: &'a str,
    pub(crate) payload: Option<&'a Value>,
    pub(crate) rule: Option<&'a str>,
    pub(crate) decision: Decision,
    pub(crate) arg: Option<&'a str>,
    pub(crate) ms: u128,
}

/// `~/.planrun/claude-hooks.log` (`USERPROFILE`, else `HOME`).
pub(crate) fn default_path() -> PathBuf {
    let home = std::env::var_os("USERPROFILE")
        .filter(|v| !v.is_empty())
        .or_else(|| std::env::var_os("HOME"))
        .map_or_else(PathBuf::new, PathBuf::from);
    home.join(".planrun").join("claude-hooks.log")
}

/// The line's JSON text, fields in the contract's order, with its newline.
pub(crate) fn format(line: &Line<'_>, ts: &str) -> String {
    let s = |v: Option<&str>| v.map_or_else(|| "null".to_owned(), |v| Value::from(v).to_string());
    let event = text(line.payload, "hook_event_name").unwrap_or("");
    format!(
        "{{\"ts\":{},\"v\":{},\"hook\":{},\"event\":{},\"tool\":{},\"sid\":{},\"rule\":{},\"decision\":{},\"arg\":{},\"tu\":{},\"ms\":{}}}\n",
        s(Some(ts)),
        s(Some(line.version)),
        s(Some(line.hook)),
        s(Some(event)),
        s(text(line.payload, "tool_name")),
        s(Some(text(line.payload, "session_id").unwrap_or(""))),
        s(line.rule),
        s(Some(line.decision.as_str())),
        s(line.arg),
        s(text(line.payload, "tool_use_id")),
        line.ms
    )
}

/// Appends the line to `path`, rotating first when the file is above 1 MB.
pub(crate) fn write(path: &Path, line: &Line<'_>) {
    let text = format(line, &time::now());
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _guard = lock::take(&path.with_extension("log.lock"), Duration::from_millis(500));
    rotate(path);
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path);
    if let Ok(mut file) = file {
        let _ = file.write_all(text.as_bytes());
    }
}

fn rotate(path: &Path) {
    let big = std::fs::metadata(path).is_ok_and(|m| m.len() > ROTATE_AT);
    if !big {
        return;
    }
    let mut old = path.as_os_str().to_owned();
    old.push(".1");
    if std::fs::copy(path, PathBuf::from(old)).is_ok() {
        let _ = std::fs::write(path, b"");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line<'a>(payload: Option<&'a Value>) -> Line<'a> {
        Line {
            version: "1.2.3",
            hook: "pre-edit",
            payload,
            rule: Some("plan-generated"),
            decision: Decision::Context,
            arg: None,
            ms: 42,
        }
    }

    #[test]
    fn the_fields_in_order_with_nulls_and_escapes() {
        let payload = serde_json::json!({
            "session_id": "s\"1", "hook_event_name": "PreToolUse", "tool_name": "Write", "tool_use_id": "t1"
        });
        let text = format(&line(Some(&payload)), "2026-12-06T10:00:00.000Z");
        assert_eq!(
            text,
            "{\"ts\":\"2026-12-06T10:00:00.000Z\",\"v\":\"1.2.3\",\"hook\":\"pre-edit\",\"event\":\"PreToolUse\",\"tool\":\"Write\",\"sid\":\"s\\\"1\",\"rule\":\"plan-generated\",\"decision\":\"context\",\"arg\":null,\"tu\":\"t1\",\"ms\":42}\n"
        );
        let empty = format(&line(None), "t");
        assert!(
            empty.contains("\"event\":\"\",\"tool\":null,\"sid\":\"\""),
            "{empty}"
        );
    }

    #[test]
    fn a_big_log_rotates_before_the_line() {
        let dir = std::env::temp_dir().join(format!("planrun-claude-log-{}", std::process::id()));
        let path = dir.join("claude-hooks.log");
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
        std::fs::write(&path, vec![b'x'; 1_048_577]).unwrap_or_else(|e| panic!("{e}"));
        write(&path, &line(None));
        let now = std::fs::read_to_string(&path).unwrap_or_default();
        assert_eq!(now.lines().count(), 1, "{now}");
        let old = std::fs::metadata(dir.join("claude-hooks.log.1")).map(|m| m.len());
        assert_eq!(old.unwrap_or(0), 1_048_577);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
