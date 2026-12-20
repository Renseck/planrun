use std::path::{Path, PathBuf};
use std::process::Command;

use planrun_exec::policy::{DefaultClassifier, PolicyClass};
use planrun_model::Shell;

use super::*;

const TTY: &[u8] = b"PLAY [fixture] ***\r\n\x1b[0;32mok: [alpha]\x1b[0m\r\n\r\n";

#[test]
fn base64_is_rfc_4648() {
    #[rustfmt::skip]
    let rows: [(&[u8], &str); 6] = [
        (b"", ""), (b"f", "Zg=="), (b"fo", "Zm8="), (b"foo", "Zm9v"), (b"foob", "Zm9vYg=="),
        (&[0xff, 0xfe, 0x00], "//4A"),
    ];
    for (bytes, want) in rows {
        assert_eq!(base64(bytes), want, "{bytes:?}");
    }
}

#[test]
fn cr_and_esc_take_the_text_form_with_named_markers() {
    let d = derived("tests/fixtures/run-tty.txt", TTY);
    assert!(!d.bytes, "{}", d.script);
    assert!(
        d.note.contains("control characters (CR, ESC)"),
        "{}",
        d.note
    );
    assert!(
        d.script
            .contains("PLAY [fixture] ***<CR>\n<ESC>[0;32mok: [alpha]<ESC>[0m<CR>\n<CR>\n'@\n"),
        "{}",
        d.script
    );
    assert!(
        d.script.contains(
            "$t = ($t -replace \"`r\", '').Replace('<CR>', \"`r\").Replace('<ESC>', \"`e\") + \"`n\"\n"
        ),
        "{}",
        d.script
    );
    assert!(
        d.script.contains(
            "$null = New-Item -ItemType Directory -Force -Path (Split-Path -Parent $p)\n"
        )
    );
    assert!(!d.script.contains('\r') && !d.script.contains('\u{1b}'));
}

#[test]
fn other_controls_get_code_point_markers_and_no_final_newline_is_kept() {
    let d = derived("bell.txt", b"ding\x07");
    assert!(!d.bytes);
    assert!(d.script.contains("ding<U+0007>\n'@\n"), "{}", d.script);
    assert!(
        d.script.contains(".Replace('<U+0007>', \"`u{7}\")\n"),
        "{}",
        d.script
    );
    assert!(
        !d.script.contains("New-Item"),
        "a file in the root needs no folder"
    );
}

#[test]
fn a_marker_text_a_here_string_end_or_binary_take_the_bytes_form() {
    for bytes in [
        &b"already <CR> here\r\n"[..],
        &b"x\r\n'@ ends it\n"[..],
        &[0xff, 0xfe, 0x00, 0x01][..],
    ] {
        let d = derived("a/b.bin", bytes);
        assert!(d.bytes, "{bytes:?}: {}", d.script);
        assert!(d.script.contains("[Convert]::FromBase64String($b)"));
    }
    let d = derived("a/b.bin", &[0xff, 0xfe, 0x00, 0x01]);
    assert!(d.note.contains("is binary (4 bytes)"), "{}", d.note);
}

#[test]
fn both_forms_class_as_modify() {
    let classifier = DefaultClassifier::default();
    for (path, bytes) in [("t/x.txt", TTY), ("t/x.bin", &[0xff, 0x00][..])] {
        let d = derived(path, bytes);
        let found = classifier.explain(Shell::Pwsh, &d.script);
        assert_eq!(
            found.class,
            PolicyClass::Modify,
            "{:?}\n{}",
            found.reasons,
            d.script
        );
    }
}

fn pwsh() -> bool {
    let ok = Command::new("pwsh")
        .args(["-NoProfile", "-Command", "exit 0"])
        .output()
        .is_ok_and(|o| o.status.success());
    if !ok && std::env::var_os("PLANRUN_REQUIRE_SHELLS").is_some() {
        panic!("pwsh is required (PLANRUN_REQUIRE_SHELLS)");
    }
    if !ok {
        eprintln!("skipped: no pwsh");
    }
    ok
}

/// Runs `script`, saved with `eol` line endings, in a new folder; returns the folder.
fn run(name: &str, script: &str, eol: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("planrun-encode-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    let file = dir.join("derived.ps1");
    std::fs::write(&file, script.replace('\n', eol)).unwrap_or_else(|e| panic!("{e}"));
    let out = Command::new("pwsh")
        .args(["-NoProfile", "-NonInteractive", "-File"])
        .arg(&file)
        .current_dir(&dir)
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    dir
}

fn read(dir: &Path, path: &str) -> Vec<u8> {
    std::fs::read(dir.join(path)).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn both_forms_write_the_exact_bytes_from_lf_and_crlf_scripts() {
    if !pwsh() {
        return;
    }
    let cases: [(&str, &[u8]); 5] = [
        ("tty", TTY),
        ("bell", b"ding\x07"),
        ("marker", b"already <CR> here\r\n"),
        ("binary", &[0xff, 0xfe, 0x00, 0x01, 0x0d, 0x0a]),
        ("utf8", "caf\u{e9}\r\n\u{1b}\u{2014}\n\n".as_bytes()),
    ];
    for (name, bytes) in cases {
        for (eol, tag) in [("\n", "lf"), ("\r\n", "crlf")] {
            let path = "out/file.dat";
            let d = derived(path, bytes);
            let dir = run(&format!("{name}-{tag}"), &d.script, eol);
            assert_eq!(read(&dir, path), bytes, "{name} {tag}\n{}", d.script);
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}

#[test]
fn a_changed_file_fails_the_check() {
    if !pwsh() {
        return;
    }
    let d = derived("x.txt", TTY);
    let script = d.script.replace("<ESC>[0m", "<ESC>[1m");
    let dir = std::env::temp_dir().join(format!("planrun-encode-bad-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    let file = dir.join("derived.ps1");
    std::fs::write(&file, script).unwrap_or_else(|e| panic!("{e}"));
    // The exception's own message, not pwsh's rendering of it, which differs by platform and
    // terminal (colours, line wrapping).
    let catch = format!(
        "try {{ & '{}' }} catch {{ $_.Exception.Message; exit 1 }}",
        file.display()
    );
    let out = Command::new("pwsh")
        .args(["-NoProfile", "-NonInteractive", "-Command", &catch])
        .current_dir(&dir)
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!out.status.success(), "{stdout}");
    assert!(stdout.contains("x.txt: sha256 "), "{stdout}");
    let _ = std::fs::remove_dir_all(&dir);
}
