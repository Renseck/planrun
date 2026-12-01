//! Parsing DevReady's effects file. The classes it gives are in `tests.rs`, with the other
//! classifier tables.

use std::path::Path;

use super::{DevReadyEffects, EffectsError, EffectsSource};

const FIXTURE: &str = include_str!("../../../../tests/fixtures/devready-effects.json");

fn parse(text: &str) -> Result<DevReadyEffects, EffectsError> {
    DevReadyEffects::parse(text, Path::new("x/devready-effects.json"))
}

fn refused(text: &str) -> EffectsError {
    match parse(text) {
        Ok(_) => panic!("accepted: {text}"),
        Err(e) => e,
    }
}

fn file(functions: &str) -> String {
    format!(r#"{{ "schema": 1, "devready": "9.9.9", "functions": {{ {functions} }} }}"#)
}

#[test]
fn the_fixture_parses_and_names_its_source() {
    let effects = parse(FIXTURE).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(effects.len(), 14);
    let source = effects.source();
    assert_eq!(
        source,
        &EffectsSource::Found {
            version: "0.0.0-fixture".to_owned(),
            path: Path::new("x/devready-effects.json").display().to_string(),
        }
    );
    assert!(source.to_string().starts_with("0.0.0-fixture from x"));
}

#[test]
fn missing_says_why() {
    let effects = DevReadyEffects::missing("DevReady not installed");
    assert!(effects.is_empty());
    assert_eq!(
        effects.source().to_string(),
        "none (DevReady not installed)"
    );
    assert_eq!(
        DevReadyEffects::default().source().to_string(),
        "none (not looked up)"
    );
}

#[test]
fn unknown_fields_are_ignored() {
    let text = r#"{ "schema": 1, "devready": "1", "new": [1], "functions": {
        "x": { "effects": "read", "returns": "text" } } }"#;
    let effects = parse(text).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(effects.len(), 1);
}

#[test]
fn a_bad_file_is_refused_whole() {
    #[rustfmt::skip]
    let rows: Vec<(String, &str)> = vec![
        (r#"{ "schema": 2, "devready": "1", "functions": {} }"#.to_owned(), "unknown schema 2"),
        (r#"{ "devready": "1", "functions": {} }"#.to_owned(), "not a DevReady effects file: no numeric `schema`"),
        ("{ not json".to_owned(), "not a DevReady effects file: "),
        (r#"{ "schema": 1, "functions": {} }"#.to_owned(), "not a DevReady effects file: missing field `devready`"),
        (file(r#""x": { "effects": "write" }"#), "`x`: unknown effects `write`"),
        (file(r#""x": { "agent": "safe" }"#), "`x`: missing field `effects`"),
        (file(r#""x": { "effects": "modify", "preview": "DryRun" }"#), "`x`: `DryRun` is not one -Switch"),
        (file(r#""x": { "effects": "modify", "apply": "-A -B" }"#), "`x`: `-A -B` is not one -Switch"),
        (file(r#""x": { "effects": "modify", "apply": "-" }"#), "`x`: `-` is not one -Switch"),
    ];
    for (text, message) in rows {
        let error = refused(&text);
        assert!(error.to_string().starts_with(message), "{text}: {error}");
    }
}

#[test]
fn names_equal_ignoring_case_are_refused() {
    #[rustfmt::skip]
    let rows = [
        r#""Replace": { "effects": "read" }, "replace": { "effects": "read" }"#,
        r#""x": { "effects": "read" }, "x": { "effects": "destructive" }"#,
    ];
    for functions in rows {
        let error = refused(&file(functions));
        assert!(
            error.to_string().ends_with("named twice (ignoring case)"),
            "{functions}: {error}"
        );
    }
}
