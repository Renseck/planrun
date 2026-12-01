//! The DevReady probe in a real pwsh (decision D100): a fake DevReady 999.0.0 in a folder put
//! first on `PSModulePath` is the one it finds. Prepended, not replacing the path: a pwsh whose
//! `PSModulePath` holds only that folder still puts the user's module folder first. The order
//! makes it deterministic; 999 makes a wrong pick obvious. Skipped without pwsh, unless
//! `PLANRUN_REQUIRE_SHELLS` is set (D63).

#[path = "../../../tests/support/fixture.rs"]
mod fixture;

use std::ffi::OsString;
use std::path::PathBuf;

use fixture::Fixture;
use planrun_exec::devready::{self, Probed};
use planrun_exec::shell::{SessionConfig, locate};
use planrun_model::Shell;

const FIXTURE: &str = include_str!("../../../tests/fixtures/devready-effects.json");

#[test]
fn the_probe_finds_the_first_devready_on_the_module_path() {
    if let Err(e) = locate(Shell::Pwsh) {
        assert!(std::env::var_os("PLANRUN_REQUIRE_SHELLS").is_none(), "{e}");
        eprintln!("skipped: {e}");
        return;
    }
    let f = Fixture::greeter(false);
    let modules = f.outside().join("modules");
    let module = modules.join("DevReady");
    std::fs::create_dir_all(&module).unwrap_or_else(|e| panic!("{e}"));
    let manifest = "@{ ModuleVersion = '999.0.0' }\n";
    std::fs::write(module.join("DevReady.psd1"), manifest).unwrap_or_else(|e| panic!("{e}"));
    std::fs::write(module.join(devready::FILE), FIXTURE).unwrap_or_else(|e| panic!("{e}"));
    let current = std::env::var_os("PSModulePath").unwrap_or_default();
    let mut paths = vec![modules.clone()];
    paths.extend(std::env::split_paths(&current));
    let joined = std::env::join_paths(paths).unwrap_or_else(|e| panic!("{e}"));
    let mut env = f.env();
    env.push((OsString::from("PSModulePath"), joined));
    let config = SessionConfig {
        root: f.path().to_path_buf(),
        env,
        timeout: None,
        temp: f.outside(),
    };
    let Probed::Base(base) = devready::probe(&config) else {
        panic!("the probe found no module folder");
    };
    let canonical = |p: PathBuf| std::fs::canonicalize(&p).unwrap_or(p);
    assert_eq!(canonical(base.clone()), canonical(module));
    let effects =
        devready::locate_from(None, || Probed::Base(base), |p| std::fs::read_to_string(p));
    assert!(
        effects
            .source()
            .to_string()
            .starts_with("0.0.0-fixture from "),
        "{}",
        effects.source()
    );
}
