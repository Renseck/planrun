//! The run lock (D77, D90), in a test binary of its own: no other test here spawns a process,
//! so no forked child shares a lock's open file description (`flock` on Unix) past its drop.

use std::fs::{self, OpenOptions};
use std::time::{Duration, Instant};

use planrun_exec::lock::{LockError, acquire, holder, live};

/// A fresh directory under the OS temp directory, not made yet.
fn temp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("planrun-lock-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

#[test]
fn a_second_holder_is_refused_until_the_first_lets_go() {
    let dir = temp("second");
    let first = acquire(&dir).unwrap_or_else(|e| panic!("{e}"));
    match acquire(&dir) {
        Err(LockError::Held { pid }) => assert_eq!(pid, Some(std::process::id())),
        other => panic!("{other:?}"),
    }
    drop(first);
    let again = acquire(&dir).unwrap_or_else(|e| panic!("{e}"));
    drop(again);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_run_is_live_while_it_holds_the_lock_and_the_probe_writes_nothing() {
    let dir = temp("live");
    assert!(!live(&dir).unwrap_or_else(|e| panic!("{e}")));
    assert!(!dir.exists(), "the probe created the directory");
    let run = acquire(&dir).unwrap_or_else(|e| panic!("{e}"));
    assert!(live(&dir).unwrap_or_else(|e| panic!("{e}")));
    drop(run);
    assert!(!live(&dir).unwrap_or_else(|e| panic!("{e}")));
    assert_eq!(
        holder(&dir),
        Some(std::process::id()),
        "lock.pid stays, shown only"
    );
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_run_that_starts_while_a_probe_holds_lock_live_waits_and_succeeds() {
    let dir = temp("wait");
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    let probe = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join("lock.live"))
        .unwrap_or_else(|e| panic!("{e}"));
    probe.try_lock().unwrap_or_else(|e| panic!("{e}"));
    let held = Duration::from_millis(300);
    let release = std::thread::spawn(move || {
        std::thread::sleep(held);
        drop(probe);
    });
    let start = Instant::now();
    let run = acquire(&dir).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        start.elapsed() >= held / 2,
        "acquire did not wait for the probe"
    );
    release
        .join()
        .unwrap_or_else(|_| panic!("the probe thread panicked"));
    drop(run);
    let _ = fs::remove_dir_all(dir);
}
