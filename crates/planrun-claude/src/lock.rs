//! Cross-process locks (hook-io.md, State and locks; kit runtime-b.md): a lock file created
//! exclusively, held while the guard lives. A hook waits at most its limit and then goes on
//! without the lock; a lock file older than [`STALE`] is a crashed holder's and is removed.

use std::fs::OpenOptions;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

/// A lock file this old belongs to a process that died holding it.
const STALE: Duration = Duration::from_secs(30);

/// A held lock; dropping it removes the lock file.
#[derive(Debug)]
pub(crate) struct Guard {
    path: Option<PathBuf>,
}

impl Drop for Guard {
    fn drop(&mut self) {
        if let Some(path) = self.path.take() {
            let _ = std::fs::remove_file(path);
        }
    }
}

/// Takes the lock `path` within `limit`; on timeout returns a guard that holds nothing (the
/// caller goes on, as hook-io.md says).
pub(crate) fn take(path: &Path, limit: Duration) -> Guard {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let until = Instant::now() + limit;
    loop {
        if OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .is_ok()
        {
            return Guard {
                path: Some(path.to_path_buf()),
            };
        }
        if stale(path) {
            let _ = std::fs::remove_file(path);
            continue;
        }
        if Instant::now() >= until {
            return Guard { path: None };
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn stale(path: &Path) -> bool {
    let modified = std::fs::metadata(path).and_then(|m| m.modified());
    let Ok(modified) = modified else {
        return false;
    };
    SystemTime::now()
        .duration_since(modified)
        .is_ok_and(|age| age > STALE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_lock_times_out_and_a_dropped_one_is_free() {
        let dir = std::env::temp_dir().join(format!("planrun-claude-lock-{}", std::process::id()));
        let path = dir.join("x.lock");
        let held = take(&path, Duration::from_millis(100));
        assert!(held.path.is_some());
        let start = Instant::now();
        let second = take(&path, Duration::from_millis(50));
        assert!(second.path.is_none());
        assert!(start.elapsed() >= Duration::from_millis(50));
        drop(held);
        let third = take(&path, Duration::from_millis(50));
        assert!(third.path.is_some());
        drop(third);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
