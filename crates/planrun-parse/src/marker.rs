//! The marker line of a generated plan (decision D103): read before format detection, and the
//! check rules that only a generated plan has.

use planrun_model::{ChangeKind, GeneratedMarker, ManifestPath, ObjectId, Plan};
use sha2::{Digest, Sha256};

use crate::diagnostic::Diagnostic;

/// How every marker line starts.
pub const PREFIX: &str = "<!-- planrun-generate";

/// A marker read from a plan: what it says, and whether its `sha256` matches the text after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Read {
    /// The marker's fields.
    pub marker: GeneratedMarker,
    /// The text after the marker line hashes to the marker's `sha256`.
    pub intact: bool,
}

/// The SHA-256 of `body` (the text after the marker line), as the marker records it.
pub fn body_hash(body: &str) -> String {
    sha256_hex(body.as_bytes())
}

/// The SHA-256 of `bytes` as 64 lowercase hex digits (the marker's `prose` is this over the prose
/// file's bytes).
pub fn sha256_hex(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

/// The marker of `text` (normalized: LF line endings, no BOM), when its first line starts with
/// [`PREFIX`]. A first line that starts so but does not follow the grammar is `bad-marker`.
pub fn read(text: &str) -> Result<Option<Read>, Diagnostic> {
    let (line, body) = text.split_once('\n').unwrap_or((text, ""));
    if !line.starts_with(PREFIX) {
        return Ok(None);
    }
    let marker = parse_line(line).map_err(|why| {
        Diagnostic::error(
            "bad-marker",
            None,
            format!("the first line starts like a `planrun generate` marker, but {why}"),
        )
    })?;
    let intact = body_hash(body) == *marker.sha256;
    Ok(Some(Read { marker, intact }))
}

const FIELDS: [&str; 9] = [
    "format", "planrun", "base", "head", "prose", "tasks", "verified", "reused", "sha256",
];

fn parse_line(line: &str) -> Result<GeneratedMarker, String> {
    let inner = line
        .strip_prefix(PREFIX)
        .and_then(|rest| rest.strip_suffix(" -->"))
        .ok_or("it does not end in ` -->`")?;
    let words: Vec<&str> = inner.split(' ').collect();
    let Some(fields) = words.strip_prefix(&["", "v1"]) else {
        return Err("it is not version `v1`".to_owned());
    };
    if fields.len() != FIELDS.len() {
        return Err(format!(
            "it does not hold exactly the fields {}",
            FIELDS.join(", ")
        ));
    }
    let mut values = Vec::new();
    for (word, field) in fields.iter().zip(FIELDS) {
        let value = word
            .strip_prefix(field)
            .and_then(|w| w.strip_prefix('='))
            .ok_or_else(|| format!("`{word}` is not the field `{field}=`"))?;
        values.push(value);
    }
    let [
        format,
        planrun,
        base,
        head,
        prose,
        tasks,
        verified,
        reused,
        sha256,
    ] = <[&str; 9]>::try_from(values).map_err(|_| "a field is missing".to_owned())?;
    if format.is_empty() || planrun.is_empty() {
        return Err("`format` or `planrun` is empty".to_owned());
    }
    let tasks: Vec<Box<str>> = if tasks.is_empty() {
        Vec::new()
    } else {
        tasks.split(',').map(Box::from).collect()
    };
    if let Some(bad) = tasks.iter().find(|t| !is_hex(t, 12)) {
        return Err(format!("`{bad}` is not a task fingerprint (12 hex digits)"));
    }
    for (name, value) in [("prose", prose), ("sha256", sha256)] {
        if !is_hex(value, 64) {
            return Err(format!("`{name}` is not 64 hex digits"));
        }
    }
    let verified = match verified {
        "yes" => true,
        "no" => false,
        other => return Err(format!("`verified={other}` is not yes or no")),
    };
    let reused: u32 = reused
        .parse()
        .map_err(|_| format!("`reused={reused}` is not a number"))?;
    if usize::try_from(reused).map_or(true, |r| r > tasks.len()) {
        return Err("`reused` is more than the number of tasks".to_owned());
    }
    let id = |name: &str, value: &str| {
        ObjectId::parse(value).map_err(|_| format!("`{name}` is not a full commit id"))
    };
    Ok(GeneratedMarker {
        format: format.into(),
        planrun: planrun.into(),
        base: id("base", base)?,
        head: id("head", head)?,
        prose: prose.into(),
        tasks,
        verified,
        reused,
        sha256: sha256.into(),
    })
}

fn is_hex(s: &str, len: usize) -> bool {
    s.len() == len && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The check rules of a generated plan (D103): `edited-after-generate` (a warning),
/// `unverified-plan` (an error unless `draft`), and `blob-missing` (an error: a verified plan
/// records a blob for every Create, Modify and Generated file entry).
pub fn check(read: &Read, plan: &Plan, draft: bool, out: &mut Vec<Diagnostic>) {
    if !read.intact {
        out.push(Diagnostic::warning(
            "edited-after-generate",
            None,
            "this plan was changed after `planrun generate` wrote it: its text no longer \
             matches the marker's hash, so the round trip no longer proves it",
        ));
    }
    if !read.marker.verified {
        if !draft {
            out.push(Diagnostic::error(
                "unverified-plan",
                None,
                "a `--no-replay` draft: nothing in it ran (`check --draft` to check it anyway, \
                 `run --unverified` to run it)",
            ));
        }
        return;
    }
    for task in &plan.tasks {
        for entry in &task.manifest.entries {
            let file = matches!(entry.path, ManifestPath::File(_));
            let needs = matches!(
                entry.change,
                ChangeKind::Create | ChangeKind::Modify | ChangeKind::Generated
            );
            if file && needs && entry.blob.is_none() {
                out.push(Diagnostic::error(
                    "blob-missing",
                    Some(entry.span),
                    "a verified generated plan records the blob of every file it writes",
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "0123456789abcdef0123456789abcdef01234567";
    const H: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    fn line(tasks: &str, verified: &str, reused: &str) -> String {
        format!(
            "<!-- planrun-generate v1 format=assay planrun=0.4.0 base={ID} head={ID} prose={H} \
             tasks={tasks} verified={verified} reused={reused} sha256={H} -->"
        )
    }

    #[test]
    fn a_marker_reads_and_renders_the_same_line() {
        let text = format!("{}\n# t\n", line("0123456789ab,ba9876543210", "yes", "1"));
        let read = read(&text)
            .unwrap_or_else(|e| panic!("{e:?}"))
            .unwrap_or_else(|| panic!("no marker"));
        assert_eq!(read.marker.tasks.len(), 2);
        assert!(read.marker.verified);
        assert_eq!(
            read.marker.line(),
            line("0123456789ab,ba9876543210", "yes", "1")
        );
        assert!(!read.intact);
        let body = "# t\n";
        let mut marker = read.marker;
        marker.sha256 = body_hash(body).into();
        let again = read_ok(&format!("{}\n{body}", marker.line()));
        assert!(again.intact);
    }

    fn read_ok(text: &str) -> Read {
        read(text)
            .unwrap_or_else(|e| panic!("{e:?}"))
            .unwrap_or_else(|| panic!("no marker"))
    }

    #[test]
    fn no_marker_is_none_and_a_zero_task_plan_has_an_empty_list() {
        assert!(read("# t\n").unwrap_or_else(|e| panic!("{e:?}")).is_none());
        assert!(
            read_ok(&format!("{}\n", line("", "no", "0")))
                .marker
                .tasks
                .is_empty()
        );
    }

    #[test]
    fn every_wrong_field_is_bad_marker() {
        #[rustfmt::skip]
        let bad = [
            line("0123456789ab", "maybe", "0"),
            line("0123456789ab", "yes", "2"),
            line("0123456789a", "yes", "0"),
            line("0123456789AB", "yes", "0"),
            line("0123456789ab", "yes", "x"),
            line("0123456789ab", "yes", "0").replace("format=assay ", ""),
            line("0123456789ab", "yes", "0").replace(" -->", ""),
            line("0123456789ab", "yes", "0").replace("v1", "v2"),
            line("0123456789ab", "yes", "0").replace(&format!("base={ID}"), "base=abc"),
            line("0123456789ab", "yes", "0").replace(&format!("prose={H}"), "prose=00"),
            line("0123456789ab", "yes", "0").replace(" -->", " extra=1 -->"),
        ];
        for line in bad {
            let got = read(&format!("{line}\n"));
            assert!(matches!(&got, Err(d) if d.code == "bad-marker"), "{line}");
        }
    }
}
