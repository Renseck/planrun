//! Repo-file classes (decision D101): the `classes` of Rens' DevReady repo file
//! (`~/.devready/repos/<name>.json`), an exact command to a class. An entry applies in two slots
//! of [`super::heads::pwsh`] only: `pwsh`/`powershell -NoProfile -File <path> <args>` just before
//! the Destructive-on-purpose list, and a command that would otherwise be unknown, after
//! DevReady's effects file. The match is word by word, on literal words only.
//!
//! The file is data planrun does not own: what planrun reads of it is parsed strictly, and any
//! error makes the whole file unusable, so every command keeps its built-in class.

use std::fmt;

use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

use super::PolicyClass::{self, Build, Destructive, Modify, Read};
use super::Word;

/// The only `schema` of the repo file this planrun knows.
pub const SCHEMA: u64 = 1;

/// Where the repo classes came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RepoSource {
    /// A repo file was read.
    Found {
        /// The repository's key (DevReady's repo.md, The repo key).
        key: String,
        /// The file.
        path: String,
        /// How many entries its `classes` holds.
        entries: usize,
    },
    /// No usable file: no repo classes.
    Missing {
        /// Why (`no repo file`, `invalid: …`, …).
        why: String,
    },
}

impl fmt::Display for RepoSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RepoSource::Found { key, path, entries } => {
                let s = if *entries == 1 { "y" } else { "ies" };
                write!(f, "{key} from {path} ({entries} entr{s})")
            }
            RepoSource::Missing { why } => write!(f, "none ({why})"),
        }
    }
}

/// Why a repo file was refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RepoError {
    /// Not JSON, or not the expected shape.
    #[error("not a repo file: {0}")]
    Shape(String),
    /// A `schema` this planrun does not know.
    #[error("unknown schema {0}")]
    Schema(String),
    /// The file belongs to another repository.
    #[error("key `{found}` is not this repository's key `{expected}`")]
    Key {
        /// The file's `key`.
        found: String,
        /// The computed key.
        expected: String,
    },
    /// An entry breaks the contract.
    #[error("entry `{entry}`: {why}")]
    Entry {
        /// The entry as written.
        entry: String,
        /// What is wrong.
        why: String,
    },
}

/// One entry: an exact command and its class.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The command as written in the file.
    pub text: String,
    /// Its class.
    pub class: PolicyClass,
    /// Its words after the head.
    args: Vec<EntryWord>,
    /// The head, lower-cased, `.exe` dropped.
    head: String,
}

impl Entry {
    /// The pwsh form: `pwsh` or `powershell` with `-NoProfile -File <path>`.
    pub fn is_pwsh_form(&self) -> bool {
        is_pwsh(&self.head)
    }

    /// The head, lower-cased, `.exe` dropped.
    pub fn head(&self) -> &str {
        &self.head
    }

    /// The note for a command-form entry that never matches, because planrun classes its head
    /// itself (D101).
    pub fn ignored(&self) -> String {
        format!(
            "repo file: entry `{}` ignored: planrun classes `{}` itself",
            self.text, self.head
        )
    }
}

/// One word of an entry after the head.
#[derive(Debug, Clone, PartialEq, Eq)]
struct EntryWord {
    /// The value: the text without quotes.
    value: String,
    /// Bare and starting with `-`.
    param: bool,
}

/// The repo classes: the entries of one repo file, or none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoClasses {
    source: RepoSource,
    entries: Vec<Entry>,
}

impl Default for RepoClasses {
    fn default() -> Self {
        RepoClasses::missing("not looked up")
    }
}

impl RepoClasses {
    /// No repo classes, for `why`.
    pub fn missing(why: impl Into<String>) -> RepoClasses {
        RepoClasses {
            source: RepoSource::Missing { why: why.into() },
            entries: Vec::new(),
        }
    }

    /// The classes in `text`, the contents of the repo file at `path`, for the repository
    /// whose key is `key`. Fields other than `schema`, `key` and `classes` are DevReady's and
    /// are ignored.
    pub fn parse(text: &str, path: &str, key: &str) -> Result<RepoClasses, RepoError> {
        let shape = |e: serde_json::Error| RepoError::Shape(e.to_string());
        let raw: RawFile = serde_json::from_str(text).map_err(shape)?;
        match raw.schema.as_ref().and_then(serde_json::Value::as_u64) {
            Some(SCHEMA) => {}
            Some(other) => return Err(RepoError::Schema(other.to_string())),
            None => return Err(RepoError::Shape("no numeric `schema`".to_owned())),
        }
        let found = match raw.key {
            Some(serde_json::Value::String(found)) => found,
            _ => return Err(RepoError::Shape("no string `key`".to_owned())),
        };
        if found != key {
            return Err(RepoError::Key {
                found,
                expected: key.to_owned(),
            });
        }
        let mut entries: Vec<Entry> = Vec::new();
        for (text, value) in raw.classes.map(|c| c.0).unwrap_or_default() {
            let bad = |why: String| RepoError::Entry {
                entry: text.clone(),
                why,
            };
            let class = match value.as_str() {
                Some("read") => Read,
                Some("build") => Build,
                Some("modify") => Modify,
                Some("destructive") => Destructive,
                _ => {
                    return Err(bad(format!(
                        "`{value}` is not read, build, modify or destructive"
                    )));
                }
            };
            let entry = parse_entry(&text, class).map_err(bad)?;
            if entries.iter().any(|e| e.text.eq_ignore_ascii_case(&text)) {
                return Err(RepoError::Entry {
                    entry: text,
                    why: "written twice (ignoring case)".to_owned(),
                });
            }
            entries.push(entry);
        }
        Ok(RepoClasses {
            source: RepoSource::Found {
                key: key.to_owned(),
                path: path.to_owned(),
                entries: entries.len(),
            },
            entries,
        })
    }

    /// Where the classes came from.
    pub fn source(&self) -> &RepoSource {
        &self.source
    }

    /// The entries, in file order.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The pwsh-form entry that `name` (lowercase, `.exe` dropped) with `args` matches.
    pub(super) fn pwsh_match(&self, name: &str, args: &[Word]) -> Option<&Entry> {
        if !is_pwsh(name) {
            return None;
        }
        self.entries
            .iter()
            .filter(|e| e.is_pwsh_form())
            .find(|e| matches(e, name, args))
    }

    /// The command-form entry that `name` (lowercase, `.exe` dropped) with `args` matches.
    pub(super) fn command_match(&self, name: &str, args: &[Word]) -> Option<&Entry> {
        if is_pwsh(name) {
            return None;
        }
        self.entries
            .iter()
            .filter(|e| !e.is_pwsh_form())
            .find(|e| matches(e, name, args))
    }
}

fn is_pwsh(head: &str) -> bool {
    head == "pwsh" || head == "powershell"
}

/// Whether a command of `name` with `args` is exactly `entry` (D101): every word literal, as
/// many words, parameters of the same kind compared ignoring case and in full, the pwsh form's
/// path with `\` and `/` as one, every other value exactly.
fn matches(entry: &Entry, name: &str, args: &[Word]) -> bool {
    if entry.head != name || entry.args.len() != args.len() {
        return false;
    }
    entry.args.iter().zip(args).enumerate().all(|(i, (e, a))| {
        if !a.literal {
            return false;
        }
        let param = !a.quoted && a.text.starts_with('-');
        if param != e.param {
            return false;
        }
        if param {
            return a.text.eq_ignore_ascii_case(&e.value);
        }
        if entry.is_pwsh_form() && i == 2 {
            return a.text.replace('\\', "/") == e.value.replace('\\', "/");
        }
        a.text == e.value
    })
}

/// Parses `text` as an entry of `class` by the entry grammar (DevReady's repo.md, The
/// `classes` entries), or says why it is not one.
pub fn parse_entry(text: &str, class: PolicyClass) -> Result<Entry, String> {
    if text.is_empty() {
        return Err("empty".to_owned());
    }
    if text.starts_with(' ') || text.ends_with(' ') {
        return Err("a leading or trailing space".to_owned());
    }
    let mut words: Vec<(String, bool)> = Vec::new();
    for raw in text.split(' ') {
        if raw.is_empty() {
            return Err("two spaces in a row".to_owned());
        }
        words.push(word(raw)?);
    }
    let (head, quoted) = &words[0];
    if *quoted || head.starts_with('-') || head.contains(['/', '\\', ':']) {
        return Err(format!(
            "`{head}` is not a command name (bare, not -, no / \\ or :)"
        ));
    }
    let lower = head.to_lowercase();
    let head = lower.strip_suffix(".exe").unwrap_or(&lower).to_owned();
    let args: Vec<EntryWord> = words[1..]
        .iter()
        .map(|(value, quoted)| EntryWord {
            value: value.clone(),
            param: !quoted && value.starts_with('-'),
        })
        .collect();
    if is_pwsh(&head) {
        pwsh_form(&args)?;
    }
    Ok(Entry {
        text: text.to_owned(),
        class,
        args,
        head,
    })
}

/// One word: bare (the allowed characters) or single-quoted; its value and whether it was
/// quoted.
fn word(raw: &str) -> Result<(String, bool), String> {
    if let Some(inner) = raw.strip_prefix('\'') {
        return match inner.strip_suffix('\'') {
            Some(value) if !value.contains('\'') => Ok((value.to_owned(), true)),
            _ => Err(format!("`{raw}` is not one single-quoted word")),
        };
    }
    let allowed = |c: char| c.is_ascii_alphanumeric() || "._-/\\:=+*~%".contains(c);
    if raw.chars().all(allowed) {
        return Ok((raw.to_owned(), false));
    }
    Err(format!(
        "`{raw}` holds a character outside A-Z a-z 0-9 . _ - / \\ : = + * ~ %"
    ))
}

/// The pwsh form's rule: exactly `-NoProfile -File <path>`, then any words; the path relative,
/// without `..`.
fn pwsh_form(args: &[EntryWord]) -> Result<(), String> {
    let is = |i: usize, name: &str| {
        args.get(i)
            .is_some_and(|w| w.param && w.value.eq_ignore_ascii_case(name))
    };
    if !is(0, "-NoProfile") || !is(1, "-File") {
        return Err("the pwsh form is `pwsh -NoProfile -File <path>`".to_owned());
    }
    let Some(path) = args.get(2).filter(|w| !w.param) else {
        return Err("the pwsh form needs a script path after -File".to_owned());
    };
    let p = path.value.replace('\\', "/");
    if p.starts_with(['/', '~']) || p.contains(':') {
        return Err(format!("`{}` is not a relative path", path.value));
    }
    if p.split('/').any(|s| s == "..") {
        return Err(format!("`{}` leaves the repository (..)", path.value));
    }
    Ok(())
}

#[derive(Deserialize)]
struct RawFile {
    schema: Option<serde_json::Value>,
    key: Option<serde_json::Value>,
    classes: Option<RawClasses>,
}

/// `classes` with every key as written: a JSON object read into a map keeps only the last of
/// two equal keys, and an exact duplicate must be refused like one that differs in case.
struct RawClasses(Vec<(String, serde_json::Value)>);

impl<'de> Deserialize<'de> for RawClasses {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(ClassesVisitor)
    }
}

struct ClassesVisitor;

impl<'de> Visitor<'de> for ClassesVisitor {
    type Value = RawClasses;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an object of entries")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<RawClasses, A::Error> {
        let mut entries = Vec::new();
        while let Some(entry) = map.next_entry::<String, serde_json::Value>()? {
            entries.push(entry);
        }
        Ok(RawClasses(entries))
    }
}

#[cfg(test)]
#[path = "repo_tests.rs"]
mod tests;
