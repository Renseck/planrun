//! DevReady's generated `devready-effects.json` in the sibling clone `../DevReady` (decision
//! D100): planrun must still accept the file DevReady actually produces. Ignored by default, so
//! CI and fresh clones stay green:
//! `cargo test -p planrun-exec --test local_devready_effects -- --ignored --nocapture`.
//!
//! It reads the clone's file, never the installed module's.

use std::path::Path;

use planrun_exec::policy::{DevReadyEffects, EffectsSource};

#[test]
#[ignore = "needs the DevReady clone next to this repository"]
fn local_devready_effects() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../DevReady/module/DevReady/devready-effects.json");
    let Ok(text) = std::fs::read_to_string(&path) else {
        println!("{}: not found, skipped", path.display());
        return;
    };
    let effects =
        DevReadyEffects::parse(&text, &path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let EffectsSource::Found { version, .. } = effects.source() else {
        panic!("{}: no version", path.display());
    };
    println!(
        "{}: DevReady {version}, {} functions",
        path.display(),
        effects.len()
    );
    assert!(effects.len() > 50, "only {} functions", effects.len());
}
