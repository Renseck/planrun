//! Per-session state (hook-io.md, State and locks): files in the state folder named after the
//! session id. A once-marker `<sid>.<name>.once` is created exclusively and holds the tool call
//! that made it, so the handlers of one call tell their own call (`same-call`) from a later one
//! (`again`). The state file `<sid>.json` is read, decided on and saved under the lock
//! `<sid>.lock`. Files older than 7 days go when a session writes its first one.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::lock;

/// State files older than this are pruned.
const KEEP: Duration = Duration::from_secs(7 * 24 * 3600);

/// How long a hook waits for the session's state lock before it goes on without it.
const LOCK_LIMIT: Duration = Duration::from_secs(5);

/// The session's state file, `<sid>.json`: the plan files denied once, and runtime A's
/// edit-streak fields, kept as they are (planrun implements no edit-streak).
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Session {
    /// Normalised, lower-case paths plan-gate denied once.
    #[serde(default)]
    pub(crate) plan_gate_denied: Vec<String>,
    #[serde(default)]
    edit_keys: Vec<Value>,
    #[serde(default)]
    edit_streak_denied: Vec<Value>,
}

/// Runs `body` on the session's state under its lock, and saves the state when `body` says so.
/// Parallel tool calls run their hooks at the same time; unlocked, they lose updates (P5).
pub(crate) fn with_session<T>(
    dir: &Path,
    session: &str,
    body: impl FnOnce(&mut Session) -> (T, bool),
) -> T {
    let _guard = lock::take(&path(dir, session, ".lock"), LOCK_LIMIT);
    let file = path(dir, session, ".json");
    let mut state: Session = std::fs::read_to_string(&file)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let (result, save) = body(&mut state);
    if save {
        let new = !file.exists();
        let _ = std::fs::create_dir_all(dir);
        if let Ok(text) = serde_json::to_string(&state) {
            let _ = std::fs::write(&file, text);
        }
        if new {
            prune(dir);
        }
    }
    result
}

/// What a once-marker says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Once {
    /// This call made it.
    First,
    /// Another handler of the same call made it.
    SameCall,
    /// An earlier call made it.
    Again,
}

/// The session id as a file name: anything but `[A-Za-z0-9_-]` becomes `_`.
pub(crate) fn file_stem(session: &str) -> String {
    session
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// `<dir>/<sid><suffix>`.
pub(crate) fn path(dir: &Path, session: &str, suffix: &str) -> PathBuf {
    dir.join(format!("{}{suffix}", file_stem(session)))
}

/// Registers `name` for the session once: the first call writes its tool call id.
pub(crate) fn once(dir: &Path, session: &str, name: &str, call: Option<&str>) -> Once {
    let _ = std::fs::create_dir_all(dir);
    let marker = path(dir, session, &format!(".{name}.once"));
    let created = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&marker);
    let Ok(mut file) = created else {
        let seen = std::fs::read_to_string(&marker).unwrap_or_default();
        if seen.is_empty() || call.is_some_and(|c| c == seen) {
            return Once::SameCall;
        }
        return Once::Again;
    };
    let id = call.map_or_else(fresh_id, str::to_owned);
    let _ = file.write_all(id.as_bytes());
    drop(file);
    prune(dir);
    Once::First
}

/// An id for a call without one: the clock and the process, unique enough for one machine.
fn fresh_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("call-{}-{nanos}", std::process::id())
}

/// Removes `.json` and `.once` files older than 7 days.
pub(crate) fn prune(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let now = SystemTime::now();
    for entry in entries.flatten() {
        let path = entry.path();
        let ext = path.extension().and_then(|e| e.to_str());
        if !matches!(ext, Some("json" | "once")) {
            continue;
        }
        let old = entry
            .metadata()
            .and_then(|m| m.modified())
            .is_ok_and(|t| now.duration_since(t).is_ok_and(|age| age > KEEP));
        if old {
            let _ = std::fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn once_tells_the_first_the_same_call_and_a_later_one() {
        let dir = std::env::temp_dir().join(format!("planrun-claude-once-{}", std::process::id()));
        assert_eq!(once(&dir, "s/1", "rule-x", Some("t1")), Once::First);
        assert_eq!(once(&dir, "s/1", "rule-x", Some("t1")), Once::SameCall);
        assert_eq!(once(&dir, "s/1", "rule-x", Some("t2")), Once::Again);
        assert_eq!(once(&dir, "s/1", "rule-y", None), Once::First);
        assert!(dir.join("s_1.rule-x.once").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
