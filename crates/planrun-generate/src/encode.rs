//! planrun's own derived step for a file plan text cannot carry (D123): control characters or
//! content that is not UTF-8. Two forms, both PowerShell, both ending in a SHA-256 check of the
//! written file against the commit's blob:
//!
//! - **text**: the content in a single-quoted here-string, each control character as a marker
//!   (`<CR>`, `<ESC>`, `<NUL>`, else `<U+XXXX>`), put back with `.Replace` and written with
//!   `Set-Content -NoNewline -Encoding utf8NoBOM`;
//! - **bytes**: the content as base64 lines in a here-string, decoded with
//!   `[Convert]::FromBase64String` and written with `Set-Content -AsByteStream`. For content
//!   that is not UTF-8, holds a marker's text, or has a line that would end the here-string.
//!
//! Both class as Modify (D68, D123): `Set-Content` and `New-Item`, `Split-Path`, `Get-FileHash`,
//! the `-replace` operator, `.Replace` and the one pure static call.

use sha2::{Digest, Sha256};

use crate::build::{control_name, is_control};

/// Base64 lines are this long.
pub const BASE64_LINE: usize = 76;

/// The derived step for one file: the note before it and the script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Derived {
    /// What the step writes and why planrun writes it.
    pub note: String,
    /// The PowerShell script, ending in a newline.
    pub script: String,
    /// Whether it is the bytes form.
    pub bytes: bool,
}

/// The derived step that writes `bytes` to `path` (a repository path, `/`-separated).
pub fn derived(path: &str, bytes: &[u8]) -> Derived {
    let sha = hex(&Sha256::digest(bytes));
    std::str::from_utf8(bytes)
        .ok()
        .and_then(|text| text_form(path, text, &sha))
        .unwrap_or_else(|| bytes_form(path, bytes, &sha))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

fn marker(c: char) -> String {
    format!("<{}>", control_name(c))
}

/// The character in a double-quoted PowerShell string.
fn escape(c: char) -> String {
    match c {
        '\r' => "`r".to_owned(),
        '\u{1b}' => "`e".to_owned(),
        '\0' => "`0".to_owned(),
        _ => format!("`u{{{:X}}}", u32::from(c)),
    }
}

/// `$p = …`, and the line that makes the file's folder when it is not the root.
fn head(path: &str) -> String {
    // `New-Item`, not `mkdir`: on Linux and macOS, pwsh's `mkdir` is the system's, which takes
    // no `-Force`.
    let folder = if path.contains('/') {
        "$null = New-Item -ItemType Directory -Force -Path (Split-Path -Parent $p)\n"
    } else {
        ""
    };
    format!("$p = {}\n{folder}", quote(path))
}

fn check(sha: &str) -> String {
    format!(
        "$h = (Get-FileHash -Algorithm SHA256 -LiteralPath $p).Hash\n\
         if ($h -ne '{sha}') {{ throw \"${{p}}: sha256 $h\" }}\n\
         \"wrote $p\"\n"
    )
}

fn text_form(path: &str, text: &str, sha: &str) -> Option<Derived> {
    let mut found: Vec<char> = Vec::new();
    for c in text.chars().filter(|c| is_control(*c)) {
        if !found.contains(&c) {
            found.push(c);
        }
    }
    if found.iter().any(|c| text.contains(&marker(*c))) {
        return None;
    }
    if text.split('\n').any(|l| l.starts_with("'@")) {
        return None;
    }
    let (body, lf) = match text.strip_suffix('\n') {
        Some(body) => (body, true),
        None => (text, false),
    };
    let escaped: String = body
        .chars()
        .map(|c| {
            if is_control(c) {
                marker(c)
            } else {
                c.to_string()
            }
        })
        .collect();
    let mut value = "($t -replace \"`r\", '')".to_owned();
    for c in &found {
        value.push_str(&format!(".Replace('{}', \"{}\")", marker(*c), escape(*c)));
    }
    if lf {
        value.push_str(" + \"`n\"");
    }
    let names: Vec<String> = found.iter().map(|c| control_name(*c)).collect();
    Some(Derived {
        note: format!(
            "Derived change: `{path}` holds control characters ({}), which plan text cannot \
             carry; the markers stand for them, and the SHA-256 check proves the bytes:",
            names.join(", ")
        ),
        script: format!(
            "{}$t = @'\n{escaped}\n'@\n$t = {value}\n\
             Set-Content -LiteralPath $p -Value $t -NoNewline -Encoding utf8NoBOM\n{}",
            head(path),
            check(sha)
        ),
        bytes: false,
    })
}

fn bytes_form(path: &str, bytes: &[u8], sha: &str) -> Derived {
    let encoded = base64(bytes);
    let lines: Vec<&str> = encoded
        .as_bytes()
        .chunks(BASE64_LINE)
        .map(|c| std::str::from_utf8(c).unwrap_or_default())
        .collect();
    Derived {
        note: format!(
            "Derived change: `{path}` is binary ({} bytes), written from base64; the SHA-256 \
             check proves the bytes:",
            bytes.len()
        ),
        script: format!(
            "{}$b = @'\n{}\n'@\n$b = $b -replace '\\s', ''\n\
             Set-Content -LiteralPath $p -AsByteStream -Value ([Convert]::FromBase64String($b))\n{}",
            head(path),
            lines.join("\n"),
            check(sha)
        ),
        bytes: true,
    }
}

/// Standard base64 with padding (RFC 4648 §4).
pub fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for (i, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            if i <= chunk.len() {
                out.push(char::from(TABLE[((n >> shift) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "encode_tests.rs"]
mod tests;
