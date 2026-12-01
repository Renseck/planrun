//! The lookup without pwsh and without the disk: the variable, the probe's answer and the file
//! read are given.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use super::{Probed, VAR, locate_from, not_started};
use crate::policy::{DevReadyEffects, EffectsSource};
use crate::shell::{RunStatus, ShellError};

const FIXTURE: &str = include_str!("../../../tests/fixtures/devready-effects.json");

/// A file system with the fixture at `m/devready-effects.json` and `pinned.json`, a bad file at
/// `bad/devready-effects.json`, and nothing else.
fn read(path: &Path) -> io::Result<String> {
    let path = path.to_string_lossy().replace('\\', "/");
    match path.as_str() {
        "m/devready-effects.json" | "pinned.json" => Ok(FIXTURE.to_owned()),
        "bad/devready-effects.json" => Ok("{ \"schema\": 2 }".to_owned()),
        _ => Err(io::Error::from(io::ErrorKind::NotFound)),
    }
}

fn no_probe() -> Probed {
    panic!("the probe ran although the variable was set")
}

fn why(effects: &DevReadyEffects) -> String {
    match effects.source() {
        EffectsSource::Missing { why } => why.clone(),
        found => panic!("found: {found}"),
    }
}

fn found(effects: &DevReadyEffects) -> String {
    match effects.source() {
        EffectsSource::Found { version, path } => {
            format!("{version} {}", path.replace('\\', "/"))
        }
        missing => panic!("{missing}"),
    }
}

#[test]
fn the_variable_pins_the_file_without_a_probe() {
    let pinned = locate_from(Some(OsString::from("pinned.json")), no_probe, read);
    assert_eq!(found(&pinned), "0.0.0-fixture pinned.json");
    assert_eq!(pinned.len(), 14);
    let empty = locate_from(Some(OsString::new()), no_probe, read);
    assert_eq!(why(&empty), format!("disabled by {VAR}"));
    let absent = locate_from(Some(OsString::from("nowhere.json")), no_probe, read);
    assert!(
        why(&absent).starts_with("nowhere.json: "),
        "{}",
        why(&absent)
    );
}

#[test]
fn the_probe_finds_the_module_folder() {
    let base = || Probed::Base(PathBuf::from("m"));
    assert_eq!(
        found(&locate_from(None, base, read)),
        "0.0.0-fixture m/devready-effects.json"
    );
}

#[test]
fn every_failure_says_why() {
    #[rustfmt::skip]
    let rows: Vec<(Probed, &str)> = vec![
        (Probed::NotInstalled, "DevReady not installed"),
        (Probed::NoPwsh, "no pwsh"),
        (Probed::TimedOut, "probe timed out"),
        (Probed::Failed("Threw".to_owned()), "probe failed: Threw"),
        (Probed::Base(PathBuf::from("old")), "DevReady at old has no devready-effects.json"),
    ];
    for (probed, expected) in rows {
        let effects = locate_from(None, || probed, read);
        assert_eq!(why(&effects), expected);
        assert!(effects.is_empty());
    }
    let bad = locate_from(None, || Probed::Base(PathBuf::from("bad")), read);
    let text = why(&bad).replace('\\', "/");
    assert_eq!(
        text,
        "invalid file bad/devready-effects.json: unknown schema 2"
    );
}

#[test]
fn a_session_that_did_not_start_says_why() {
    let start = |status| ShellError::Start {
        shell: "pwsh",
        reason: "the prologue gave …".to_owned(),
        status,
    };
    let unavailable = ShellError::Unavailable {
        shell: "pwsh",
        reason: "not installed".to_owned(),
    };
    assert_eq!(not_started(unavailable), Probed::NoPwsh);
    assert_eq!(not_started(start(RunStatus::TimedOut)), Probed::TimedOut);
    let threw = not_started(start(RunStatus::Threw));
    assert_eq!(
        threw,
        Probed::Failed("the pwsh session did not start: the prologue gave …".to_owned())
    );
    let effects = locate_from(None, || threw, read);
    assert!(effects.is_empty());
    assert_eq!(
        why(&effects),
        "probe failed: the pwsh session did not start: the prologue gave …"
    );
}

#[test]
fn the_first_listed_module_wins() {
    let output = ["", "  C:\\first\\DevReady  ", "C:\\second\\DevReady"];
    assert_eq!(
        Probed::from_output(output),
        Probed::Base(PathBuf::from("C:\\first\\DevReady"))
    );
    assert_eq!(Probed::from_output(["", " "]), Probed::NotInstalled);
}
