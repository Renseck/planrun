//! The repo key, the file name and the entry grammar against DevReady's vectors (vendored, with a
//! drift check against the sibling clone), and the lookup against a fixture repository.

use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use sha2::{Digest, Sha256};

use super::{file_name, folder, key_from_url, lookup, path_key};
use crate::fixture::Fixture;
use crate::policy::{PolicyClass, RepoSource, parse_entry};

/// DevReady's `docs/design/repo-vectors.json`, vendored.
const VECTORS: &str = include_str!("../../../tests/fixtures/devready-repo-vectors.json");

/// The SHA-256 of the vendored copy (LF line endings): a hand edit fails
/// `the_vendored_vectors_are_unchanged`. Re-vendoring updates both.
const VECTORS_SHA256: &str = "e9bf623ccc1ffc5d8b7088b6cd1fb63142d750479ccfca5b3776b47aa9c4263e";

#[derive(Deserialize)]
struct Vectors {
    version: u64,
    keys: Vec<KeyCase>,
    names: Vec<NameCase>,
    entries: Vec<EntryCase>,
}

#[derive(Deserialize)]
struct KeyCase {
    url: String,
    key: Option<String>,
}

#[derive(Deserialize)]
struct NameCase {
    key: String,
    name: String,
}

#[derive(Deserialize)]
struct EntryCase {
    entry: String,
    valid: bool,
}

fn lf(text: &str) -> String {
    text.replace("\r\n", "\n")
}

fn vectors() -> Vectors {
    serde_json::from_str(VECTORS).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn the_vendored_vectors_are_unchanged() {
    let hash = Sha256::digest(lf(VECTORS).as_bytes());
    let hex: String = hash.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(
        hex, VECTORS_SHA256,
        "tests/fixtures/devready-repo-vectors.json is not the vendored copy: copy DevReady's \
         docs/design/repo-vectors.json over it and update VECTORS_SHA256"
    );
    assert_eq!(vectors().version, 1);
}

/// The sibling DevReady clone's vectors equal the vendored copy. No clone, or a clone without
/// the file: a SKIPPED line straight to the process's stderr, which libtest does not capture
/// (it captures `eprintln!`), so every `cargo test` run shows it.
#[test]
fn the_vendored_vectors_equal_devready_s() {
    let clone = std::env::var_os("PLANRUN_DEVREADY_CLONE")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../DevReady"));
    let file = clone.join("docs/design/repo-vectors.json");
    let Ok(theirs) = std::fs::read_to_string(&file) else {
        let line = format!(
            "SKIPPED: no {}; repo vectors not compared\n",
            file.display()
        );
        let _ = std::io::stderr().lock().write_all(line.as_bytes());
        return;
    };
    assert!(
        lf(&theirs) == lf(VECTORS),
        "DevReady's repo vectors changed: copy {} over tests/fixtures/devready-repo-vectors.json \
         and update VECTORS_SHA256",
        file.display()
    );
}

#[test]
fn every_key_vector_holds() {
    for case in vectors().keys {
        assert_eq!(key_from_url(&case.url), case.key, "{:?}", case.url);
    }
}

#[test]
fn every_name_vector_holds() {
    for case in vectors().names {
        assert_eq!(file_name(&case.key), case.name, "{:?}", case.key);
    }
}

#[test]
fn every_entry_vector_holds() {
    for case in vectors().entries {
        let parsed = parse_entry(&case.entry, PolicyClass::Build);
        assert_eq!(parsed.is_ok(), case.valid, "{:?}: {parsed:?}", case.entry);
    }
}

#[test]
fn a_path_key_is_the_lower_case_root_with_forward_slashes() {
    assert_eq!(path_key("C:\\Src\\Repo\\"), "path:c:/src/repo");
    assert_eq!(path_key("C:/Src/Repo"), "path:c:/src/repo");
}

#[test]
fn the_folder_is_the_variable_or_the_home_one() {
    let home = Some(PathBuf::from("h"));
    assert_eq!(
        folder(Some(OsString::from("x")), home.clone()),
        Some(PathBuf::from("x"))
    );
    assert_eq!(
        folder(Some(OsString::new()), home.clone()),
        Some(Path::new("h").join(".devready").join("repos"))
    );
    assert_eq!(
        folder(None, home),
        Some(Path::new("h").join(".devready").join("repos"))
    );
    assert_eq!(folder(None, None), None);
}

fn write_repo_file(fixture: &Fixture, name: &str, text: &str) -> PathBuf {
    let dir = fixture.repos();
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap_or_else(|e| panic!("{e}"));
    path
}

#[test]
fn the_lookup_reads_the_file_of_the_origin_s_key() {
    let fixture = Fixture::greeter(false);
    let none = lookup(fixture.path(), &fixture.env());
    assert_eq!(
        none.source(),
        &RepoSource::Missing {
            why: "no repo file".to_owned()
        }
    );
    fixture.git(&[
        "remote",
        "add",
        "origin",
        "https://token@github.com/Renseck/Greeter.git",
    ]);
    let key = "github.com/renseck/greeter";
    let text =
        format!(r#"{{ "schema": 1, "key": "{key}", "classes": {{ "make test": "build" }} }}"#);
    let path = write_repo_file(&fixture, "github.com_renseck_greeter.json", &text);
    let found = lookup(fixture.path(), &fixture.env());
    assert_eq!(
        found.source(),
        &RepoSource::Found {
            key: key.to_owned(),
            path: path.display().to_string(),
            entries: 1,
        }
    );
    std::fs::write(&path, "{").unwrap_or_else(|e| panic!("{e}"));
    let invalid = lookup(fixture.path(), &fixture.env());
    let why = invalid.source().to_string();
    assert!(
        why.starts_with(&format!(
            "none (invalid: {}: not a repo file",
            path.display()
        )),
        "{why}"
    );
}

#[test]
fn without_an_origin_the_key_is_the_main_work_tree_s_path() {
    let fixture = Fixture::greeter(false);
    let top = fixture.git(&["rev-parse", "--path-format=absolute", "--show-toplevel"]);
    let key = path_key(top.trim());
    let text = format!(r#"{{ "schema": 1, "key": "{key}" }}"#);
    write_repo_file(&fixture, &file_name(&key), &text);
    let found = lookup(fixture.path(), &fixture.env());
    assert!(
        matches!(found.source(), RepoSource::Found { key: k, .. } if *k == key),
        "{}",
        found.source()
    );
    let sub = fixture.path().join("src");
    let from_sub = lookup(&sub, &fixture.env());
    assert!(matches!(from_sub.source(), RepoSource::Found { .. }));
}

#[test]
fn outside_a_repository_git_fails() {
    let fixture = Fixture::greeter(false);
    let outside = fixture.outside();
    let found = lookup(&outside, &fixture.env());
    assert!(
        found.source().to_string().starts_with("none (git failed: "),
        "{}",
        found.source()
    );
}
