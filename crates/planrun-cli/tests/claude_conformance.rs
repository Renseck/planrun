//! The integration-kit's hook conformance cases against this binary (kit runtime-b.md,
//! Conformance; D109): `Invoke-Kit.ps1 conformance -Project . -Exe <planrun>` runs the cases
//! claude-integration.json declares. Built only with the `conformance` feature, whose binary
//! reads the kit fixture's rules and version. Skipped without pwsh unless
//! `PLANRUN_REQUIRE_SHELLS` is set (D63).

use std::path::Path;
use std::process::Command;

#[test]
fn the_declared_kit_cases_pass() {
    let pwsh = Command::new("pwsh")
        .args(["-NoProfile", "-Command", "exit 0"])
        .status();
    if !pwsh.is_ok_and(|s| s.success()) {
        assert!(
            std::env::var_os("PLANRUN_REQUIRE_SHELLS").is_none(),
            "pwsh is required (PLANRUN_REQUIRE_SHELLS)"
        );
        eprintln!("SKIPPED: no pwsh");
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = Command::new("pwsh")
        .args(["-NoProfile", "-File"])
        .arg(root.join("claude-kit/tools/Invoke-Kit.ps1"))
        .args(["conformance", "-Project"])
        .arg(&root)
        .arg("-Exe")
        .arg(env!("CARGO_BIN_EXE_planrun"))
        .env_remove("PLANRUN_HOOK_LOG")
        .env_remove("PLANRUN_HOOK_STATE_DIR")
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    let text = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{text}{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        text.contains("runtime B, declared: session-start, pre-edit:plan-gate, command-rules:context: 10 cases, 17 steps passed, 0 failed"),
        "{text}"
    );
}
