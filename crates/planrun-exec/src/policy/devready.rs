//! DevReady's effects contract (decision D100): the classes of DevReady's functions, read from
//! the `devready-effects.json` its module ships, and the six rules of DevReady's
//! `docs/design/effects.md` that turn a call into a class.
//!
//! The table is data planrun does not own: it is parsed strictly, and any error makes the whole
//! file unusable, so every DevReady call is then an unknown command (Destructive).

use std::collections::HashMap;
use std::fmt;
use std::path::Path;

use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

use super::PolicyClass::{self, Build, Destructive, Modify, Read};
use super::Word;
use super::heads::{Verdict, no, ok};

/// The only `schema` this planrun knows.
pub const SCHEMA: u64 = 1;

/// Where the DevReady classes came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EffectsSource {
    /// A file was read.
    Found {
        /// The DevReady version the file names.
        version: String,
        /// The file.
        path: String,
    },
    /// No usable file: every DevReady call is unknown.
    Missing {
        /// Why (`DevReady not installed`, `probe timed out`, …).
        why: String,
    },
}

impl fmt::Display for EffectsSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EffectsSource::Found { version, path } => write!(f, "{version} from {path}"),
            EffectsSource::Missing { why } => write!(f, "none ({why})"),
        }
    }
}

/// Why a file was refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EffectsError {
    /// Not JSON, or not the expected shape.
    #[error("not a DevReady effects file: {0}")]
    Shape(String),
    /// A `schema` this planrun does not know.
    #[error("unknown schema {0}")]
    Schema(String),
    /// An entry breaks the contract.
    #[error("`{name}`: {why}")]
    Entry {
        /// The function's name as written.
        name: String,
        /// What is wrong.
        why: String,
    },
}

/// One function of the file.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    /// Its agent mode is `interactive`.
    interactive: bool,
    /// What the applying form does.
    effects: PolicyClass,
    /// The switch that makes the call read-only.
    preview: Option<String>,
    /// The switch that makes the call run without a prompt.
    apply: Option<String>,
}

/// The file's `schema`, read first: the rest of the shape depends on it.
#[derive(Deserialize)]
struct RawSchema {
    schema: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct RawFile {
    devready: String,
    functions: RawFunctions,
}

/// `functions` with every key as written: a JSON object read into a map keeps only the last of
/// two equal keys, and an exact duplicate must be refused like one that differs in case.
struct RawFunctions(Vec<(String, serde_json::Value)>);

impl<'de> Deserialize<'de> for RawFunctions {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(FunctionsVisitor)
    }
}

struct FunctionsVisitor;

impl<'de> Visitor<'de> for FunctionsVisitor {
    type Value = RawFunctions;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an object of functions")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<RawFunctions, A::Error> {
        let mut entries = Vec::new();
        while let Some(entry) = map.next_entry::<String, serde_json::Value>()? {
            entries.push(entry);
        }
        Ok(RawFunctions(entries))
    }
}

#[derive(Deserialize)]
struct RawEntry {
    agent: Option<String>,
    effects: String,
    preview: Option<String>,
    apply: Option<String>,
}

/// The DevReady classes: the functions of one `devready-effects.json`, or none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevReadyEffects {
    source: EffectsSource,
    functions: HashMap<String, Entry>,
}

impl Default for DevReadyEffects {
    fn default() -> Self {
        DevReadyEffects::missing("not looked up")
    }
}

impl DevReadyEffects {
    /// No DevReady classes, for `why`.
    pub fn missing(why: impl Into<String>) -> DevReadyEffects {
        DevReadyEffects {
            source: EffectsSource::Missing { why: why.into() },
            functions: HashMap::new(),
        }
    }

    /// The classes in `text`, the contents of the file at `path`.
    pub fn parse(text: &str, path: &Path) -> Result<DevReadyEffects, EffectsError> {
        let shape = |e: serde_json::Error| EffectsError::Shape(e.to_string());
        let head: RawSchema = serde_json::from_str(text).map_err(shape)?;
        match head.schema.as_ref().and_then(serde_json::Value::as_u64) {
            Some(SCHEMA) => {}
            Some(other) => return Err(EffectsError::Schema(other.to_string())),
            None => return Err(EffectsError::Shape("no numeric `schema`".to_owned())),
        }
        let raw: RawFile = serde_json::from_str(text).map_err(shape)?;
        let mut functions = HashMap::new();
        for (name, value) in raw.functions.0 {
            let entry = entry(&name, value)?;
            let key = name.to_lowercase();
            if functions.insert(key, entry).is_some() {
                return Err(EffectsError::Entry {
                    name,
                    why: "named twice (ignoring case)".to_owned(),
                });
            }
        }
        Ok(DevReadyEffects {
            source: EffectsSource::Found {
                version: raw.devready,
                path: path.display().to_string(),
            },
            functions,
        })
    }

    /// Where the classes came from.
    pub fn source(&self) -> &EffectsSource {
        &self.source
    }

    /// How many functions the file lists.
    pub fn len(&self) -> usize {
        self.functions.len()
    }

    /// Whether it lists none.
    pub fn is_empty(&self) -> bool {
        self.functions.is_empty()
    }

    /// Whether the file lists `name` (lowercase).
    pub(super) fn lists(&self, name: &str) -> bool {
        self.functions.contains_key(name)
    }

    /// The class of a call of `name` (lowercase) with `args`, by DevReady's rules 2-6; `None`
    /// when the file does not list `name` (rule 1: the caller's unknown command).
    pub(super) fn verdict(&self, name: &str, args: &[Word]) -> Option<Verdict> {
        let entry = self.functions.get(name)?;
        if entry.interactive {
            return Some(no(format!("`{name}` (interactive)")));
        }
        let given = |switch: &Option<String>| {
            switch
                .as_deref()
                .is_some_and(|s| args.iter().any(|a| is_switch(a, s)))
        };
        if given(&entry.preview) {
            return Some(ok(Read));
        }
        if given(&entry.apply) {
            return Some(class(name, entry.effects));
        }
        let switches: Vec<&str> = [&entry.preview, &entry.apply]
            .into_iter()
            .flatten()
            .map(String::as_str)
            .collect();
        if !switches.is_empty() {
            return Some(no(format!("`{name}` without {}", switches.join(" or "))));
        }
        Some(class(name, entry.effects))
    }
}

fn class(name: &str, effects: PolicyClass) -> Verdict {
    if effects == Destructive {
        return no(format!("`{name}`"));
    }
    ok(effects)
}

/// DevReady's switch rule: a bare literal token equal to the full name, ignoring case. Unlike
/// [`super::heads`]' pwsh parameters, a prefix, `:value`, a variable or a splat does not match.
fn is_switch(arg: &Word, switch: &str) -> bool {
    arg.literal && !arg.quoted && arg.text.eq_ignore_ascii_case(switch)
}

fn entry(name: &str, value: serde_json::Value) -> Result<Entry, EffectsError> {
    let bad = |why: String| EffectsError::Entry {
        name: name.to_owned(),
        why,
    };
    let raw: RawEntry = serde_json::from_value(value).map_err(|e| bad(e.to_string()))?;
    let effects = match raw.effects.as_str() {
        "read" => Read,
        "build" => Build,
        "modify" => Modify,
        "destructive" => Destructive,
        other => return Err(bad(format!("unknown effects `{other}`"))),
    };
    for switch in [&raw.preview, &raw.apply].into_iter().flatten() {
        if !valid_switch(switch) {
            return Err(bad(format!("`{switch}` is not one -Switch")));
        }
    }
    Ok(Entry {
        interactive: raw.agent.as_deref() == Some("interactive"),
        effects,
        preview: raw.preview,
        apply: raw.apply,
    })
}

fn valid_switch(text: &str) -> bool {
    text.strip_prefix('-')
        .is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_ascii_alphanumeric()))
}

/// The classifier with the synthetic fixture's classes, for the policy tests.
#[cfg(test)]
pub(crate) fn fixture() -> super::DefaultClassifier {
    let text = include_str!("../../../../tests/fixtures/devready-effects.json");
    let effects = DevReadyEffects::parse(text, Path::new("devready-effects.json"))
        .unwrap_or_else(|e| panic!("{e}"));
    super::DefaultClassifier::new(std::sync::Arc::new(effects))
}

#[cfg(test)]
#[path = "devready_tests.rs"]
mod tests;
