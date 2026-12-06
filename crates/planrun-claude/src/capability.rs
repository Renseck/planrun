//! The capability gate (D108): the hooks act only when `planrun-capabilities.json` beside the
//! executable lists `generate`. No file, an unreadable one, or no `generate`: the hooks do
//! nothing (fail open). Under the `conformance` feature the capability counts as present: that
//! build sits in `target/` without the file, and the kit's cases test the hooks, not the gate.

use serde_json::Value;

/// The file's name, beside the executable (the same name planrun-cli's `capabilities` writes).
pub const FILE: &str = "planrun-capabilities.json";

/// Whether this process may act.
pub(crate) fn present() -> bool {
    if cfg!(feature = "conformance") {
        return true;
    }
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    std::fs::read_to_string(exe.with_file_name(FILE)).is_ok_and(|t| capable_from_text(&t))
}

/// Whether the capability file's text lists `generate`.
pub fn capable_from_text(text: &str) -> bool {
    let Ok(value) = serde_json::from_str::<Value>(text) else {
        return false;
    };
    value
        .get("capabilities")
        .and_then(Value::as_array)
        .is_some_and(|list| list.iter().any(|c| c.as_str() == Some("generate")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_file_listing_generate_counts() {
        assert!(capable_from_text(
            r#"{"schema":1,"version":"0.4.0","capabilities":["generate"]}"#
        ));
        assert!(!capable_from_text(r#"{"schema":1,"capabilities":[]}"#));
        assert!(!capable_from_text(r#"{"schema":1}"#));
        assert!(!capable_from_text("not json"));
        assert!(!capable_from_text(""));
    }
}
