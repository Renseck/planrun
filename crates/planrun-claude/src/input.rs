//! The payload (hook-io.md, Input): stdin's bytes as UTF-8, one BOM dropped; empty or malformed
//! input is no payload, and the hook then does nothing.

use serde_json::Value;

/// The payload, or `None` for empty or malformed input.
pub(crate) fn parse(bytes: &[u8]) -> Option<Value> {
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    let text = String::from_utf8_lossy(bytes);
    let text = text.trim_start_matches('\u{feff}').trim();
    if text.is_empty() {
        return None;
    }
    serde_json::from_str(text).ok()
}

/// A string field of the payload, `None` when absent, not a string or empty.
pub(crate) fn text<'a>(payload: Option<&'a Value>, key: &str) -> Option<&'a str> {
    payload?.get(key)?.as_str().filter(|s| !s.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_malformed_and_bom_input() {
        assert_eq!(parse(b""), None);
        assert_eq!(parse(b"  \n"), None);
        assert_eq!(parse(b"{not json"), None);
        let with_bom = [&[0xEF, 0xBB, 0xBF][..], br#"{"session_id":"s"}"#].concat();
        let payload = parse(&with_bom);
        assert_eq!(text(payload.as_ref(), "session_id"), Some("s"));
        assert_eq!(text(payload.as_ref(), "tool_name"), None);
    }
}
