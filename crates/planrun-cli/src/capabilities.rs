//! `planrun capabilities` (decision D108): what this planrun can do, as the JSON file beside the
//! executable that the integration-kit's plan-gate reads without starting planrun. The installers
//! and `planrun update` run `planrun capabilities --write`, so the file always comes from the
//! binary beside it.

use std::path::{Path, PathBuf};

use crate::{OK, USAGE};

/// The file's name, beside the executable.
pub const FILE: &str = "planrun-capabilities.json";

/// What this planrun can do.
pub const CAPABILITIES: &[&str] = &["generate"];

/// The file's contents: schema 1, the version, the capabilities.
pub fn json() -> String {
    let list: Vec<String> = CAPABILITIES.iter().map(|c| format!("\"{c}\"")).collect();
    format!(
        "{{\"schema\":1,\"version\":\"{}\",\"capabilities\":[{}]}}\n",
        env!("CARGO_PKG_VERSION"),
        list.join(",")
    )
}

/// Writes the file beside `exe`.
pub fn write_beside(exe: &Path) -> std::io::Result<PathBuf> {
    let path = exe.with_file_name(FILE);
    std::fs::write(&path, json())?;
    Ok(path)
}

/// `planrun capabilities [--write]`.
pub fn run(write: bool, out: &mut String) -> u8 {
    if !write {
        out.push_str(&json());
        return OK;
    }
    let written = std::env::current_exe().and_then(|exe| write_beside(&exe));
    match written {
        Ok(path) => {
            out.push_str(&format!("planrun: wrote {}\n", path.display()));
            OK
        }
        Err(e) => {
            out.push_str(&format!("planrun: the capability file: {e}\n"));
            USAGE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_names_the_version_and_generate_and_lands_beside_the_executable() {
        let text = json();
        assert!(text.starts_with("{\"schema\":1,\"version\":\""), "{text}");
        assert!(text.contains(env!("CARGO_PKG_VERSION")), "{text}");
        assert!(text.contains("\"capabilities\":[\"generate\"]"), "{text}");
        let dir = std::env::temp_dir().join(format!("planrun-capabilities-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
        let path = write_beside(&dir.join("planrun.exe")).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(path, dir.join(FILE));
        assert_eq!(std::fs::read_to_string(&path).unwrap_or_default(), text);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
