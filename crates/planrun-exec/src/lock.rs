//! One planrun per repository (decisions D77, D90): `<git-dir>/planrun/lock`, held with
//! `File::try_lock` for the whole run, prompts included, by every plan's run and resume. The
//! operating system releases it when the process ends, however it ends, so there is no stale
//! lock. The holder's process id goes into `lock.pid` for the message only: on Windows a locked
//! file cannot be read by another process, and the file stays when its run ends.
//!
//! A run also holds `lock.live`, taken with a blocking `File::lock` once `lock` is held, so that
//! [`live`] can see a run in progress without trying `lock`: a try there would make a starting
//! run fail, while a probe that holds `lock.live` for a moment only makes it wait.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io;
use std::path::Path;

/// The held lock; dropping it releases it.
#[derive(Debug)]
pub struct RunLock {
    _file: File,
    _live: File,
}

/// Why the lock was not taken.
#[derive(Debug, thiserror::Error)]
pub enum LockError {
    /// Another planrun holds it.
    #[error("another planrun is running in this repository{}", pid_note(.pid))]
    Held {
        /// The holder's process id, as it wrote it.
        pid: Option<u32>,
    },
    /// The lock file could not be made or locked.
    #[error("the run lock: {0}")]
    Io(#[from] io::Error),
}

fn pid_note(pid: &Option<u32>) -> String {
    pid.map(|p| format!(" (process {p})")).unwrap_or_default()
}

fn open(dir: &Path, name: &str) -> io::Result<File> {
    OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join(name))
}

/// Takes the lock in `dir` (`<git-dir>/planrun`), creating the directory, or says who holds it.
/// Once `lock` is held, `lock.live` is taken too, waiting while a [`live`] probe holds it.
pub fn acquire(dir: &Path) -> Result<RunLock, LockError> {
    fs::create_dir_all(dir)?;
    let file = open(dir, "lock")?;
    match file.try_lock() {
        Ok(()) => {
            let live = open(dir, "lock.live")?;
            live.lock()?;
            fs::write(dir.join("lock.pid"), std::process::id().to_string())?;
            Ok(RunLock {
                _file: file,
                _live: live,
            })
        }
        Err(TryLockError::WouldBlock) => Err(LockError::Held { pid: holder(dir) }),
        Err(TryLockError::Error(e)) => Err(LockError::Io(e)),
    }
}

/// Whether a run holds the lock in `dir` now (D90): one try on `lock.live`, let go at once.
/// Creates and writes nothing; `false` when there is no `lock.live` yet. A run that is between
/// taking `lock` and `lock.live` is not seen.
pub fn live(dir: &Path) -> io::Result<bool> {
    let file = match OpenOptions::new().read(true).open(dir.join("lock.live")) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e),
    };
    match file.try_lock() {
        Ok(()) => Ok(false),
        Err(TryLockError::WouldBlock) => Ok(true),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

/// The process id in `lock.pid`, for a message: it may name a run that has ended.
pub fn holder(dir: &Path) -> Option<u32> {
    fs::read_to_string(dir.join("lock.pid"))
        .ok()
        .and_then(|s| s.trim().parse().ok())
}

// The tests live in `tests/lock.rs`, a binary of their own: on Unix a `flock` lock belongs to
// the open file description, which a `fork` by any other test in the same process shares until
// its `exec`, so a dropped lock can still look held for a moment.
