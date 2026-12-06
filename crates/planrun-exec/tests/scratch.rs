//! The scratch area (D107): a clone outside the repository, its `scratch.toml`, list and prune.

#[path = "../../../tests/support/fixture.rs"]
mod fixture;

use std::process::Command;

use fixture::Fixture;
use planrun_exec::scratch::{self, Selection, State};

fn git_in(f: &Fixture, dir: &std::path::Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .envs(f.env())
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

#[test]
fn a_scratch_is_a_clone_at_the_base_with_the_origin_url_and_nothing_in_the_repository() {
    let f = Fixture::greeter(false);
    f.git(&[
        "remote",
        "add",
        "origin",
        "https://github.com/example/greeter.git",
    ]);
    let before = f.status();
    let area = f.scratch_area();
    let made = scratch::create(&area, f.path(), "p1-greet", "HEAD", &f.env())
        .unwrap_or_else(|e| panic!("{e}"));
    let clone = made.clone_dir();
    assert_eq!(git_in(&f, &clone, &["rev-parse", "HEAD"]), made.info.base);
    assert_eq!(git_in(&f, &clone, &["config", "core.autocrlf"]), "false");
    assert_eq!(
        git_in(&f, &clone, &["config", "remote.origin.url"]),
        "https://github.com/example/greeter.git"
    );
    assert_eq!(
        git_in(&f, &clone, &["branch", "--show-current"]),
        "scratch/p1-greet"
    );
    assert_eq!(f.status(), before);
    assert_eq!(f.git(&["branch", "--list", "scratch/*"]).trim(), "");
    let again = scratch::create(&area, f.path(), "p1-greet", "HEAD", &f.env());
    assert!(matches!(again, Err(scratch::ScratchError::Exists(_))));
    let opened = scratch::open(&made.dir).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(opened, made);
}

#[test]
fn prune_selects_nothing_without_a_filter_and_removes_only_what_it_selects() {
    let f = Fixture::greeter(false);
    let area = f.scratch_area();
    for stem in ["one", "two"] {
        scratch::create(&area, f.path(), stem, "HEAD", &f.env()).unwrap_or_else(|e| panic!("{e}"));
    }
    std::fs::create_dir_all(area.join("not-a-scratch")).unwrap_or_else(|e| panic!("{e}"));
    let listed = scratch::list(&area, &f.env()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(listed.len(), 2);
    assert!(listed.iter().all(|l| l.state == State::New && l.bytes > 0));
    assert!(!listed.iter().any(|l| Selection::default().selects(l)));
    let pick = Selection {
        plan: Some("one".to_owned()),
        ..Selection::default()
    };
    let chosen: Vec<_> = listed.iter().filter(|l| pick.selects(l)).collect();
    assert_eq!(chosen.len(), 1);
    scratch::remove(&chosen[0].scratch).unwrap_or_else(|e| panic!("{e}"));
    let left = scratch::list(&area, &f.env()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].scratch.info.plan, "two");
    assert!(area.join("not-a-scratch").exists());
}
