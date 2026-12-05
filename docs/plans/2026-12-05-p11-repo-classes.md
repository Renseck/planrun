# planrun P11 — Repo-file classes

**Goal:** planrun classes a repository's own suite, generator and kit lines from Rens' DevReady repo file (`~/.devready/repos/<name>.json`, its `classes`), instead of asking a typed yes for each (D101, amends D68, D72 and D100). An entry applies in two slots only: the exact `pwsh`/`powershell -NoProfile -File <relative path> <literal args>` form just before the Destructive-on-purpose list, and a command that would otherwise be unknown, after DevReady's effects file. Every other named head keeps its class. A script that changes location, a block whose session is away from the root, and bash scripts get no repo classes. The key is DevReady's, kept in step by DevReady's vectors, vendored with a SHA and compared with the sibling clone. Design: DevReady's `docs/superpowers/specs/2026-12-05-repo-classes-design.md` (approved by Rens 2026-12-05); its sections are named below.

- **P11-T1** (planrun-exec): `policy/repo.rs`, the entry grammar, the file's parser and the exact match; the two slots in `heads.rs`; the location rule; `DefaultClassifier::with_repo`, `away_from_root`, `inert`; `Classification::repo`. Spec §3, §4.
- **P11-T2** (planrun-exec): `repo_file.rs`, the key, the file name, the folder and the lookup, without pwsh; the vendored vectors and the drift test with its visible `SKIPPED:` line; `Fixture::env` sets `DEVREADY_REPOS_DIR`. Spec §5, §7.
- **P11-T3** (planrun-exec, planrun-cli): `RunConfig.repo`; the runner classifies with the repo classes while the session is at the root; the journal's `run` record and `action-start` entries; the dry run, `run` and `resume` lines. Spec §4 (location), §6.
- **P11-T4** (planrun-tui): DRY RUN, the run's console and ACTION show the repo classes. Spec §6.
- **P11-T5** (docs, version): D101 and the D68, D72 and D100 notes; architecture §6.5; the roadmap's P11; CLAUDE.md; planrun 0.3.0. Spec §13, §14.

**Base:** `d9e566a` (`Bump workspace version to 0.2.3`) on `main`, plus the commit of this plan on `feature/repo-classes`; there fmt, clippy (with and without `e2e`), `cargo test` with `PLANRUN_REQUIRE_SHELLS=1` and the `e2e` test pass. After P11-T5: 38 `test result: ok` lines, 396 tests, `e2e` 6. Gate per task: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo clippy -p planrun-cli --all-targets --features e2e -- -D warnings`, `cargo test`, `cargo test -p planrun-cli --features e2e --test run`, with `PLANRUN_REQUIRE_SHELLS=1` (D82).

**Shell and environment:** PowerShell 7 on Windows; Rust 1.95.0 (stable); git on `PATH`; pwsh 7 and Git for Windows (D63). One crate more for planrun-exec: the workspace's `sha2`, which planrun-parse already uses (D9; D101 says why).

**Before P11-T1:** on `feature/repo-classes`, from `main` at `d9e566a`, commit this plan, then check that `git status --porcelain` prints nothing:

```powershell
git add docs/plans/2026-12-05-p11-repo-classes.md
git commit -m "P11 plan: repo-file classes (D101)"
git status --porcelain
```

Then run it with the installed planrun (0.2.3, outside `target/`, which every gate rebuilds). No step is Destructive, so `--auto read,build,modify` runs it without a question; every step ends in summary lines, none in prose:

```powershell
planrun run docs/plans/2026-12-05-p11-repo-classes.md --auto read,build,modify
```

**How this plan was verified:** every task was built in a scratch clone of `d9e566a` outside this repository (`core.autocrlf=false`), one commit per task. At P11-T5 the gate passes in PowerShell 7: fmt, both clippy runs, `cargo test` (38 result lines, 396 passed, 0 failed) and `e2e` (6 passed). The targeted commands' summary lines come from runs at each task's commit. This plan was generated from that history (full contents from `git show`, exact diffs from `git diff`, blob ids from `git rev-parse`), then `planrun check` (ok, 0 manual) and `planrun run --dry-run` (ok) ran on it, and the plan was replayed by planrun 0.2.3 itself in a fresh clone of `d9e566a` with this plan committed, `--auto read,build,modify` and stdin closed: all five tasks ran without a question and ended in the five commits, with the tree equal to the scratch clone's. The `devready_probe` test fails when `cargo test` runs from Git Bash (its `PSModulePath` reaches the child pwsh); from PowerShell it passes, as the plan runs it.

**RAM:** a test run that crashes with an access violation or hangs: run that command once more, alone, before debugging (Rens' machine has a failing RAM stick since 2026-12-04). Note every rerun in DevReady's handover for this slice.

## Stated decisions made while building

Where the build departs from the spec, or settles what it left open:

1. **The vendored vectors live in `tests/fixtures/devready-repo-vectors.json`**, beside `devready-effects.json`, not in `crates/planrun-exec/tests/fixtures/` (spec §7): the workspace keeps its fixtures in one folder. Their text is the file DevReady's plan writes to `docs/design/repo-vectors.json` (28 URLs, 8 names, 43 entries; DevReady's own `ConvertTo-DevReadyRepoKey` and `Get-DevReadyRepoFileName` computed the expected values).
2. **The lookup runs each time a plan is looked at** (dry run, run, resume, the TUI's dry-run and preview jobs), not once per process like D100's probe: it is one or two git calls and a file read, and tests use many fixtures in one process.
3. **A quoted word holds no space.** Entries are split on single spaces first, so `pwsh -NoProfile -File 'scripts/build all.ps1'` is invalid (a vector says so). A script path with a space cannot be declared.
4. **Inert entries** are the command-form entries whose head `heads::known` names: a tool (git, cargo, npm, dotnet, go, rg, jq), a table (`PWSH_READ`, `PWSH_MODIFY`), a special cmdlet, `PWSH_DESTRUCTIVE`, or a function DevReady's effects file lists. The note reads `repo file: entry `git push` ignored: planrun classes `git` itself`.
5. **An entry may say `destructive`**; its reason is `repo file: `<entry>``. It never lowers anything.
6. **Away from the root the reason is named:** a block that an entry would have lowered, run while the session's directory is not the root, says `repo classes off: the session is not at the repository root` next to `` `pwsh` `` in the typed-yes question (spec §4 only said the runner classifies without repo classes).
7. **`Record::Run.repo` is `Option<Box<RepoSource>>`:** the record travels in the TUI's `RunMsg`, and without the box clippy's `large_enum_variant` fails on `Msg`. `RunInfo.repo` (resume's analysis) is unboxed.
8. **An `action-start` names the entries only when they lowered the class**: a matched suite line in a script that stays Destructive records nothing (spec §6).
9. **The dry run marks only `would ask`**: `would ask (Build; repo file)`. An expected failure that is skipped shows no mark.
10. **The TUI shows the key and the number of entries**, not the path (as P10 shows DevReady's version only): the path would make snapshots depend on the machine.
11. **P11-T3 starts the TUI's runs without repo classes** (`repo: Arc::default()` in the worker) until P11-T4 looks them up: the safe direction for one commit.
12. **The version bump is part of P11-T5**, not a commit of its own.
13. **Entries are unique ignoring case**, as in D100's file; DevReady's `ConvertFrom-Json` refuses keys that differ only in case too.
14. **The `SKIPPED:` line is written with `std::io::stderr().write_all`:** libtest captures `eprintln!` but not direct writes to the process's stderr, so the line shows in every `cargo test` run. P11-T2's targeted step points `PLANRUN_DEVREADY_CLONE` at a missing folder and expects the line.
15. **`git config --get remote.origin.url` exiting 1 means no origin**, so the key is the `path:` key; any other git failure is `none (git failed: …)`.
16. **The commit steps end in a summary line** (`committed P11-T<n>`) instead of prose, so planrun confirms nothing and the plan runs unattended under `--auto read,build,modify`.

## Tasks

### P11-T1: Repo-file classes in the classifier

**Goal:** Spec §3 and §4. `policy/repo.rs` parses what planrun reads of the repo file (`schema` 1, `key` equal to the computed key, `classes` valid by the entry grammar, unique ignoring case; other fields ignored) and matches a command against an entry word by word. `heads::pwsh` gets the two slots: the pwsh form inside the `PWSH_DESTRUCTIVE` arm, the command form after DevReady's file where the verdict would be unknown; `heads::moves` and `heads::known` support the location rule and inert entries. The splitter notes a location change, and `explain` runs again without repo classes when one appears beside a match. `DefaultClassifier` carries the repo classes (`with_repo`, `repo`, `away_from_root`, `inert`; `new` and `Default` have none), and `Classification` names the entries that classed a command. The tests: the parser, the matches, 26 near-misses that stay Destructive, the location rule, inert entries, and no repo classes away from the root, for bash, or without a file. No existing row or snapshot changes.

**Files**

- Modify `crates/planrun-exec/src/policy/devready.rs`
- Modify `crates/planrun-exec/src/policy/heads.rs`
- Modify `crates/planrun-exec/src/policy/mod.rs`
- Modify `crates/planrun-exec/src/policy/pwsh.rs`
- Create `crates/planrun-exec/src/policy/repo.rs`
- Create `crates/planrun-exec/src/policy/repo_tests.rs`

Over 300 lines, so they come as exact diffs: `crates/planrun-exec/src/policy/heads.rs`, `crates/planrun-exec/src/policy/pwsh.rs`.

**Step 1 — write the files**

File `crates/planrun-exec/src/policy/devready.rs` (full contents):

```rust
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
```

File `crates/planrun-exec/src/policy/heads.rs` (exact diff; save the block as `$env:TEMP\p11-t1-crates-planrun-exec-src-policy-heads-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-exec/src/policy/heads.rs b/crates/planrun-exec/src/policy/heads.rs
index 6dc5cc6..06b67a4 100644
--- a/crates/planrun-exec/src/policy/heads.rs
+++ b/crates/planrun-exec/src/policy/heads.rs
@@ -6,6 +6,7 @@
 use super::PolicyClass::{self, Build, Destructive, Modify, Read};
 use super::Word;
 use super::devready::DevReadyEffects;
+use super::repo::{Entry, RepoClasses};
 
 /// A class, with the reason when it is Destructive.
 pub(super) type Verdict = (PolicyClass, Option<String>);
@@ -95,12 +96,17 @@ const BASH_MODIFY: &[&str] = &["chmod", "cp", "mkdir", "mv", "rmdir", "tee", "to
 
 /// A pwsh command by its name (lowercase, `.exe`/`.cmd` already dropped). The built-in tables
 /// come first, so DevReady's file cannot loosen any command planrun names; it only classes
-/// names planrun does not know (D100).
-pub(super) fn pwsh(name: &str, args: &[Word], devready: &DevReadyEffects) -> Verdict {
-    let name = PWSH_ALIASES
-        .iter()
-        .find(|(alias, _)| *alias == name)
-        .map_or(name, |(_, cmdlet)| cmdlet);
+/// names planrun does not know (D100). The repo file's entries (D101) apply in two slots: the
+/// pwsh form just before the Destructive-on-purpose list, and a command form where the verdict
+/// would be unknown; the entry that decided is put in `matched`.
+pub(super) fn pwsh(
+    name: &str,
+    args: &[Word],
+    devready: &DevReadyEffects,
+    repo: Option<&RepoClasses>,
+    matched: &mut Option<String>,
+) -> Verdict {
+    let name = alias(name);
     if let Some(verdict) = tool(name, args) {
         return verdict;
     }
@@ -115,13 +121,71 @@ pub(super) fn pwsh(name: &str, args: &[Word], devready: &DevReadyEffects) -> Ver
         "new-item" => new_item(args),
         "tee-object" => tee_object(args),
         "foreach-object" => foreach_object(args),
-        _ if PWSH_DESTRUCTIVE.contains(&name) => no(format!("`{name}`")),
+        _ if PWSH_DESTRUCTIVE.contains(&name) => {
+            match repo.and_then(|r| r.pwsh_match(name, args)) {
+                Some(entry) => from_entry(entry, matched),
+                None => no(format!("`{name}`")),
+            }
+        }
         _ => devready
             .verdict(name, args)
+            .or_else(|| {
+                repo.and_then(|r| r.command_match(name, args))
+                    .map(|entry| from_entry(entry, matched))
+            })
             .unwrap_or_else(|| no(format!("unknown command `{name}`"))),
     }
 }
 
+/// The class of a matched repo-file entry.
+fn from_entry(entry: &Entry, matched: &mut Option<String>) -> Verdict {
+    *matched = Some(entry.text.clone());
+    if entry.class == Destructive {
+        return no(format!("repo file: `{}`", entry.text));
+    }
+    ok(entry.class)
+}
+
+/// A pwsh name with its alias resolved.
+fn alias(name: &str) -> &str {
+    PWSH_ALIASES
+        .iter()
+        .find(|(alias, _)| *alias == name)
+        .map_or(name, |(_, cmdlet)| cmdlet)
+}
+
+/// Whether the pwsh command `name` (lowercase) changes the working directory (D101).
+pub(super) fn moves(name: &str) -> bool {
+    matches!(
+        alias(name),
+        "set-location" | "push-location" | "pop-location"
+    )
+}
+
+/// Whether planrun classes the pwsh command `name` (lowercase, `.exe` dropped) by its name:
+/// a tool, a table, the Destructive-on-purpose list or DevReady's file. A repo-file entry in
+/// the command form with such a head never matches (D101).
+pub(super) fn known(name: &str, devready: &DevReadyEffects) -> bool {
+    let name = alias(name);
+    matches!(
+        name,
+        "git"
+            | "cargo"
+            | "npm"
+            | "dotnet"
+            | "go"
+            | "rg"
+            | "jq"
+            | "remove-item"
+            | "new-item"
+            | "tee-object"
+            | "foreach-object"
+    ) || PWSH_READ.contains(&name)
+        || PWSH_MODIFY.contains(&name)
+        || PWSH_DESTRUCTIVE.contains(&name)
+        || devready.lists(name)
+}
+
 /// A bash command by its name.
 pub(super) fn bash(name: &str, args: &[Word]) -> Verdict {
     if let Some(verdict) = tool(name, args) {
```

File `crates/planrun-exec/src/policy/mod.rs` (full contents):

```rust
//! Policy classes and the command classifier (docs/architecture.md §6.5; decisions D13, D68,
//! D100, D101).
//!
//! The classifier is a built-in allowlist: a script's class is the highest class of any command
//! in it, a command the tables do not know is Destructive, and so is a script the splitter
//! cannot take apart with confidence. No format spec, `[checks]` entry or flag changes a class,
//! and a runner has one classifier, not one per format.

mod bash;
mod decide;
mod devready;
mod heads;
mod pwsh;
mod repo;
mod sed;

pub use decide::{Decision, Policy, PolicyError, Skip};
pub use devready::{DevReadyEffects, EffectsError, EffectsSource};
pub use repo::{Entry, RepoClasses, RepoError, RepoSource, parse_entry};

use std::sync::Arc;

use planrun_model::Shell;

/// The command classes of decision D13, least to most dangerous.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PolicyClass {
    /// Reads only (`git status`, `rg`).
    #[default]
    Read,
    /// Builds or tests (`cargo test`, `dotnet build`, `npm ci`).
    Build,
    /// Changes the repository (`git add`, `git commit`, `replace … -All`, file actions).
    Modify,
    /// Destroys or reaches outside (`Remove-Item -Recurse`, `git reset --hard`, `git push`,
    /// anything unclassified).
    Destructive,
}

/// Classifies a script: the most dangerous class of any command in it.
pub trait CommandClassifier: Send + Sync {
    /// The class of `script` run by `shell`.
    fn classify(&self, shell: Shell, script: &str) -> PolicyClass;
}

/// A script's class with the reasons that made it Destructive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Classification {
    /// The highest class of any command.
    pub class: PolicyClass,
    /// What made it Destructive (`git push`, `unknown command \`foo\``, `unparsed: …`), in
    /// script order; empty below Destructive.
    pub reasons: Vec<String>,
    /// The repo-file entries that classed a command (D101), in script order.
    pub repo: Vec<String>,
}

/// Why the repo classes were off for a script that changes location (D101).
pub const MOVES: &str = "repo classes off: the script changes location";

/// The built-in classifier (D68), with the tables of `heads.rs`, DevReady's classes (D100) and
/// the repo file's (D101). `Default` has neither, so every DevReady call and every repo script
/// is Destructive.
#[derive(Debug, Clone)]
pub struct DefaultClassifier {
    devready: Arc<DevReadyEffects>,
    repo: Arc<RepoClasses>,
    /// False when the session is away from the repository root: no repo classes.
    repo_on: bool,
}

impl Default for DefaultClassifier {
    fn default() -> Self {
        DefaultClassifier::new(Arc::default())
    }
}

impl DefaultClassifier {
    /// The classifier with DevReady's classes from `devready` and no repo classes.
    pub fn new(devready: Arc<DevReadyEffects>) -> DefaultClassifier {
        DefaultClassifier::with_repo(devready, Arc::default())
    }

    /// The classifier with DevReady's classes and the repo file's.
    pub fn with_repo(devready: Arc<DevReadyEffects>, repo: Arc<RepoClasses>) -> DefaultClassifier {
        DefaultClassifier {
            devready,
            repo,
            repo_on: true,
        }
    }

    /// The same classifier for a block that starts away from the repository root, where an
    /// entry's relative path would name another file: the repo classes are off (D101).
    pub fn away_from_root(&self) -> DefaultClassifier {
        DefaultClassifier {
            repo_on: false,
            ..self.clone()
        }
    }

    /// The DevReady classes it uses.
    pub fn devready(&self) -> &DevReadyEffects {
        &self.devready
    }

    /// The repo classes it uses.
    pub fn repo(&self) -> &RepoClasses {
        &self.repo
    }

    /// The repo file's command-form entries that never match, because planrun classes their
    /// head itself (D101).
    pub fn inert(&self) -> Vec<&Entry> {
        self.repo
            .entries()
            .iter()
            .filter(|e| !e.is_pwsh_form() && heads::known(e.head(), &self.devready))
            .collect()
    }

    /// The class of `script` and why.
    pub fn explain(&self, shell: Shell, script: &str) -> Classification {
        let repo = (self.repo_on && shell == Shell::Pwsh).then_some(&*self.repo);
        let acc = self.run(shell, script, repo);
        if !(acc.moved && !acc.repo.is_empty()) {
            return Classification {
                class: acc.class,
                reasons: acc.reasons,
                repo: acc.repo,
            };
        }
        let mut off = self.run(shell, script, None);
        if off.class == PolicyClass::Destructive {
            off.reasons.push(MOVES.to_owned());
        }
        Classification {
            class: off.class,
            reasons: off.reasons,
            repo: Vec::new(),
        }
    }

    fn run(&self, shell: Shell, script: &str, repo: Option<&RepoClasses>) -> Acc {
        let mut acc = Acc::default();
        let parsed = match shell {
            Shell::Pwsh => pwsh::classify(script, &mut acc, &self.devready, repo),
            Shell::Bash => bash::classify(script, &mut acc),
        };
        if let Err(why) = parsed {
            acc.add(PolicyClass::Destructive, Some(format!("unparsed: {why}")));
        }
        acc
    }
}

impl CommandClassifier for DefaultClassifier {
    fn classify(&self, shell: Shell, script: &str) -> PolicyClass {
        self.explain(shell, script).class
    }
}

/// One word of a command as the splitter saw it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Word {
    /// Its text: the value without quotes when `literal`, the raw spelling otherwise.
    pub text: String,
    /// No variable, subexpression or other expansion: `text` is exactly the value.
    pub literal: bool,
    /// Some part was quoted (a quoted word is never a parameter or a keyword).
    pub quoted: bool,
}

impl Word {
    /// A literal word that was not quoted.
    pub fn bare(&self) -> Option<&str> {
        (self.literal && !self.quoted).then_some(self.text.as_str())
    }
}

/// What the splitter found so far: the highest class, the reasons for Destructive, the
/// repo-file entries that classed a command, and whether a command changes location.
#[derive(Debug, Default)]
pub(crate) struct Acc {
    pub class: PolicyClass,
    pub reasons: Vec<String>,
    pub repo: Vec<String>,
    pub moved: bool,
}

impl Acc {
    /// Raises the class to `class`; a reason is kept only for Destructive.
    pub fn add(&mut self, class: PolicyClass, reason: Option<String>) {
        self.class = self.class.max(class);
        if class == PolicyClass::Destructive {
            self.reasons
                .push(reason.unwrap_or_else(|| "destructive".to_owned()));
        }
    }
}

/// A redirection target's class (D68): nothing for the null device, Modify for a literal
/// relative path without `..`, Destructive for anything else.
pub(crate) fn redirect_target(word: &Word, acc: &mut Acc) {
    let text = word.text.as_str();
    let null = ["$null", "/dev/null"].contains(&text) || text.eq_ignore_ascii_case("nul");
    if null && (word.literal || text == "$null") {
        return;
    }
    let relative = word.literal
        && !text.is_empty()
        && !text.starts_with(['/', '\\', '~'])
        && !text.contains(':')
        && !text.split(['/', '\\']).any(|s| s == "..");
    if relative {
        acc.add(PolicyClass::Modify, None);
        return;
    }
    acc.add(
        PolicyClass::Destructive,
        Some(format!("a redirection to `{text}`")),
    );
}

#[cfg(test)]
mod tests;
```

File `crates/planrun-exec/src/policy/pwsh.rs` (exact diff; save the block as `$env:TEMP\p11-t1-crates-planrun-exec-src-policy-pwsh-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-exec/src/policy/pwsh.rs b/crates/planrun-exec/src/policy/pwsh.rs
index dbb94df..2a1e134 100644
--- a/crates/planrun-exec/src/policy/pwsh.rs
+++ b/crates/planrun-exec/src/policy/pwsh.rs
@@ -6,6 +6,7 @@
 //! makes the whole script Destructive.
 
 use super::devready::DevReadyEffects;
+use super::repo::RepoClasses;
 use super::{Acc, PolicyClass, Word, heads, redirect_target};
 
 #[rustfmt::skip]
@@ -31,14 +32,21 @@ const PURE_METHODS: &[&str] = &[
 
 type Parsed = Result<(), String>;
 
-/// Classifies a pwsh script into `acc`, with DevReady's classes from `devready`.
-pub(super) fn classify(script: &str, acc: &mut Acc, devready: &DevReadyEffects) -> Parsed {
+/// Classifies a pwsh script into `acc`, with DevReady's classes from `devready` and the repo
+/// file's from `repo` (none: off).
+pub(super) fn classify(
+    script: &str,
+    acc: &mut Acc,
+    devready: &DevReadyEffects,
+    repo: Option<&RepoClasses>,
+) -> Parsed {
     let chars: Vec<char> = script.chars().collect();
     let mut parser = Parser {
         c: &chars,
         i: 0,
         acc,
         devready,
+        repo,
     };
     parser.statements(None, false)
 }
@@ -68,6 +76,7 @@ struct Parser<'a> {
     i: usize,
     acc: &'a mut Acc,
     devready: &'a DevReadyEffects,
+    repo: Option<&'a RepoClasses>,
 }
 
 impl Parser<'_> {
@@ -545,7 +554,12 @@ impl Parser<'_> {
             .strip_suffix(".exe")
             .or_else(|| name.strip_suffix(".cmd"))
             .unwrap_or(name);
-        let (class, reason) = heads::pwsh(name, args, self.devready);
+        if heads::moves(name) {
+            self.acc.moved = true;
+        }
+        let mut matched = None;
+        let (class, reason) = heads::pwsh(name, args, self.devready, self.repo, &mut matched);
+        self.acc.repo.extend(matched);
         self.acc.add(class, reason);
     }
 }
```

File `crates/planrun-exec/src/policy/repo.rs` (full contents):

```rust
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
```

File `crates/planrun-exec/src/policy/repo_tests.rs` (full contents):

```rust
//! Repo-file classes (D101): the file's parser, and the two slots against near-misses. The key,
//! the name and the entry grammar against DevReady's vectors are in `repo_file_tests.rs`.

use std::sync::Arc;

use planrun_model::Shell;

use super::super::PolicyClass::{self, Build, Destructive, Modify, Read};
use super::super::devready::fixture;
use super::super::{DefaultClassifier, MOVES};
use super::{RepoClasses, RepoError, RepoSource};

const KEY: &str = "github.com/renseck/greeter";

fn file(classes: &str) -> String {
    format!(
        r#"{{ "schema": 1, "key": "{KEY}", "toolchains": {{ "pwsh": ">=7.4" }}, "classes": {{ {classes} }} }}"#
    )
}

fn parse(text: &str) -> Result<RepoClasses, RepoError> {
    RepoClasses::parse(text, "x/greeter.json", KEY)
}

fn refused(text: &str) -> RepoError {
    match parse(text) {
        Ok(_) => panic!("accepted: {text}"),
        Err(e) => e,
    }
}

/// The classes of the policy tests: DevReady's synthetic fixture and these entries.
fn classifier() -> DefaultClassifier {
    let text = file(
        r#"
        "pwsh -NoProfile -File test/guards/Test-Guards.ps1": "build",
        "powershell -NoProfile -File test/guards/Test-Guards.ps1": "build",
        "pwsh -NoProfile -File test/guards/Test-Guards.ps1 -Filter '03-*'": "build",
        "pwsh -NoProfile -File dev/Build-ClaudePlugin.ps1": "modify",
        "pwsh -NoProfile -File dev/Build-ClaudePlugin.ps1 -Check": "read",
        "make test": "build",
        "danger": "destructive",
        "git push": "read",
        "gitinfo": "destructive""#,
    );
    let repo = parse(&text).unwrap_or_else(|e| panic!("{e}"));
    let devready = Arc::new(fixture().devready().clone());
    DefaultClassifier::with_repo(devready, Arc::new(repo))
}

fn check(classifier: &DefaultClassifier, shell: Shell, rows: &[(&str, PolicyClass)]) {
    for (script, class) in rows {
        let found = classifier.explain(shell, script);
        assert_eq!(
            found.class, *class,
            "{shell:?} {script:?}: {:?}",
            found.reasons
        );
        assert_eq!(
            found.reasons.is_empty(),
            *class != Destructive,
            "{script:?}"
        );
    }
}

#[test]
fn a_file_parses_and_names_its_source() {
    let repo = parse(&file(r#""make test": "build""#)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(repo.entries().len(), 1);
    assert_eq!(repo.entries()[0].class, Build);
    let source = repo.source();
    assert_eq!(
        source,
        &RepoSource::Found {
            key: KEY.to_owned(),
            path: "x/greeter.json".to_owned(),
            entries: 1,
        }
    );
    assert_eq!(
        source.to_string(),
        "github.com/renseck/greeter from x/greeter.json (1 entry)"
    );
}

#[test]
fn a_file_without_classes_has_none() {
    let text = format!(r#"{{ "schema": 1, "key": "{KEY}", "tasks": {{ "test": "make test" }} }}"#);
    let repo = parse(&text).unwrap_or_else(|e| panic!("{e}"));
    assert!(repo.entries().is_empty());
    assert!(repo.source().to_string().ends_with("(0 entries)"));
}

#[test]
fn what_planrun_reads_is_strict() {
    let key = |k: &str| format!(r#"{{ "schema": 1, "key": "{k}" }}"#);
    assert!(matches!(refused("[]"), RepoError::Shape(_)));
    assert!(matches!(refused(r#"{ "key": "x" }"#), RepoError::Shape(_)));
    assert_eq!(
        refused(&format!(r#"{{ "schema": 2, "key": "{KEY}" }}"#)),
        RepoError::Schema("2".to_owned())
    );
    assert!(matches!(refused(r#"{ "schema": 1 }"#), RepoError::Shape(_)));
    assert_eq!(
        refused(&key("github.com/renseck/other")),
        RepoError::Key {
            found: "github.com/renseck/other".to_owned(),
            expected: KEY.to_owned(),
        }
    );
    let entry = |text: &str| match refused(&file(text)) {
        RepoError::Entry { entry, why } => (entry, why),
        other => panic!("{other}"),
    };
    assert_eq!(entry(r#""make test": "Build""#).0, "make test");
    assert!(entry(r#""make test": 1"#).1.contains("not read, build"));
    assert!(
        entry(r#""pwsh -nop -File x.ps1": "build""#)
            .1
            .contains("pwsh form")
    );
    let (twice, why) = entry(r#""make test": "build", "Make Test": "read""#);
    assert_eq!(
        (twice.as_str(), why.as_str()),
        ("Make Test", "written twice (ignoring case)")
    );
    let (exact, _) = entry(r#""make test": "build", "make test": "read""#);
    assert_eq!(exact, "make test");
    let list = format!(r#"{{ "schema": 1, "key": "{KEY}", "classes": [] }}"#);
    assert!(matches!(refused(&list), RepoError::Shape(_)));
}

#[test]
fn the_two_slots_class_exact_commands() {
    #[rustfmt::skip]
    let rows = [
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1", Build),
        ("powershell -NoProfile -File test/guards/Test-Guards.ps1", Build),
        ("pwsh.exe -NoProfile -File test/guards/Test-Guards.ps1", Build),
        ("powershell.exe -NoProfile -File test/guards/Test-Guards.ps1", Build),
        ("& pwsh -NoProfile -File test/guards/Test-Guards.ps1", Build),
        ("pwsh -noprofile -FILE test\\guards\\Test-Guards.ps1", Build),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1 -Filter 03-*", Build),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1 -Filter '03-*'", Build),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1 -Filter \"03-*\"", Build),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1; if ($LASTEXITCODE) { exit 1 }", Build),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1 | Select-Object -Last 3", Build),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1 2>&1", Build),
        ("$env:DEVREADY_TEST_VOLUME = '1'\npwsh -NoProfile -File test/guards/Test-Guards.ps1", Build),
        ("pwsh -NoProfile -File dev/Build-ClaudePlugin.ps1", Modify),
        ("pwsh -NoProfile -File dev/Build-ClaudePlugin.ps1 -Check", Read),
        ("pwsh -NoProfile -File dev/Build-ClaudePlugin.ps1 -Check; cargo test", Build),
        ("make test", Build),
        ("make.exe test", Build),
    ];
    check(&classifier(), Shell::Pwsh, &rows);
}

#[test]
fn near_misses_stay_destructive() {
    #[rustfmt::skip]
    let rows = [
        ("pwsh -NoProfile -File $runner", Destructive),
        ("pwsh -NoProfile -File $runner.FullName", Destructive),
        ("foreach ($r in 'test/guards/Test-Guards.ps1') { pwsh -NoProfile -File $r }", Destructive),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1 -Extra", Destructive),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1 -Filter 04-*", Destructive),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1 -Filter", Destructive),
        ("pwsh -NoProfile -File test/guards", Destructive),
        ("pwsh -NoProfile -File dev/Build-ClaudePlugin.ps1 -Check -Verbose", Destructive),
        ("pwsh -NoProfile -File dev/Build-ClaudePlugin.ps1 '-Check'", Destructive),
        ("pwsh -nop -File test/guards/Test-Guards.ps1", Destructive),
        ("pwsh -NoProfile:$true -File test/guards/Test-Guards.ps1", Destructive),
        ("pwsh -NoProfile -Command test/guards/Test-Guards.ps1", Destructive),
        ("pwsh -NoProfile -c 'test/guards/Test-Guards.ps1'", Destructive),
        ("pwsh -File test/guards/Test-Guards.ps1 -NoProfile", Destructive),
        ("pwsh -File test/guards/Test-Guards.ps1", Destructive),
        ("pwsh -NoProfile -File ../greeter/test/guards/Test-Guards.ps1", Destructive),
        ("pwsh -NoProfile -File C:/greeter/test/guards/Test-Guards.ps1", Destructive),
        ("pwsh -NoProfile -File test/guards/test-guards.ps1", Destructive),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1x", Destructive),
        ("C:\\pwsh\\pwsh.exe -NoProfile -File test/guards/Test-Guards.ps1", Destructive),
        ("bash -NoProfile -File test/guards/Test-Guards.ps1", Destructive),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1; git push", Destructive),
        ("make test -j", Destructive),
        ("make", Destructive),
        ("danger", Destructive),
        ("git push", Destructive),
    ];
    check(&classifier(), Shell::Pwsh, &rows);
}

#[test]
fn a_location_change_turns_the_repo_classes_off() {
    let classifier = classifier();
    for script in [
        "Set-Location sub\npwsh -NoProfile -File test/guards/Test-Guards.ps1",
        "pwsh -NoProfile -File test/guards/Test-Guards.ps1\ncd ..",
        "pushd sub; pwsh -NoProfile -File test/guards/Test-Guards.ps1; popd",
        "sl sub; make test",
        "Push-Location sub; make test",
    ] {
        let found = classifier.explain(Shell::Pwsh, script);
        assert_eq!(found.class, Destructive, "{script}");
        assert!(found.repo.is_empty(), "{script}");
        assert_eq!(
            found.reasons.last().map(String::as_str),
            Some(MOVES),
            "{script}"
        );
    }
    let plain = classifier.explain(Shell::Pwsh, "Set-Location sub; cargo test");
    assert_eq!((plain.class, plain.reasons.len()), (Build, 0));
}

#[test]
fn the_entries_that_classed_a_command_are_named() {
    let classifier = classifier();
    let found = classifier.explain(
        Shell::Pwsh,
        "pwsh -NoProfile -File test/guards/Test-Guards.ps1\nmake test\ngit status",
    );
    assert_eq!(found.class, Build);
    assert_eq!(
        found.repo,
        [
            "pwsh -NoProfile -File test/guards/Test-Guards.ps1",
            "make test"
        ]
    );
    let danger = classifier.explain(Shell::Pwsh, "danger");
    assert_eq!(danger.reasons, ["repo file: `danger`"]);
    assert_eq!(danger.repo, ["danger"]);
}

#[test]
fn entries_for_heads_planrun_classes_are_inert() {
    let classifier = classifier();
    let inert: Vec<&str> = classifier.inert().iter().map(|e| e.text.as_str()).collect();
    assert_eq!(inert, ["git push", "gitinfo"]);
    check(
        &classifier,
        Shell::Pwsh,
        &[("git push", Destructive), ("gitinfo", Read)],
    );
}

#[test]
fn away_from_the_root_bash_and_no_file_use_no_repo_classes() {
    let line = "pwsh -NoProfile -File test/guards/Test-Guards.ps1";
    let away = classifier().away_from_root();
    assert_eq!(away.explain(Shell::Pwsh, line).class, Destructive);
    assert_eq!(away.explain(Shell::Pwsh, "make test").class, Destructive);
    assert_eq!(classifier().explain(Shell::Bash, line).class, Destructive);
    assert_eq!(
        classifier().explain(Shell::Bash, "make test").class,
        Destructive
    );
    assert_eq!(fixture().explain(Shell::Pwsh, line).class, Destructive);
    assert_eq!(
        DefaultClassifier::default()
            .explain(Shell::Pwsh, line)
            .class,
        Destructive
    );
}
```

**Step 2 — verify**

Targeted: the classifier's tests, the repo rows with them:

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; cargo test -p planrun-exec --lib policy
```

Expected (exit code 0; summary lines):

```text
test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 64 filtered out; finished in …s
```

Gate:

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; cargo fmt --check; if ($LASTEXITCODE -eq 0) { cargo clippy --all-targets -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo clippy -p planrun-cli --all-targets --features e2e -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo test }; if ($LASTEXITCODE -eq 0) { cargo test -p planrun-cli --features e2e --test run }; $gate = $LASTEXITCODE; "gate exit code: $gate"
```

Expected (exit code 0; summary lines):

```text
gate exit code: 0
```

**Step 3 — commit**

Only the task's paths are staged, only when the gate's exit code above was 0, and only when every staged file is the verified one. `git status --porcelain` prints nothing after it:

```powershell
if ($gate -ne 0) { "the gate failed (exit code $gate): fix the task before committing"; exit 1 }
git add -A -- crates/planrun-exec/src/policy/devready.rs crates/planrun-exec/src/policy/heads.rs crates/planrun-exec/src/policy/mod.rs crates/planrun-exec/src/policy/pwsh.rs crates/planrun-exec/src/policy/repo.rs crates/planrun-exec/src/policy/repo_tests.rs
$verified = [ordered]@{
    'crates/planrun-exec/src/policy/devready.rs' = 'fad0b7f8d209b424706d5e5434454ece10fd6f41'
    'crates/planrun-exec/src/policy/heads.rs' = '06b67a42145abf01ca25970f1c239668f54051b8'
    'crates/planrun-exec/src/policy/mod.rs' = 'd9582944b445f8cd9e885d4299ef19da599b898b'
    'crates/planrun-exec/src/policy/pwsh.rs' = '2a1e134b71ab4ea2646935f29304f8c59aef0b42'
    'crates/planrun-exec/src/policy/repo.rs' = 'e52958716eebb952d54702bc8ac8388bb487951d'
    'crates/planrun-exec/src/policy/repo_tests.rs' = '943ba0d72b716f106aea508247d586142cbd395a'
}
$differ = @($verified.Keys | Where-Object { (git rev-parse ":$_") -ne $verified[$_] })
if ($differ.Count -ne 0) { "staged files differ from the verified tree: $($differ -join ', ')"; exit 1 }
git commit -q -m "P11-T1: repo-file classes in the classifier"
if ($LASTEXITCODE -ne 0) { exit 1 }
"committed P11-T1"
git status --porcelain
```

Expected (exit code 0; summary lines):

```text
committed P11-T1
```

### P11-T2: The repo file's key, name, folder and lookup

**Goal:** Spec §5 and §7. `repo_file.rs` computes the key (the origin normalised as DevReady's repo.md says, or the `path:` key of the main work tree), the file name, and the folder (`DEVREADY_REPOS_DIR`, else `~/.devready/repos`), then reads the file without pwsh; every failure is `none (<why>)`. `tests/fixtures/devready-repo-vectors.json` is DevReady's vectors file, vendored; `repo_file_tests.rs` runs every key, name and entry vector, pins the copy's SHA-256, and compares it with the sibling clone, printing a `SKIPPED:` line past libtest's capture when there is none. `Fixture::env` points `DEVREADY_REPOS_DIR` at a folder of the fixture's own. Nothing calls the lookup yet.

**Files**

- Modify `Cargo.lock`
- Modify `crates/planrun-exec/Cargo.toml`
- Modify `crates/planrun-exec/src/lib.rs`
- Create `crates/planrun-exec/src/repo_file.rs`
- Create `crates/planrun-exec/src/repo_file_tests.rs`
- Create `tests/fixtures/devready-repo-vectors.json`
- Modify `tests/support/fixture.rs`

Over 300 lines, so they come as exact diffs: `Cargo.lock`.

**Step 1 — write the files**

File `Cargo.lock` (exact diff; save the block as `$env:TEMP\p11-t2-Cargo-lock.patch`, outside the repository, then apply it):

```diff
diff --git a/Cargo.lock b/Cargo.lock
index 5bcf3ca..ea880dc 100644
--- a/Cargo.lock
+++ b/Cargo.lock
@@ -701,6 +701,7 @@ dependencies = [
  "planrun-model",
  "serde",
  "serde_json",
+ "sha2",
  "similar 3.2.1",
  "thiserror",
  "toml",
```

File `crates/planrun-exec/Cargo.toml` (full contents):

```toml
[package]
name = "planrun-exec"
description = "Executes a typed plan against a git repository: workspace, git, shells, expectations, policy, journal, runner"
version.workspace = true
edition.workspace = true
license.workspace = true
publish.workspace = true

# Deliberately no dependency on planrun-parse: execution sees only the IR (D2).
[dependencies]
planrun-model.workspace = true
serde.workspace = true
serde_json.workspace = true
sha2.workspace = true
similar.workspace = true
thiserror.workspace = true
toml.workspace = true

[lints]
workspace = true
```

File `crates/planrun-exec/src/lib.rs` (full contents):

```rust
//! Executes a typed plan against a git repository (docs/architecture.md §6). Phases 3–5.
//!
//! Modules (docs/roadmap.md; P3 built the first eight, P4 the next three):
//!
//! - [`workspace`]: the repository root, [`RepoPath`](planrun_model::RepoPath) resolution with
//!   the link and case check, and the one writer (temp file, second check, rename; D52).
//! - [`eol`]: the line endings of written files (D10, D54).
//! - [`git`]: a thin wrapper over the `git` binary: `apply` with the patch on stdin,
//!   `hash-object`, `status --porcelain` without optional locks, `rev-parse`, `cat-file`,
//!   `check-attr`, `update-index`, `ls-files`; [`BlobId`](git::BlobId).
//! - [`tree`]: the virtual tree, a temporary index and object directory (D52).
//! - [`handler`]: one [`ActionHandler`] per action kind, which simulates it on a virtual tree;
//!   the [`HandlerSet`] is the execution-side plugin point.
//! - [`transaction`]: a step's file actions as prepare, then commit, with rollback (D53); the
//!   disk is checked again between the two (D78).
//! - [`done`]: a journaled step's state on the disk, for resume (D14, D77).
//! - [`preflight`]: task preflight and the dry run over one virtual tree (D50, D55).
//! - [`finding`]: what preflight, a simulation and the dry run report.
//! - [`shell`]: persistent pwsh and bash sessions behind [`ShellSession`] (D60–D65).
//! - [`expect`]: a run against its expectation: exit codes, summary lines with `…`, what asks
//!   for confirmation (D11, D66).
//! - [`policy`]: command classes and the [`CommandClassifier`]: a built-in allowlist over a
//!   splitter per shell (D13, D68).
//! - [`journal`]: one JSONL file per plan under `<git-dir>/planrun/`, the write-ahead recorder
//!   (D18, D76).
//! - [`lock`]: one planrun per repository (D77).
//! - [`runner`]: the state machine Task → Step → Action over the journal and the sessions,
//!   talking to a [`Ui`] (D73–D81).
//! - [`ui`]: the [`Ui`] trait and its questions (D15, D74).
//! - [`discover`]: what the repository and the user's config directory hold for planrun: format
//!   specs, the plan globs (P7, D96).
//! - [`devready`]: where DevReady's effects file is, for the classifier's DevReady classes
//!   (P10, D100).
//! - [`repo_file`]: where Rens' DevReady repo file is, for the classifier's repo classes
//!   (P11, D101).

pub mod devready;
pub mod discover;
pub mod done;
pub mod eol;
pub mod expect;
pub mod finding;
pub mod git;
pub mod handler;
pub mod journal;
pub mod lock;
pub mod policy;
pub mod preflight;
pub mod repo_file;
pub mod runner;
pub mod shell;
pub mod transaction;
pub mod tree;
pub mod ui;
pub mod workspace;

pub use handler::{ActionHandler, HandlerSet};
pub use policy::{CommandClassifier, PolicyClass};
pub use shell::{ScriptRun, ShellSession};
pub use ui::Ui;

#[cfg(test)]
#[path = "../../../tests/support/fixture.rs"]
mod fixture;
#[cfg(test)]
#[path = "../tests/support/ir.rs"]
mod ir;

/// The state of an action's effects on disk, for resuming (decision D14).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoneState {
    /// Every effect is present (postimages match).
    Done,
    /// No effect is present (preimages match).
    NotDone,
    /// Some are, some are not, or neither matches: the user decides.
    Unknown,
}
```

File `crates/planrun-exec/src/repo_file.rs` (full contents):

```rust
//! Where Rens' DevReady repo file is (decision D101): `~/.devready/repos/<name>.json`, named
//! after the repository's key, as DevReady's `docs/design/repo.md` (The repo key, The repo
//! file) defines them. DevReady's vectors (`tests/fixtures/devready-repo-vectors.json`) pin the
//! key, the name and the entry grammar in both implementations.
//!
//! No pwsh: one or two git calls and a file read, each time a plan is looked at. `DEVREADY_REPOS_DIR`
//! (DevReady's test seam, the same meaning here) replaces the folder. Every failure is a
//! [`RepoClasses::missing`] that says why, so every command keeps its built-in class.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use planrun_model::Plan;
use sha2::{Digest, Sha256};

use crate::devready::has_pwsh_script;
use crate::git::Git;
use crate::policy::RepoClasses;
use crate::shell::SessionConfig;

/// The variable that replaces the folder of repo files.
pub const VAR: &str = "DEVREADY_REPOS_DIR";

/// The repo classes `plan` needs: [`lookup`] when it has a pwsh script, else none.
pub fn for_plan(plan: &Plan, config: &SessionConfig) -> Arc<RepoClasses> {
    if !has_pwsh_script(plan) {
        return Arc::new(RepoClasses::missing("no pwsh scripts"));
    }
    Arc::new(lookup(&config.root, &config.env))
}

/// The repo classes of the repository at `root`, with `env` added to git's environment and
/// read first for [`VAR`].
pub fn lookup(root: &Path, env: &[(OsString, OsString)]) -> RepoClasses {
    let mut git_env = env.to_vec();
    git_env.push(("GIT_OPTIONAL_LOCKS".into(), "0".into()));
    let git = Git::new(root, git_env);
    let key = match key_of(&git) {
        Ok(key) => key,
        Err(why) => return RepoClasses::missing(format!("git failed: {why}")),
    };
    let Some(folder) = folder(pinned(env), home()) else {
        return RepoClasses::missing("no home folder");
    };
    let path = folder.join(file_name(&key));
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return RepoClasses::missing("no repo file");
        }
        Err(e) => return RepoClasses::missing(format!("{}: {e}", path.display())),
    };
    let shown = path.display().to_string();
    RepoClasses::parse(&text, &shown, &key)
        .unwrap_or_else(|e| RepoClasses::missing(format!("invalid: {shown}: {e}")))
}

/// The repository's key: its origin normalised, or a `path:` key for the main work tree.
fn key_of(git: &Git) -> Result<String, String> {
    let url = match git.run(&["config", "--get", "remote.origin.url"], None, &[]) {
        Ok(out) => String::from_utf8_lossy(&out).trim().to_owned(),
        Err(crate::git::GitError::Failed { code: Some(1), .. }) => String::new(),
        Err(e) => return Err(e.to_string()),
    };
    if let Some(key) = key_from_url(&url) {
        return Ok(key);
    }
    let lines = git
        .rev_parse(&[
            "--path-format=absolute",
            "--show-toplevel",
            "--git-common-dir",
        ])
        .map_err(|e| e.to_string())?;
    let mut lines = lines.lines().map(str::trim);
    let root = lines.next().unwrap_or_default();
    let common = lines.next().unwrap_or_default();
    let common = common.replace('\\', "/");
    let main = match common.trim_end_matches('/').strip_suffix("/.git") {
        Some(parent) => parent.to_owned(),
        None => root.replace('\\', "/"),
    };
    Ok(path_key(&main))
}

/// The `path:` key of a main work tree's root.
pub fn path_key(root: &str) -> String {
    format!(
        "path:{}",
        root.replace('\\', "/").trim_end_matches('/').to_lowercase()
    )
}

/// A remote URL as its repo key, or `None` for a local path or `file:` URL. The scheme, the user
/// info (and any token in it), the port, case, a trailing `/` and `.git` are dropped; Azure
/// DevOps forms become `dev.azure.com/<org>/<project>/<repo>`.
pub fn key_from_url(url: &str) -> Option<String> {
    let u = url.trim();
    if u.is_empty() || is_local(u) {
        return None;
    }
    let u = match scheme_end(u) {
        Some(end) => {
            let rest = &u[end..];
            let rest = match rest.find('@') {
                Some(at) if !rest[..at].contains('/') => &rest[at + 1..],
                _ => rest,
            };
            drop_port(rest)
        }
        None => scp(u)?,
    };
    let u = percent_decode(&u).to_lowercase();
    let mut u = collapse_slashes(&u).trim_end_matches('/').to_owned();
    if let Some(stem) = u.strip_suffix(".git") {
        u = stem.trim_end_matches('/').to_owned();
    }
    Some(azure(&u).unwrap_or(u))
}

/// `file:`, a drive (`C:\`, `C:/`), a UNC path, an absolute or a relative path.
fn is_local(u: &str) -> bool {
    let b = u.as_bytes();
    let drive =
        b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && matches!(b[2], b'\\' | b'/');
    u.starts_with("file:") || drive || u.starts_with(r"\\") || u.starts_with(['/', '.'])
}

/// The end of `scheme://`: a letter, then letters, digits, `+`, `.` or `-`.
fn scheme_end(u: &str) -> Option<usize> {
    let sep = u.find("://")?;
    let scheme = &u[..sep];
    let mut chars = scheme.chars();
    let first = chars.next()?;
    let valid = first.is_ascii_alphabetic()
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'));
    valid.then_some(sep + 3)
}

/// `host:port/rest` without the port.
fn drop_port(rest: &str) -> String {
    let (host_port, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, ""),
    };
    match host_port.split_once(':') {
        Some((host, port))
            if !host.is_empty() && !port.is_empty() && port.chars().all(|c| c.is_ascii_digit()) =>
        {
            format!("{host}{path}")
        }
        _ => rest.to_owned(),
    }
}

/// An scp-like `[user@]host:path` as `host/path`: with the user part when that parses, else
/// without it, as DevReady's `^(?:[^@/]+@)?([^:/]+):(.+)$` backtracks.
fn scp(u: &str) -> Option<String> {
    let user = match u.find('@') {
        Some(at) if at > 0 && !u[..at].contains('/') => Some(&u[at + 1..]),
        _ => None,
    };
    user.and_then(host_path).or_else(|| host_path(u))
}

fn host_path(rest: &str) -> Option<String> {
    let (host, path) = rest.split_once(':')?;
    if host.is_empty() || host.contains('/') || path.is_empty() {
        return None;
    }
    Some(format!("{host}/{path}"))
}

/// `%XX` decoded; the text as it is when the bytes are not UTF-8.
fn percent_decode(u: &str) -> String {
    let b = u.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        let pair = (b[i] == b'%' && i + 2 < b.len()).then(|| (hex(b[i + 1]), hex(b[i + 2])));
        if let Some((Some(h), Some(l))) = pair {
            out.push((h * 16 + l) as u8);
            i += 3;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| u.to_owned())
}

fn collapse_slashes(u: &str) -> String {
    let mut out = String::with_capacity(u.len());
    for c in u.chars() {
        if c == '/' && out.ends_with('/') {
            continue;
        }
        out.push(c);
    }
    out
}

/// The Azure DevOps forms, in DevReady's order.
fn azure(u: &str) -> Option<String> {
    let segs: Vec<&str> = u.split('/').collect();
    let key =
        |org: &str, project: &str, repo: &str| format!("dev.azure.com/{org}/{project}/{repo}");
    match segs.as_slice() {
        [host, "v3", org, project, repo]
            if *host == "ssh.dev.azure.com" || *host == "vs-ssh.visualstudio.com" =>
        {
            return Some(key(org, project, repo));
        }
        ["dev.azure.com", org, project, "_git", repo] => return Some(key(org, project, repo)),
        ["dev.azure.com", org, "_git", repo] => return Some(key(org, repo, repo)),
        _ => {}
    }
    let org = segs
        .first()?
        .strip_suffix(".visualstudio.com")
        .filter(|o| !o.is_empty() && !o.contains('.'))?;
    match &segs[1..] {
        ["defaultcollection", project, "_git", repo] | [project, "_git", repo] => {
            Some(key(org, project, repo))
        }
        // `defaultcollection/_git/<repo>` is the form above, with `defaultcollection` as the
        // project, as in DevReady (its rule 4 comes first).
        ["_git", repo] => Some(key(org, repo, repo)),
        _ => None,
    }
}

/// The repo file's name for `key`: `[a-z0-9.-]` kept, any other character `_`; a `path:` key is
/// `path_` and the first 16 hex characters of its SHA-256.
pub fn file_name(key: &str) -> String {
    if key.starts_with("path:") {
        let hash = Sha256::digest(key.as_bytes());
        let hex: String = hash[..8].iter().map(|b| format!("{b:02x}")).collect();
        return format!("path_{hex}.json");
    }
    let name: String = key
        .chars()
        .map(|c| {
            if c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    format!("{name}.json")
}

/// The folder of repo files: `pinned` (the variable) when set and not empty, else
/// `<home>/.devready/repos`.
pub fn folder(pinned: Option<OsString>, home: Option<PathBuf>) -> Option<PathBuf> {
    if let Some(dir) = pinned.filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    Some(home?.join(".devready").join("repos"))
}

/// [`VAR`] from the sessions' extra environment, else from planrun's own.
fn pinned(env: &[(OsString, OsString)]) -> Option<OsString> {
    env.iter()
        .rev()
        .find(|(k, _)| k == VAR)
        .map(|(_, v)| v.clone())
        .or_else(|| std::env::var_os(VAR))
}

/// `USERPROFILE` on Windows, `HOME` elsewhere.
fn home() -> Option<PathBuf> {
    let var = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    std::env::var_os(var)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

#[cfg(test)]
#[path = "repo_file_tests.rs"]
mod tests;
```

File `crates/planrun-exec/src/repo_file_tests.rs` (full contents):

```rust
//! The repo key, the file name and the entry grammar against DevReady's vectors (vendored, with a
//! drift check against the sibling clone), and the lookup against a fixture repository.

use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use sha2::{Digest, Sha256};

use super::{file_name, folder, key_from_url, lookup, path_key};
use crate::fixture::Fixture;
use crate::policy::{PolicyClass, RepoSource, parse_entry};

/// DevReady's `docs/design/repo-vectors.json`, vendored.
const VECTORS: &str = include_str!("../../../tests/fixtures/devready-repo-vectors.json");

/// The SHA-256 of the vendored copy (LF line endings): a hand edit fails
/// `the_vendored_vectors_are_unchanged`. Re-vendoring updates both.
const VECTORS_SHA256: &str = "e9bf623ccc1ffc5d8b7088b6cd1fb63142d750479ccfca5b3776b47aa9c4263e";

#[derive(Deserialize)]
struct Vectors {
    version: u64,
    keys: Vec<KeyCase>,
    names: Vec<NameCase>,
    entries: Vec<EntryCase>,
}

#[derive(Deserialize)]
struct KeyCase {
    url: String,
    key: Option<String>,
}

#[derive(Deserialize)]
struct NameCase {
    key: String,
    name: String,
}

#[derive(Deserialize)]
struct EntryCase {
    entry: String,
    valid: bool,
}

fn lf(text: &str) -> String {
    text.replace("\r\n", "\n")
}

fn vectors() -> Vectors {
    serde_json::from_str(VECTORS).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn the_vendored_vectors_are_unchanged() {
    let hash = Sha256::digest(lf(VECTORS).as_bytes());
    let hex: String = hash.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(
        hex, VECTORS_SHA256,
        "tests/fixtures/devready-repo-vectors.json is not the vendored copy: copy DevReady's \
         docs/design/repo-vectors.json over it and update VECTORS_SHA256"
    );
    assert_eq!(vectors().version, 1);
}

/// The sibling DevReady clone's vectors equal the vendored copy. No clone, or a clone without
/// the file: a SKIPPED line straight to the process's stderr, which libtest does not capture
/// (it captures `eprintln!`), so every `cargo test` run shows it.
#[test]
fn the_vendored_vectors_equal_devready_s() {
    let clone = std::env::var_os("PLANRUN_DEVREADY_CLONE")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../DevReady"));
    let file = clone.join("docs/design/repo-vectors.json");
    let Ok(theirs) = std::fs::read_to_string(&file) else {
        let line = format!(
            "SKIPPED: no {}; repo vectors not compared\n",
            file.display()
        );
        let _ = std::io::stderr().lock().write_all(line.as_bytes());
        return;
    };
    assert!(
        lf(&theirs) == lf(VECTORS),
        "DevReady's repo vectors changed: copy {} over tests/fixtures/devready-repo-vectors.json \
         and update VECTORS_SHA256",
        file.display()
    );
}

#[test]
fn every_key_vector_holds() {
    for case in vectors().keys {
        assert_eq!(key_from_url(&case.url), case.key, "{:?}", case.url);
    }
}

#[test]
fn every_name_vector_holds() {
    for case in vectors().names {
        assert_eq!(file_name(&case.key), case.name, "{:?}", case.key);
    }
}

#[test]
fn every_entry_vector_holds() {
    for case in vectors().entries {
        let parsed = parse_entry(&case.entry, PolicyClass::Build);
        assert_eq!(parsed.is_ok(), case.valid, "{:?}: {parsed:?}", case.entry);
    }
}

#[test]
fn a_path_key_is_the_lower_case_root_with_forward_slashes() {
    assert_eq!(path_key("C:\\Src\\Repo\\"), "path:c:/src/repo");
    assert_eq!(path_key("C:/Src/Repo"), "path:c:/src/repo");
}

#[test]
fn the_folder_is_the_variable_or_the_home_one() {
    let home = Some(PathBuf::from("h"));
    assert_eq!(
        folder(Some(OsString::from("x")), home.clone()),
        Some(PathBuf::from("x"))
    );
    assert_eq!(
        folder(Some(OsString::new()), home.clone()),
        Some(Path::new("h").join(".devready").join("repos"))
    );
    assert_eq!(
        folder(None, home),
        Some(Path::new("h").join(".devready").join("repos"))
    );
    assert_eq!(folder(None, None), None);
}

fn write_repo_file(fixture: &Fixture, name: &str, text: &str) -> PathBuf {
    let dir = fixture.repos();
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap_or_else(|e| panic!("{e}"));
    path
}

#[test]
fn the_lookup_reads_the_file_of_the_origin_s_key() {
    let fixture = Fixture::greeter(false);
    let none = lookup(fixture.path(), &fixture.env());
    assert_eq!(
        none.source(),
        &RepoSource::Missing {
            why: "no repo file".to_owned()
        }
    );
    fixture.git(&[
        "remote",
        "add",
        "origin",
        "https://token@github.com/Renseck/Greeter.git",
    ]);
    let key = "github.com/renseck/greeter";
    let text =
        format!(r#"{{ "schema": 1, "key": "{key}", "classes": {{ "make test": "build" }} }}"#);
    let path = write_repo_file(&fixture, "github.com_renseck_greeter.json", &text);
    let found = lookup(fixture.path(), &fixture.env());
    assert_eq!(
        found.source(),
        &RepoSource::Found {
            key: key.to_owned(),
            path: path.display().to_string(),
            entries: 1,
        }
    );
    std::fs::write(&path, "{").unwrap_or_else(|e| panic!("{e}"));
    let invalid = lookup(fixture.path(), &fixture.env());
    let why = invalid.source().to_string();
    assert!(
        why.starts_with(&format!(
            "none (invalid: {}: not a repo file",
            path.display()
        )),
        "{why}"
    );
}

#[test]
fn without_an_origin_the_key_is_the_main_work_tree_s_path() {
    let fixture = Fixture::greeter(false);
    let top = fixture.git(&["rev-parse", "--path-format=absolute", "--show-toplevel"]);
    let key = path_key(top.trim());
    let text = format!(r#"{{ "schema": 1, "key": "{key}" }}"#);
    write_repo_file(&fixture, &file_name(&key), &text);
    let found = lookup(fixture.path(), &fixture.env());
    assert!(
        matches!(found.source(), RepoSource::Found { key: k, .. } if *k == key),
        "{}",
        found.source()
    );
    let sub = fixture.path().join("src");
    let from_sub = lookup(&sub, &fixture.env());
    assert!(matches!(from_sub.source(), RepoSource::Found { .. }));
}

#[test]
fn outside_a_repository_git_fails() {
    let fixture = Fixture::greeter(false);
    let outside = fixture.outside();
    let found = lookup(&outside, &fixture.env());
    assert!(
        found.source().to_string().starts_with("none (git failed: "),
        "{}",
        found.source()
    );
}
```

File `tests/fixtures/devready-repo-vectors.json` (full contents):

```json
{
  "version": 1,
  "keys": [
    {"url": "https://Contoso@dev.azure.com/Contoso/Platform%20Team/_git/Infra-Core", "key": "dev.azure.com/contoso/platform team/infra-core"},
    {"url": "git@ssh.dev.azure.com:v3/Contoso/Platform%20Team/Infra-Core", "key": "dev.azure.com/contoso/platform team/infra-core"},
    {"url": "ssh://git@ssh.dev.azure.com:22/v3/Contoso/Platform%20Team/Infra-Core", "key": "dev.azure.com/contoso/platform team/infra-core"},
    {"url": "https://contoso.visualstudio.com/DefaultCollection/Platform%20Team/_git/Infra-Core", "key": "dev.azure.com/contoso/platform team/infra-core"},
    {"url": "https://contoso.visualstudio.com/Platform%20Team/_git/Infra-Core/", "key": "dev.azure.com/contoso/platform team/infra-core"},
    {"url": "Contoso@vs-ssh.visualstudio.com:v3/Contoso/Platform%20Team/Infra-Core", "key": "dev.azure.com/contoso/platform team/infra-core"},
    {"url": "https://dev.azure.com/Contoso/_git/Infra-Core", "key": "dev.azure.com/contoso/infra-core/infra-core"},
    {"url": "https://contoso.visualstudio.com/DefaultCollection/_git/Infra-Core", "key": "dev.azure.com/contoso/defaultcollection/infra-core"},
    {"url": "https://contoso.visualstudio.com/_git/Infra-Core", "key": "dev.azure.com/contoso/infra-core/infra-core"},
    {"url": "https://github.com/Renseck/DevReady.git", "key": "github.com/renseck/devready"},
    {"url": "git@github.com:Renseck/DevReady.git", "key": "github.com/renseck/devready"},
    {"url": "https://user:ghp_secret123@github.com/Renseck/DevReady/", "key": "github.com/renseck/devready"},
    {"url": "ssh://git@github.com:2222/Renseck/DevReady.git/", "key": "github.com/renseck/devready"},
    {"url": "HTTPS://GitHub.com/Renseck/DevReady", "key": "github.com/renseck/devready"},
    {"url": "https://github.com//Renseck//DevReady.git", "key": "github.com/renseck/devready"},
    {"url": "https://gitlab.example.com:8443/Group/Sub/Project.git", "key": "gitlab.example.com/group/sub/project"},
    {"url": "git@gitlab.example.com:Group/Sub/Project.git", "key": "gitlab.example.com/group/sub/project"},
    {"url": "gitlab.example.com:Group/Sub@Project.git", "key": "gitlab.example.com/group/sub@project"},
    {"url": "https://example.com/a%2Fb/c%ZZ.git", "key": "example.com/a/b/c%zz"},
    {"url": "C:\\src\\repo", "key": null},
    {"url": "c:/src/repo", "key": null},
    {"url": "\\\\server\\share\\repo.git", "key": null},
    {"url": "/srv/git/repo.git", "key": null},
    {"url": "file:///C:/src/repo", "key": null},
    {"url": "../repo", "key": null},
    {"url": "./repo", "key": null},
    {"url": "", "key": null},
    {"url": "not-a-remote", "key": null}
  ],
  "names": [
    {"key": "dev.azure.com/contoso/platform team/infra-core", "name": "dev.azure.com_contoso_platform_team_infra-core.json"},
    {"key": "github.com/renseck/devready", "name": "github.com_renseck_devready.json"},
    {"key": "github.com/renseck/rens-claude-marketplace", "name": "github.com_renseck_rens-claude-marketplace.json"},
    {"key": "github.com/renseck/planrun", "name": "github.com_renseck_planrun.json"},
    {"key": "gitlab.example.com/group/sub/project", "name": "gitlab.example.com_group_sub_project.json"},
    {"key": "path:c:/src/repo", "name": "path_6ae392a93649f207.json"},
    {"key": "path:c:/users/rens_/documents/github/devready", "name": "path_890617ffd7ee800e.json"},
    {"key": "example.com/a_b+c~d", "name": "example.com_a_b_c_d.json"}
  ],
  "entries": [
    {"entry": "pwsh -NoProfile -File test/guards/Test-Guards.ps1", "valid": true},
    {"entry": "powershell -NoProfile -File test/guards/Test-Guards.ps1", "valid": true},
    {"entry": "pwsh.exe -noprofile -file dev\\Build-ClaudePlugin.ps1 -Check", "valid": true},
    {"entry": "pwsh -NoProfile -File test/guards/Test-Guards.ps1 -Filter '03-*'", "valid": true},
    {"entry": "pwsh -NoProfile -File claude-kit/tools/Invoke-Kit.ps1 audit -Project . -Run", "valid": true},
    {"entry": "make test", "valid": true},
    {"entry": "just build:release", "valid": true},
    {"entry": "mytool --out=dist/a+b ~x %y", "valid": true},
    {"entry": "", "valid": false, "why": "empty"},
    {"entry": " make test", "valid": false, "why": "leading space"},
    {"entry": "make test ", "valid": false, "why": "trailing space"},
    {"entry": "make  test", "valid": false, "why": "two spaces"},
    {"entry": "pwsh -nop -File x.ps1", "valid": false, "why": "abbreviated parameter"},
    {"entry": "pwsh -File x.ps1 -NoProfile", "valid": false, "why": "order"},
    {"entry": "pwsh -NoProfile -Command x", "valid": false, "why": "-Command"},
    {"entry": "pwsh -NoProfile -c x", "valid": false, "why": "-c"},
    {"entry": "pwsh -NoProfile -EncodedCommand eA==", "valid": false, "why": "-EncodedCommand"},
    {"entry": "pwsh -NoProfile -File", "valid": false, "why": "no path"},
    {"entry": "pwsh -NoProfile -File -x.ps1", "valid": false, "why": "the path is a parameter"},
    {"entry": "pwsh x.ps1", "valid": false, "why": "no -NoProfile -File"},
    {"entry": "pwsh -NoProfile -File ../x.ps1", "valid": false, "why": "leaves the repository"},
    {"entry": "pwsh -NoProfile -File test/../../x.ps1", "valid": false, "why": "leaves the repository"},
    {"entry": "pwsh -NoProfile -File C:/x.ps1", "valid": false, "why": "absolute"},
    {"entry": "pwsh -NoProfile -File /x.ps1", "valid": false, "why": "absolute"},
    {"entry": "pwsh -NoProfile -File \\x.ps1", "valid": false, "why": "absolute"},
    {"entry": "pwsh -NoProfile -File ~/x.ps1", "valid": false, "why": "home"},
    {"entry": "pwsh -NoProfile -File $runner", "valid": false, "why": "variable"},
    {"entry": "./build.ps1", "valid": false, "why": "path-qualified head"},
    {"entry": "C:\\tools\\make.exe test", "valid": false, "why": "path-qualified head"},
    {"entry": "'make' test", "valid": false, "why": "quoted head"},
    {"entry": "-x", "valid": false, "why": "the head is a parameter"},
    {"entry": "make a,b", "valid": false, "why": "comma"},
    {"entry": "make 'it's'", "valid": false, "why": "quote inside quotes"},
    {"entry": "git push; rm x", "valid": false, "why": "semicolon"},
    {"entry": "make \"x\"", "valid": false, "why": "double quote"},
    {"entry": "make (x)", "valid": false, "why": "parenthesis"},
    {"entry": "make @args", "valid": false, "why": "splat"},
    {"entry": "make x|y", "valid": false, "why": "pipe"},
    {"entry": "make x>y", "valid": false, "why": "redirection"},
    {"entry": "make `x", "valid": false, "why": "backtick"},
    {"entry": "make x&y", "valid": false, "why": "ampersand"},
    {"entry": "make 'x", "valid": false, "why": "unterminated quote"},
    {"entry": "pwsh -NoProfile -File 'scripts/build all.ps1'", "valid": false, "why": "a space inside quotes"}
  ]
}
```

File `tests/support/fixture.rs` (full contents):

```rust
//! A temporary copy of `tests/fixtures/greeter` as a git repository of its own, for the tests of
//! planrun-exec and planrun-cli (included with `#[path]`; D2 keeps the workspace at four
//! crates). Never inside this repository: the copy lives under the OS temp directory, and every
//! git call gets an environment that keeps the user's configuration out (no system config, an
//! empty global config, a ceiling above the copy), a cache directory of its own for the shells
//! (`XDG_CACHE_HOME`), the synthetic DevReady effects file (`PLANRUN_DEVREADY_EFFECTS`,
//! D100), so no test reads the machine's DevReady module, and a repo-file folder of its own
//! (`DEVREADY_REPOS_DIR`, D101, missing until a test writes it), so no test reads Rens' repo
//! files.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// The synthetic DevReady effects file every fixture's planrun reads (D100), as the path the
/// output shows.
pub fn devready_effects() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/devready-effects.json")
}

/// A fixture copy: `<temp>/planrun-test-<pid>-<nanos>-<n>/repo`, with the empty global config
/// next to it. Removed on drop.
pub struct Fixture {
    base: PathBuf,
    repo: PathBuf,
}

impl Fixture {
    /// The greeter fixture, committed once, with `core.autocrlf` set as given. With `true`, the
    /// working tree is checked out again so that its text files have CRLF line endings.
    pub fn greeter(autocrlf: bool) -> Fixture {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let base =
            std::env::temp_dir().join(format!("planrun-test-{}-{nanos}-{n}", std::process::id()));
        let repo = base.join("repo");
        std::fs::create_dir_all(&repo).unwrap_or_else(|e| panic!("{}: {e}", repo.display()));
        std::fs::write(base.join("gitconfig"), "").unwrap_or_else(|e| panic!("{e}"));
        let fixture = Fixture { base, repo };
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/greeter");
        copy_dir(&source, &fixture.repo);
        fixture.git(&["init", "-q", "-b", "main"]);
        let top = fixture.git(&["rev-parse", "--show-toplevel"]);
        assert_eq!(
            canonical(Path::new(top.trim())),
            canonical(&fixture.repo),
            "git init did not make the copy a repository of its own"
        );
        fixture.git(&[
            "config",
            "core.autocrlf",
            if autocrlf { "true" } else { "false" },
        ]);
        // No background `git maintenance run --auto` after a commit (detached since git 2.47):
        // its `.git/objects/maintenance.lock` would show in `snapshot`. `gc.auto` for older git.
        fixture.git(&["config", "maintenance.auto", "false"]);
        fixture.git(&["config", "gc.auto", "0"]);
        fixture.git(&["add", "-A"]);
        fixture.git(&["commit", "-q", "-m", "fixture"]);
        if autocrlf {
            fixture.checkout_again();
        }
        fixture
    }

    /// The repository root.
    pub fn path(&self) -> &Path {
        &self.repo
    }

    /// A directory next to the copy, outside the repository (removed with it): where a test's
    /// links point.
    pub fn outside(&self) -> PathBuf {
        let dir = self.base.join("outside");
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
        dir
    }

    /// The fixture's folder of repo files (`DEVREADY_REPOS_DIR`, D101); missing until a test
    /// creates it.
    pub fn repos(&self) -> PathBuf {
        self.base.join("repos")
    }

    /// The environment every git call of a test gets.
    pub fn env(&self) -> Vec<(OsString, OsString)> {
        let var = |k: &str, v: &str| (OsString::from(k), OsString::from(v));
        vec![
            var("GIT_CONFIG_NOSYSTEM", "1"),
            (
                OsString::from("GIT_CONFIG_GLOBAL"),
                self.base.join("gitconfig").into_os_string(),
            ),
            (
                OsString::from("GIT_CEILING_DIRECTORIES"),
                self.base.clone().into_os_string(),
            ),
            // pwsh's startup profile on Unix: shared, concurrent sessions corrupt it.
            (
                OsString::from("XDG_CACHE_HOME"),
                self.base.join("cache").into_os_string(),
            ),
            (
                OsString::from("PLANRUN_DEVREADY_EFFECTS"),
                devready_effects().into_os_string(),
            ),
            (
                OsString::from("DEVREADY_REPOS_DIR"),
                self.repos().into_os_string(),
            ),
            var("GIT_AUTHOR_NAME", "planrun test"),
            var("GIT_AUTHOR_EMAIL", "test@planrun.invalid"),
            var("GIT_COMMITTER_NAME", "planrun test"),
            var("GIT_COMMITTER_EMAIL", "test@planrun.invalid"),
        ]
    }

    /// Runs git in the copy with [`Fixture::env`]; panics when it fails. Returns stdout.
    pub fn git(&self, args: &[&str]) -> String {
        let out = Command::new("git")
            .args(args)
            .current_dir(&self.repo)
            .envs(self.env())
            .output()
            .unwrap_or_else(|e| panic!("git {args:?}: {e}"));
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    /// Writes `bytes` to `rel` (forward slashes) in the copy, creating directories.
    pub fn write(&self, rel: &str, bytes: &[u8]) {
        let path = self.repo.join(rel);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).unwrap_or_else(|e| panic!("{e}"));
        }
        std::fs::write(&path, bytes).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    }

    /// The bytes of `rel`, or `None` when it does not exist.
    pub fn read(&self, rel: &str) -> Option<Vec<u8>> {
        std::fs::read(self.repo.join(rel)).ok()
    }

    /// Every file under the copy, `.git` included: relative path → contents.
    pub fn snapshot(&self) -> BTreeMap<String, Vec<u8>> {
        let mut files = BTreeMap::new();
        collect(&self.repo, &self.repo, &mut files);
        files
    }

    /// `git status --porcelain` without refreshing the index.
    pub fn status(&self) -> String {
        self.git(&["--no-optional-locks", "status", "--porcelain"])
    }

    /// Deletes the tracked files and checks them out again, so that `core.autocrlf` applies.
    fn checkout_again(&self) {
        let listed = self.git(&["ls-files", "-z"]);
        for file in listed.split('\0').filter(|f| !f.is_empty()) {
            let path = self.repo.join(file);
            std::fs::remove_file(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        }
        self.git(&["checkout", "--", "."]);
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        clear_read_only(&self.base);
        if let Err(e) = std::fs::remove_dir_all(&self.base) {
            eprintln!(
                "could not remove the fixture copy {}: {e}",
                self.base.display()
            );
        }
    }
}

/// The path canonicalized, or as given when that fails.
pub fn canonical(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

/// Copies the fixture as git stores it: its files are text with LF line endings in this
/// repository, so CRLF from a checkout with `core.autocrlf=true` is turned back into LF, and the
/// copy's blob ids are the ones the plans name (`aa80cf1`). A `target/` from building the
/// fixture is skipped.
fn copy_dir(from: &Path, to: &Path) {
    let entries = std::fs::read_dir(from).unwrap_or_else(|e| panic!("{}: {e}", from.display()));
    for entry in entries {
        let entry = entry.unwrap_or_else(|e| panic!("{e}"));
        let target = to.join(entry.file_name());
        let kind = entry.file_type().unwrap_or_else(|e| panic!("{e}"));
        if kind.is_dir() && entry.file_name() == "target" {
            continue;
        }
        if kind.is_dir() {
            std::fs::create_dir_all(&target).unwrap_or_else(|e| panic!("{e}"));
            copy_dir(&entry.path(), &target);
            continue;
        }
        let bytes = std::fs::read(entry.path()).unwrap_or_else(|e| panic!("{e}"));
        let text = String::from_utf8(bytes).unwrap_or_else(|e| panic!("the fixture is text: {e}"));
        std::fs::write(&target, text.replace("\r\n", "\n")).unwrap_or_else(|e| panic!("{e}"));
    }
}

fn collect(root: &Path, dir: &Path, files: &mut BTreeMap<String, Vec<u8>>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(root, &path, files);
            continue;
        }
        let rel = path.strip_prefix(root).unwrap_or(&path);
        let key = rel.to_string_lossy().replace('\\', "/");
        files.insert(key, std::fs::read(&path).unwrap_or_default());
    }
}

/// git writes its object files read-only; Windows refuses to delete those.
fn clear_read_only(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            clear_read_only(&path);
            continue;
        }
        let Ok(meta) = std::fs::metadata(&path) else {
            continue;
        };
        let mut permissions = meta.permissions();
        if permissions.readonly() {
            #[allow(clippy::permissions_set_readonly_false)]
            permissions.set_readonly(false);
            let _ = std::fs::set_permissions(&path, permissions);
        }
    }
}
```

**Step 2 — verify**

Targeted: the lookup and the vectors, with `PLANRUN_DEVREADY_CLONE` at a folder that does not exist, so the drift test must print its `SKIPPED:` line (spec §7: it never passes silently):

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; $env:PLANRUN_DEVREADY_CLONE = 'C:\no-devready-clone'; cargo test -p planrun-exec --lib repo_file; $code = $LASTEXITCODE; Remove-Item Env:PLANRUN_DEVREADY_CLONE; exit $code
```

Expected (exit code 0; summary lines):

```text
SKIPPED: no C:\no-devready-clone\docs/design/repo-vectors.json; repo vectors not compared
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 88 filtered out; finished in …s
```

Gate:

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; cargo fmt --check; if ($LASTEXITCODE -eq 0) { cargo clippy --all-targets -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo clippy -p planrun-cli --all-targets --features e2e -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo test }; if ($LASTEXITCODE -eq 0) { cargo test -p planrun-cli --features e2e --test run }; $gate = $LASTEXITCODE; "gate exit code: $gate"
```

Expected (exit code 0; summary lines):

```text
gate exit code: 0
```

**Step 3 — commit**

Only the task's paths are staged, only when the gate's exit code above was 0, and only when every staged file is the verified one. `git status --porcelain` prints nothing after it:

```powershell
if ($gate -ne 0) { "the gate failed (exit code $gate): fix the task before committing"; exit 1 }
git add -A -- Cargo.lock crates/planrun-exec/Cargo.toml crates/planrun-exec/src/lib.rs crates/planrun-exec/src/repo_file.rs crates/planrun-exec/src/repo_file_tests.rs tests/fixtures/devready-repo-vectors.json tests/support/fixture.rs
$verified = [ordered]@{
    'Cargo.lock' = 'ea880dcfec600aac0688a4a8e08bb4c01bddbdf7'
    'crates/planrun-exec/Cargo.toml' = 'fd862f401665910b2a954fa4c5349f9725c1af57'
    'crates/planrun-exec/src/lib.rs' = 'c7c2f6df050f76864c63b6a462be5d787925bde4'
    'crates/planrun-exec/src/repo_file.rs' = 'e84e1a3b236a8db0948b0e5ac30a4197d226cfc7'
    'crates/planrun-exec/src/repo_file_tests.rs' = 'f929322278f7585f2a58a7186c505a732506a81d'
    'tests/fixtures/devready-repo-vectors.json' = '0ce5f80bc539a8f06c2e54996ab312ab057dc0a3'
    'tests/support/fixture.rs' = 'e11a91c6806e71bf1fcf427dc85de832cba1885c'
}
$differ = @($verified.Keys | Where-Object { (git rev-parse ":$_") -ne $verified[$_] })
if ($differ.Count -ne 0) { "staged files differ from the verified tree: $($differ -join ', ')"; exit 1 }
git commit -q -m "P11-T2: the repo file's key, name, folder and lookup; the vendored vectors"
if ($LASTEXITCODE -ne 0) { exit 1 }
"committed P11-T2"
git status --porcelain
```

Expected (exit code 0; summary lines):

```text
committed P11-T2
```

### P11-T3: The runner, the journal and the CLI use the repo classes

**Goal:** Spec §4 (location) and §6. `RunConfig.repo` carries the classes; the runner classifies each block with them only while that shell's session is at the repository root (`Runner::classifier_for`), and the journal's `run` record keeps the source (`repo`, boxed) and an `action-start` the entries that lowered its class. The dry run, `run` and `resume` print `Repo classes: …` after the DevReady line and a note per inert entry; the dry run marks `would ask (Build; repo file)`; `resume` says when the source changed. Tests: the journal's optional fields, a runner run where the same line is Build at the root and a typed yes after `Set-Location src`, and a CLI dry run of a superpowers plan with five declared lines and five near-misses (new snapshot `dry_run_repo_classes`). The two dry-run snapshots gain the line `Repo classes: none (no repo file)`. The TUI's worker passes no repo classes yet.

**Files**

- Modify `crates/planrun-cli/src/dry_run.rs`
- Modify `crates/planrun-cli/src/main.rs`
- Modify `crates/planrun-cli/src/run.rs`
- Modify `crates/planrun-cli/tests/dry_run.rs`
- Modify `crates/planrun-cli/tests/snapshots/dry_run__dry_run_assay_style.snap`
- Modify `crates/planrun-cli/tests/snapshots/dry_run__dry_run_create_exists.snap`
- Create `crates/planrun-cli/tests/snapshots/dry_run__dry_run_repo_classes.snap`
- Modify `crates/planrun-exec/src/journal.rs`
- Modify `crates/planrun-exec/src/journal_tests.rs`
- Modify `crates/planrun-exec/src/policy/mod.rs`
- Modify `crates/planrun-exec/src/policy/repo.rs`
- Modify `crates/planrun-exec/src/policy/repo_tests.rs`
- Modify `crates/planrun-exec/src/runner/mod.rs`
- Modify `crates/planrun-exec/src/runner/resume.rs`
- Modify `crates/planrun-exec/src/runner/script.rs`
- Modify `crates/planrun-exec/src/runner/task.rs`
- Modify `crates/planrun-exec/tests/resume.rs`
- Modify `crates/planrun-exec/tests/runner.rs`
- Modify `crates/planrun-tui/src/worker.rs`

Over 300 lines, so they come as exact diffs: `crates/planrun-cli/src/main.rs`, `crates/planrun-cli/src/run.rs`, `crates/planrun-cli/tests/dry_run.rs`, `crates/planrun-exec/src/journal.rs`, `crates/planrun-exec/src/policy/repo.rs`, `crates/planrun-exec/src/runner/mod.rs`, `crates/planrun-exec/src/runner/resume.rs`, `crates/planrun-exec/src/runner/script.rs`, `crates/planrun-exec/src/runner/task.rs`, `crates/planrun-exec/tests/resume.rs`, `crates/planrun-exec/tests/runner.rs`.

**Step 1 — write the files**

File `crates/planrun-cli/src/dry_run.rs` (full contents):

```rust
//! `planrun run --dry-run` (docs/architecture.md §7, decision D55): one line per action with its
//! outcome, a summary, then every finding with its source context. A script or commit shows its
//! class and what the default policy would do with it (D68, D69), with DevReady's classes from
//! the installed module (D100).

use planrun_exec::devready::has_pwsh_script;
use planrun_exec::finding::{Finding, Severity as ExecSeverity};
use planrun_exec::policy::{Decision, DefaultClassifier, Policy, PolicyClass, Skip};
use planrun_exec::preflight::{DryRun, Outcome};
use planrun_model::{ActionKind, Plan, Task};
use planrun_parse::{Diagnostic, Severity};

use crate::render;

/// Counts for the summary line.
#[derive(Default)]
struct Counts {
    ok: usize,
    ask: usize,
    failed: usize,
    depends: usize,
    not_run: usize,
    not_checked: usize,
    waits: usize,
}

/// The report of `run`, rendered into `out`; scripts are classified by `classifier`.
pub fn report(plan: &Plan, run: &DryRun, classifier: &DefaultClassifier, out: &mut String) {
    let name = plan.source.name.to_string();
    out.push_str(&format!(
        "dry run of {name} ({}, {} tasks): nothing is written, no script runs\n",
        plan.format.0,
        plan.tasks.len()
    ));
    out.push_str(
        "after the first script, commit or Manual step, each result assumes it changed no files\n",
    );
    if has_pwsh_script(plan) {
        out.push_str(&format!(
            "DevReady classes: {}\n",
            classifier.devready().source()
        ));
        out.push_str(&format!("Repo classes: {}\n", classifier.repo().source()));
        for entry in classifier.inert() {
            out.push_str(&format!("note: {}\n", entry.ignored()));
        }
    }
    for path in &run.attribute_writes {
        out.push_str(&format!(
            "note: the plan writes `{path}`; the dry run reads attributes from the disk as they are\n"
        ));
    }
    let mut counts = Counts::default();
    for task in &run.tasks {
        let t = &plan.tasks[task.task];
        out.push_str(&format!("\n{}  {}\n", t.id, plan.text(&t.title)));
        if !task.manifest.is_empty() {
            let errors = task.manifest.iter().filter(|f| f.is_error()).count();
            let warnings = task.manifest.len() - errors;
            out.push_str(&format!(
                "  the task's files: {errors} error(s), {warnings} warning(s)\n"
            ));
        }
        for a in &task.actions {
            if let Some(line) = action_line(plan, t, a, classifier, &mut counts) {
                out.push_str(&line);
            }
        }
    }
    out.push_str(&format!(
        "\nsummary: {} ok, {} would ask, {} failed, {} depend on a step that did not run; \
         {} scripts and commits not run, {} generated files not checked, {} manual\n",
        counts.ok,
        counts.ask,
        counts.failed,
        counts.depends,
        counts.not_run,
        counts.not_checked,
        counts.waits
    ));
    let findings: Vec<Diagnostic> = run.findings().map(diagnostic).collect();
    if !findings.is_empty() {
        out.push('\n');
        render::diagnostics(&name, plan.source.text(), &findings, out);
    }
}

/// One table line; `None` for a Note.
fn action_line(
    plan: &Plan,
    task: &Task,
    a: &planrun_exec::preflight::ActionReport,
    classifier: &DefaultClassifier,
    counts: &mut Counts,
) -> Option<String> {
    let (what, path) = describe(&a.action.kind);
    let outcome = match &a.outcome {
        Outcome::Shown => return None,
        Outcome::Ok(detail) => {
            counts.ok += 1;
            format!("{detail}: ok")
        }
        Outcome::WouldAsk(detail) => {
            counts.ask += 1;
            format!("{detail}: would ask (not in the task's files, D50)")
        }
        Outcome::Failed(f) => {
            counts.failed += 1;
            format!("FAILED {}", f.code)
        }
        Outcome::Depends(f) => {
            counts.depends += 1;
            format!("unverified {} (depends on a step that did not run)", f.code)
        }
        Outcome::NotRun => {
            counts.not_run += 1;
            let decision = Policy::default().decide(task, &a.action, &plan.source, classifier);
            let repo = lowered(plan, &a.action.kind, classifier);
            format!("not run; {}", decided(decision, repo))
        }
        Outcome::NotChecked => {
            counts.not_checked += 1;
            "not checked (its script did not run)".to_owned()
        }
        Outcome::Waits => {
            counts.waits += 1;
            "waits for you".to_owned()
        }
    };
    let line = plan.source.line_col(a.action.span.start).line;
    Some(format!(
        "  L{line:<5} {what:<9} {path:<24} {outcome}\n",
        path = path.unwrap_or_default()
    ))
}

/// Whether a repo-file entry lowered a script's or commit's class (D101).
fn lowered(plan: &Plan, kind: &ActionKind, classifier: &DefaultClassifier) -> bool {
    let (ActionKind::RunScript(s) | ActionKind::Commit(s)) = kind else {
        return false;
    };
    let found = classifier.explain(s.shell, plan.source.resolve(&s.body));
    found.class != PolicyClass::Destructive && !found.repo.is_empty()
}

/// What the default policy (no `--auto`) would do with a script or commit; `repo` when a
/// repo-file entry lowered its class (D101).
fn decided(decision: Decision, repo: bool) -> String {
    match decision {
        Decision::Ask(class) if repo => format!("would ask ({class:?}; repo file)"),
        Decision::Ask(class) => format!("would ask ({class:?})"),
        Decision::TypedYes => "typed yes (Destructive)".to_owned(),
        Decision::Skip(Skip::ExpectedFailure) => "skipped: expected failure".to_owned(),
        other => format!("{other:?}"),
    }
}

fn describe(kind: &ActionKind) -> (&'static str, Option<String>) {
    match kind {
        ActionKind::WriteFile { path, .. } => ("write", Some(path.to_string())),
        ActionKind::ApplyPatch { path, .. } => ("patch", Some(path.to_string())),
        ActionKind::ReplaceExact { path, .. } => ("replace", Some(path.to_string())),
        ActionKind::Delete { path, .. } => ("delete", Some(path.to_string())),
        ActionKind::Generated { path } => ("generated", Some(path.to_string())),
        ActionKind::RunScript(_) => ("script", None),
        ActionKind::Commit(_) => ("commit", None),
        ActionKind::Manual { .. } => ("manual", None),
        ActionKind::Note { .. } => ("note", None),
    }
}

/// A finding as a diagnostic, so it renders like the parser's.
fn diagnostic(f: &Finding) -> Diagnostic {
    Diagnostic {
        severity: match f.severity {
            ExecSeverity::Error => Severity::Error,
            ExecSeverity::Warning => Severity::Warning,
        },
        code: f.code,
        span: f.span,
        message: f.message.clone(),
        related: Vec::new(),
    }
}
```

File `crates/planrun-cli/src/main.rs` (exact diff; save the block as `$env:TEMP\p11-t3-crates-planrun-cli-src-main-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-cli/src/main.rs b/crates/planrun-cli/src/main.rs
index 3f4fb5b..c752ce7 100644
--- a/crates/planrun-cli/src/main.rs
+++ b/crates/planrun-cli/src/main.rs
@@ -16,12 +16,12 @@ use std::path::{Path, PathBuf};
 use std::process::ExitCode;
 
 use clap::{Parser, Subcommand};
-use planrun_exec::devready;
 use planrun_exec::discover::{self, Discovery};
 use planrun_exec::policy::DefaultClassifier;
 use planrun_exec::preflight;
 use planrun_exec::shell::SessionConfig;
 use planrun_exec::workspace::Workspace;
+use planrun_exec::{devready, repo_file};
 use planrun_parse::{Diagnostics, Parsed, Registry, parse_plan, source};
 
 use crate::view::{Detail, Viewer};
@@ -432,7 +432,10 @@ fn run_dry(path: &Path, format: Option<&str>, out: &mut String) -> u8 {
         timeout: None,
         temp: std::env::temp_dir(),
     };
-    let classifier = DefaultClassifier::new(devready::for_plan(plan, &session));
+    let classifier = DefaultClassifier::with_repo(
+        devready::for_plan(plan, &session),
+        repo_file::for_plan(plan, &session),
+    );
     dry_run::report(plan, &report, &classifier, out);
     if report.has_errors() {
         let errors = report.findings().filter(|f| f.is_error()).count();
```

File `crates/planrun-cli/src/run.rs` (exact diff; save the block as `$env:TEMP\p11-t3-crates-planrun-cli-src-run-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-cli/src/run.rs b/crates/planrun-cli/src/run.rs
index bb28c40..1a6da22 100644
--- a/crates/planrun-cli/src/run.rs
+++ b/crates/planrun-cli/src/run.rs
@@ -4,14 +4,14 @@
 use std::path::{Path, PathBuf};
 use std::sync::Arc;
 
-use planrun_exec::devready;
 use planrun_exec::journal::{self, End, Journal, Line, Record};
 use planrun_exec::lock::{self, LockError};
-use planrun_exec::policy::{DevReadyEffects, Policy, PolicyClass};
+use planrun_exec::policy::{DefaultClassifier, DevReadyEffects, Policy, PolicyClass, RepoClasses};
 use planrun_exec::runner::resume::{Analysis, analyse};
 use planrun_exec::runner::{Finished, RunConfig, Runner};
 use planrun_exec::shell::{SessionConfig, install_interrupt_handler};
 use planrun_exec::workspace::Workspace;
+use planrun_exec::{devready, repo_file};
 use planrun_model::Plan;
 
 use crate::ui::LineUi;
@@ -156,6 +156,24 @@ fn devready_for(plan: &Plan, session: &SessionConfig) -> Arc<DevReadyEffects> {
     found
 }
 
+/// The repo file's classes for `plan` (D101); their source, and every entry that never matches,
+/// are printed when the plan has a pwsh script.
+fn repo_for(
+    plan: &Plan,
+    session: &SessionConfig,
+    devready: &Arc<DevReadyEffects>,
+) -> Arc<RepoClasses> {
+    let found = repo_file::for_plan(plan, session);
+    if devready::has_pwsh_script(plan) {
+        println!("planrun: Repo classes: {}", found.source());
+        let classifier = DefaultClassifier::with_repo(devready.clone(), found.clone());
+        for entry in classifier.inert() {
+            println!("planrun: {}", entry.ignored());
+        }
+    }
+    found
+}
+
 fn open_journal(ctx: &Context, out: &mut String) -> Result<Journal, u8> {
     let mut journal = Journal::open(&ctx.journal).map_err(|e| {
         out.push_str(&format!("planrun: {}: {e}\n", ctx.journal.display()));
@@ -249,6 +267,7 @@ pub fn run(plan_file: &Path, plan: &Plan, opts: &Options, out: &mut String) -> u
     install_interrupt_handler();
     let session = session(&ctx);
     let devready = devready_for(plan, &session);
+    let repo = repo_for(plan, &session, &devready);
     let mut ui = LineUi::new(plan, ctx.ws.root().to_path_buf());
     let config = RunConfig {
         plan_path: ctx.plan_path.clone(),
@@ -257,6 +276,7 @@ pub fn run(plan_file: &Path, plan: &Plan, opts: &Options, out: &mut String) -> u
         to,
         session,
         devready,
+        repo,
     };
     let result = Runner::new(plan, &ctx.ws, &mut journal, &mut ui, config).run();
     finished(&name, result, out)
@@ -316,6 +336,16 @@ pub fn resume(plan_file: &Path, plan: &Plan, opts: &Options, out: &mut String) -
             devready.source()
         );
     }
+    let repo = repo_for(plan, &session, &devready);
+    if let Some(recorded) = &analysis.run.repo
+        && recorded != repo.source()
+        && devready::has_pwsh_script(plan)
+    {
+        println!(
+            "planrun: Repo classes changed since the run started: {recorded} → {}",
+            repo.source()
+        );
+    }
     let mut ui = LineUi::new(plan, ctx.ws.root().to_path_buf());
     let config = RunConfig {
         plan_path: ctx.plan_path.clone(),
@@ -324,6 +354,7 @@ pub fn resume(plan_file: &Path, plan: &Plan, opts: &Options, out: &mut String) -
         to,
         session,
         devready,
+        repo,
     };
     let result = Runner::new(plan, &ctx.ws, &mut journal, &mut ui, config).resume(&analysis);
     finished(&name, result, out)
```

File `crates/planrun-cli/tests/dry_run.rs` (exact diff; save the block as `$env:TEMP\p11-t3-crates-planrun-cli-tests-dry_run-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-cli/tests/dry_run.rs b/crates/planrun-cli/tests/dry_run.rs
index 3c001f4..700c285 100644
--- a/crates/planrun-cli/tests/dry_run.rs
+++ b/crates/planrun-cli/tests/dry_run.rs
@@ -65,6 +65,123 @@ fn the_dry_run_of_the_assay_plan_passes() {
     insta::assert_snapshot!("dry_run_assay_style", out);
 }
 
+/// D101: a superpowers plan whose Run lines are repo-file entries and their near-misses.
+const REPO_PLAN: &str = r#"# Repo classes Implementation Plan
+
+**Goal:** the dry run shows which lines the repo file classes.
+
+---
+
+### Task 1: Declared lines and near-misses
+
+- [ ] **Step 1: The declared suite**
+
+Run: `pwsh -NoProfile -File test/Test-All.ps1`
+Expected: passes
+
+- [ ] **Step 2: The declared suite under Windows PowerShell**
+
+Run: `powershell -NoProfile -File test/Test-All.ps1`
+Expected: passes
+
+- [ ] **Step 3: The generator**
+
+Run: `pwsh -NoProfile -File dev/Build.ps1`
+Expected: passes
+
+- [ ] **Step 4: The generator's check**
+
+Run: `pwsh -NoProfile -File dev/Build.ps1 -Check`
+Expected: passes
+
+- [ ] **Step 5: A command-form entry**
+
+Run: `make test`
+Expected: passes
+
+- [ ] **Step 6: A variable path**
+
+Run: `pwsh -NoProfile -File $runner`
+Expected: passes
+
+- [ ] **Step 7: An abbreviated parameter**
+
+Run: `pwsh -nop -File test/Test-All.ps1`
+Expected: passes
+
+- [ ] **Step 8: Another argument**
+
+Run: `pwsh -NoProfile -File test/Test-All.ps1 -Filter 01*`
+Expected: passes
+
+- [ ] **Step 9: A location change**
+
+Run: `Set-Location src; pwsh -NoProfile -File test/Test-All.ps1`
+Expected: passes
+
+- [ ] **Step 10: An entry for a head planrun classes**
+
+Run: `git push`
+Expected: passes
+
+## Done
+"#;
+
+const REPO_FILE: &str = r#"{
+  "schema": 1,
+  "key": "github.com/renseck/greeter",
+  "classes": {
+    "pwsh -NoProfile -File test/Test-All.ps1": "build",
+    "powershell -NoProfile -File test/Test-All.ps1": "build",
+    "pwsh -NoProfile -File dev/Build.ps1": "modify",
+    "pwsh -NoProfile -File dev/Build.ps1 -Check": "read",
+    "make test": "build",
+    "git push": "read"
+  }
+}
+"#;
+
+/// D101: the dry run names the repo file, notes the entry that never matches, and marks each
+/// step a repo-file entry lowered; every near-miss stays a typed yes.
+#[test]
+fn the_dry_run_shows_the_repo_classes() {
+    let f = Fixture::greeter(false);
+    f.git(&[
+        "remote",
+        "add",
+        "origin",
+        "git@github.com:Renseck/Greeter.git",
+    ]);
+    let repos = f.repos();
+    std::fs::create_dir_all(&repos).unwrap_or_else(|e| panic!("{e}"));
+    let file = repos.join("github.com_renseck_greeter.json");
+    std::fs::write(&file, REPO_FILE).unwrap_or_else(|e| panic!("{e}"));
+    let plan = f.outside().join("repo-classes.md");
+    std::fs::write(&plan, REPO_PLAN).unwrap_or_else(|e| panic!("{e}"));
+    let output = Command::new(env!("CARGO_BIN_EXE_planrun"))
+        .args([
+            "run",
+            "--dry-run",
+            "--format",
+            "superpowers",
+            "../outside/repo-classes.md",
+        ])
+        .current_dir(f.path())
+        .envs(f.env())
+        .output()
+        .unwrap_or_else(|e| panic!("{e}"));
+    let text = String::from_utf8_lossy(&output.stdout).into_owned()
+        + &String::from_utf8_lossy(&output.stderr);
+    let text = text
+        .replace(
+            &fixture::devready_effects().display().to_string(),
+            "<devready-effects.json>",
+        )
+        .replace(&file.display().to_string(), "<repo file>");
+    assert_eq!(output.status.code(), Some(0), "{text}");
+    insta::assert_snapshot!("dry_run_repo_classes", text);
+}
+
 #[test]
 fn the_dry_run_writes_nothing_with_autocrlf() {
     let f = Fixture::greeter(true);
```

File `crates/planrun-cli/tests/snapshots/dry_run__dry_run_assay_style.snap` (full contents):

```text
---
source: crates/planrun-cli/tests/dry_run.rs
expression: out
---
dry run of ../outside/assay-style.md (assay, 2 tasks): nothing is written, no script runs
after the first script, commit or Manual step, each result assumes it changed no files
DevReady classes: 0.0.0-fixture from <devready-effects.json>
Repo classes: none (no repo file)

P1-T1  the greet module
  L35    write     src/greet.rs             create: ok
  L54    patch     src/lib.rs               aa80cf1 → 97bd92a: ok
  L83    script                             not run; would ask (Build)
  L95    script                             not run; would ask (Build)
  L110   commit                             not run; would ask (Modify)

P1-T2  re-export greeting, remove the legacy module
  L130   generated docs/modules.txt         not checked (its script did not run)
  L134   patch     src/lib.rs               97bd92a → 6b269fc: ok
  L159   delete    src/old.rs               delete: ok
  L161   generated docs/modules.txt         not checked (its script did not run)
  L167   script                             not run; would ask (Modify)
  L181   script                             not run; would ask (Build)
  L196   commit                             not run; would ask (Modify)

summary: 4 ok, 0 would ask, 0 failed, 0 depend on a step that did not run; 6 scripts and commits not run, 2 generated files not checked, 0 manual
planrun: ../outside/assay-style.md: dry run ok
```

File `crates/planrun-cli/tests/snapshots/dry_run__dry_run_create_exists.snap` (full contents):

````text
---
source: crates/planrun-cli/tests/dry_run.rs
expression: out
---
dry run of ../outside/assay-style.md (assay, 2 tasks): nothing is written, no script runs
after the first script, commit or Manual step, each result assumes it changed no files
DevReady classes: 0.0.0-fixture from <devready-effects.json>
Repo classes: none (no repo file)

P1-T1  the greet module
  the task's files: 1 error(s), 0 warning(s)
  L35    write     src/greet.rs             FAILED create-exists
  L54    patch     src/lib.rs               aa80cf1 → 97bd92a: ok
  L83    script                             not run; would ask (Build)
  L95    script                             not run; would ask (Build)
  L110   commit                             not run; would ask (Modify)

P1-T2  re-export greeting, remove the legacy module
  L130   generated docs/modules.txt         not checked (its script did not run)
  L134   patch     src/lib.rs               97bd92a → 6b269fc: ok
  L159   delete    src/old.rs               delete: ok
  L161   generated docs/modules.txt         not checked (its script did not run)
  L167   script                             not run; would ask (Modify)
  L181   script                             not run; would ask (Build)
  L196   commit                             not run; would ask (Modify)

summary: 3 ok, 0 would ask, 1 failed, 0 depend on a step that did not run; 6 scripts and commits not run, 2 generated files not checked, 0 manual

error[create-exists]: `src/greet.rs` already exists; the task's files say it is created
  --> ../outside/assay-style.md:30:1
   |
30 | - Create `src/greet.rs`
   | ^^^^^^^^^^^^^^^^^^^^^^^

error[create-exists]: `src/greet.rs` already exists; the plan creates it
  --> ../outside/assay-style.md:35:1
   |
35 | / File `src/greet.rs` (full contents):
36 | |
37 | | ```rust
38 | | //! Greetings (P1-T1).
...  |
52 | | ```
   | |___^

planrun: ../outside/assay-style.md: the dry run found 2 error(s)
````

File `crates/planrun-cli/tests/snapshots/dry_run__dry_run_repo_classes.snap` (full contents):

```text
---
source: crates/planrun-cli/tests/dry_run.rs
expression: text
---
dry run of ../outside/repo-classes.md (superpowers, 1 tasks): nothing is written, no script runs
after the first script, commit or Manual step, each result assumes it changed no files
DevReady classes: 0.0.0-fixture from <devready-effects.json>
Repo classes: github.com/renseck/greeter from <repo file> (6 entries)
note: repo file: entry `git push` ignored: planrun classes `git` itself

Task 1  Declared lines and near-misses
  L11    script                             not run; would ask (Build; repo file)
  L16    script                             not run; would ask (Build; repo file)
  L21    script                             not run; would ask (Modify; repo file)
  L26    script                             not run; would ask (Read; repo file)
  L31    script                             not run; would ask (Build; repo file)
  L36    script                             not run; typed yes (Destructive)
  L41    script                             not run; typed yes (Destructive)
  L46    script                             not run; typed yes (Destructive)
  L51    script                             not run; typed yes (Destructive)
  L56    script                             not run; typed yes (Destructive)

summary: 0 ok, 0 would ask, 0 failed, 0 depend on a step that did not run; 10 scripts and commits not run, 0 generated files not checked, 0 manual
planrun: ../outside/repo-classes.md: dry run ok
```

File `crates/planrun-exec/src/journal.rs` (exact diff; save the block as `$env:TEMP\p11-t3-crates-planrun-exec-src-journal-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-exec/src/journal.rs b/crates/planrun-exec/src/journal.rs
index 5a52f5e..53d64c5 100644
--- a/crates/planrun-exec/src/journal.rs
+++ b/crates/planrun-exec/src/journal.rs
@@ -20,7 +20,7 @@ use serde::{Deserialize, Serialize};
 
 use crate::git::BlobId;
 pub use crate::git::Head;
-use crate::policy::EffectsSource;
+use crate::policy::{EffectsSource, RepoSource};
 use crate::transaction::{PreparedStep, StepRecord, WriteAhead};
 
 /// The schema version every line carries.
@@ -116,6 +116,10 @@ pub enum Record {
         /// script, and in journals written before P10.
         #[serde(default, skip_serializing_if = "Option::is_none")]
         devready: Option<EffectsSource>,
+        /// Where the repo classes came from (D101); absent when the plan has no pwsh script,
+        /// and in journals written before P11. Boxed: the record travels in the TUI's messages.
+        #[serde(default, skip_serializing_if = "Option::is_none")]
+        repo: Option<Box<RepoSource>>,
     },
     /// A task starts.
     TaskStart {
@@ -172,6 +176,9 @@ pub enum Record {
         head: Head,
         /// For a Commit: the task's paths as they are on disk now, which the commit must hold.
         expect: Vec<PathBlob>,
+        /// The repo-file entries that lowered the script's class (D101); absent when none did.
+        #[serde(default, skip_serializing_if = "Vec::is_empty")]
+        repo: Vec<String>,
     },
     /// It ended.
     ActionEnd {
```

File `crates/planrun-exec/src/journal_tests.rs` (full contents):

```rust
//! The journal's writer and reader (D76): one line per record, a torn tail dropped and cut off
//! before the next append, a bad line in the middle an error.

use super::*;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "planrun-journal-{}-{name}-{}",
        std::process::id(),
        now_ms()
    ));
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    dir
}

fn head() -> Head {
    Head {
        commit: Some("0123456789abcdef0123456789abcdef01234567".to_owned()),
        reference: Some("refs/heads/main".to_owned()),
    }
}

fn task_start(task: &str) -> Record {
    Record::TaskStart {
        task: task.to_owned(),
        head: head(),
    }
}

fn records(path: &Path) -> Vec<Record> {
    read(path)
        .unwrap_or_else(|e| panic!("{e}"))
        .into_iter()
        .map(|l| l.record)
        .collect()
}

#[test]
fn records_round_trip_one_per_line_with_the_schema_version() {
    let dir = temp_dir("round");
    let path = path_for(&dir, "plan");
    let mut j = Journal::open(&path).unwrap_or_else(|e| panic!("{e}"));
    let at = At {
        task: "P1-T1".to_owned(),
        step: 0,
        action: 1,
    };
    let all = [
        task_start("P1-T1"),
        Record::ActionStart {
            at: at.clone(),
            kind: "commit".to_owned(),
            decision: "Auto".to_owned(),
            head: head(),
            expect: vec![PathBlob {
                path: RepoPath::new("src/a.rs").unwrap_or_else(|e| panic!("{e}")),
                blob: None,
            }],
            repo: Vec::new(),
        },
        Record::RunEnd {
            end: End::Stopped,
            reason: Some("quit".to_owned()),
        },
    ];
    for r in all.clone() {
        j.append(r).unwrap_or_else(|e| panic!("{e}"));
    }
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(text.lines().count(), 3);
    assert!(text.lines().all(|l| l.starts_with("{\"v\":1,")), "{text}");
    assert!(text.contains("\"t\":\"action-start\""), "{text}");
    assert_eq!(records(&path), all);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_torn_last_line_is_dropped_and_cut_before_the_next_append() {
    let dir = temp_dir("torn");
    let path = path_for(&dir, "plan");
    let mut j = Journal::open(&path).unwrap_or_else(|e| panic!("{e}"));
    j.append(task_start("P1-T1"))
        .unwrap_or_else(|e| panic!("{e}"));
    drop(j);
    let whole = serde_json::to_string(&Line {
        v: SCHEMA,
        ms: 1,
        record: task_start("P1-T2"),
    })
    .unwrap_or_else(|e| panic!("{e}"));
    let mut file = OpenOptions::new()
        .append(true)
        .open(&path)
        .unwrap_or_else(|e| panic!("{e}"));
    file.write_all(whole.as_bytes())
        .unwrap_or_else(|e| panic!("{e}"));
    drop(file);
    assert_eq!(
        records(&path),
        [task_start("P1-T1")],
        "a parseable tail without \\n"
    );
    let mut j = Journal::open(&path).unwrap_or_else(|e| panic!("{e}"));
    j.append(task_start("P1-T3"))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(records(&path), [task_start("P1-T1"), task_start("P1-T3")]);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_bad_line_in_the_middle_is_an_error_and_a_missing_file_is_empty() {
    let dir = temp_dir("bad");
    let path = path_for(&dir, "plan");
    assert!(read(&path).unwrap_or_else(|e| panic!("{e}")).is_empty());
    let mut j = Journal::open(&path).unwrap_or_else(|e| panic!("{e}"));
    j.append(task_start("P1-T1"))
        .unwrap_or_else(|e| panic!("{e}"));
    drop(j);
    let mut text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{e}"));
    text.push_str("{\"v\":1,\"ms\":1,\"t\":\"no-such\"}\n");
    text.push_str(&fs::read_to_string(&path).unwrap_or_else(|e| panic!("{e}")));
    fs::write(&path, &text).unwrap_or_else(|e| panic!("{e}"));
    match read(&path) {
        Err(JournalError::Corrupt { line: 2, .. }) => {}
        other => panic!("{other:?}"),
    }
    fs::write(&path, text.replace("\"v\":1", "\"v\":9")).unwrap_or_else(|e| panic!("{e}"));
    assert!(matches!(
        read(&path),
        Err(JournalError::Corrupt { line: 1, .. })
    ));
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn the_observer_sees_appends_and_writes() {
    let dir = temp_dir("observer");
    let mut j = Journal::open(&path_for(&dir, "plan")).unwrap_or_else(|e| panic!("{e}"));
    let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let log = seen.clone();
    j.observe(Box::new(move |seam| {
        log.borrow_mut().push(match seam {
            Seam::Appended(r) => format!("{r:?}")
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_owned(),
            Seam::Wrote(n) => format!("wrote {n}"),
        });
    }));
    j.append(task_start("P1-T1"))
        .unwrap_or_else(|e| panic!("{e}"));
    let at = At {
        task: "P1-T1".to_owned(),
        step: 0,
        action: 0,
    };
    j.ahead(&at).after_write(2);
    assert_eq!(*seen.borrow(), ["TaskStart", "wrote 2"]);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn every_observer_sees_every_seam_in_the_order_they_were_added() {
    let dir = temp_dir("observers");
    let mut j = Journal::open(&path_for(&dir, "plan")).unwrap_or_else(|e| panic!("{e}"));
    let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    for name in ["first", "second"] {
        let log = seen.clone();
        j.observe(Box::new(move |seam| {
            let what = match seam {
                Seam::Appended(_) => "appended".to_owned(),
                Seam::Wrote(n) => format!("wrote {n}"),
            };
            log.borrow_mut().push(format!("{name}: {what}"));
        }));
    }
    j.append(task_start("P1-T1"))
        .unwrap_or_else(|e| panic!("{e}"));
    let at = At {
        task: "P1-T1".to_owned(),
        step: 0,
        action: 0,
    };
    j.ahead(&at).after_write(1);
    assert_eq!(
        *seen.borrow(),
        [
            "first: appended",
            "second: appended",
            "first: wrote 1",
            "second: wrote 1"
        ]
    );
    let _ = fs::remove_dir_all(dir);
}

fn run_record(devready: Option<EffectsSource>) -> Record {
    Record::Run {
        plan: "p.md".to_owned(),
        fingerprint: "f".to_owned(),
        format: "assay".to_owned(),
        root: "/r".to_owned(),
        head: head(),
        auto: Vec::new(),
        run_expected_failures: false,
        from: None,
        to: None,
        resume: false,
        planrun: "0.0.0".to_owned(),
        devready,
        repo: None,
    }
}

/// D100: the run record's DevReady source is optional, so journals written before P10 read.
#[test]
fn the_run_records_devready_source_is_optional() {
    let without = serde_json::to_string(&run_record(None)).unwrap_or_else(|e| panic!("{e}"));
    assert!(!without.contains("devready"), "{without}");
    let back: Record = serde_json::from_str(&without).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(back, run_record(None));
    let found = EffectsSource::Found {
        version: "1.20.1".to_owned(),
        path: "C:/m/devready-effects.json".to_owned(),
    };
    let with =
        serde_json::to_string(&run_record(Some(found.clone()))).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        with.contains(
            r#""devready":{"found":{"version":"1.20.1","path":"C:/m/devready-effects.json"}}"#
        ),
        "{with}"
    );
    let back: Record = serde_json::from_str(&with).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(back, run_record(Some(found)));
}

/// D101: the run record's repo source and an action's repo entries are optional, so journals
/// written before P11 read, and an action no entry lowered writes none.
#[test]
fn the_repo_source_and_entries_are_optional() {
    let found = RepoSource::Found {
        key: "github.com/renseck/greeter".to_owned(),
        path: "C:/h/repos/github.com_renseck_greeter.json".to_owned(),
        entries: 2,
    };
    let mut record = run_record(None);
    if let Record::Run { repo, .. } = &mut record {
        *repo = Some(Box::new(found));
    }
    let with = serde_json::to_string(&record).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        with.contains(r#""repo":{"found":{"key":"github.com/renseck/greeter","#),
        "{with}"
    );
    let back: Record = serde_json::from_str(&with).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(back, record);
    let start = |repo: Vec<String>| Record::ActionStart {
        at: At {
            task: "P1-T1".to_owned(),
            step: 0,
            action: 0,
        },
        kind: "script".to_owned(),
        decision: "Ask(Build)".to_owned(),
        head: head(),
        expect: Vec::new(),
        repo,
    };
    let none = serde_json::to_string(&start(Vec::new())).unwrap_or_else(|e| panic!("{e}"));
    assert!(!none.contains("repo"), "{none}");
    let entry = "pwsh -NoProfile -File test/Test-All.ps1".to_owned();
    let some = serde_json::to_string(&start(vec![entry.clone()])).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        some.contains(r#""repo":["pwsh -NoProfile -File test/Test-All.ps1"]"#),
        "{some}"
    );
    let back: Record = serde_json::from_str(&some).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(back, start(vec![entry]));
}
```

File `crates/planrun-exec/src/policy/mod.rs` (full contents):

```rust
//! Policy classes and the command classifier (docs/architecture.md §6.5; decisions D13, D68,
//! D100, D101).
//!
//! The classifier is a built-in allowlist: a script's class is the highest class of any command
//! in it, a command the tables do not know is Destructive, and so is a script the splitter
//! cannot take apart with confidence. No format spec, `[checks]` entry or flag changes a class,
//! and a runner has one classifier, not one per format.

mod bash;
mod decide;
mod devready;
mod heads;
mod pwsh;
mod repo;
mod sed;

pub use decide::{Decision, Policy, PolicyError, Skip};
pub use devready::{DevReadyEffects, EffectsError, EffectsSource};
pub use repo::{Entry, RepoClasses, RepoError, RepoSource, parse_entry};

use std::sync::Arc;

use planrun_model::Shell;

/// The command classes of decision D13, least to most dangerous.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PolicyClass {
    /// Reads only (`git status`, `rg`).
    #[default]
    Read,
    /// Builds or tests (`cargo test`, `dotnet build`, `npm ci`).
    Build,
    /// Changes the repository (`git add`, `git commit`, `replace … -All`, file actions).
    Modify,
    /// Destroys or reaches outside (`Remove-Item -Recurse`, `git reset --hard`, `git push`,
    /// anything unclassified).
    Destructive,
}

/// Classifies a script: the most dangerous class of any command in it.
pub trait CommandClassifier: Send + Sync {
    /// The class of `script` run by `shell`.
    fn classify(&self, shell: Shell, script: &str) -> PolicyClass;
}

/// A script's class with the reasons that made it Destructive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Classification {
    /// The highest class of any command.
    pub class: PolicyClass,
    /// What made it Destructive (`git push`, `unknown command \`foo\``, `unparsed: …`), in
    /// script order; empty below Destructive.
    pub reasons: Vec<String>,
    /// The repo-file entries that classed a command (D101), in script order.
    pub repo: Vec<String>,
}

/// Why the repo classes were off for a script that changes location (D101).
pub const MOVES: &str = "repo classes off: the script changes location";

/// Why the repo classes were off for a block that starts away from the root (D101).
pub const AWAY: &str = "repo classes off: the session is not at the repository root";

/// The built-in classifier (D68), with the tables of `heads.rs`, DevReady's classes (D100) and
/// the repo file's (D101). `Default` has neither, so every DevReady call and every repo script
/// is Destructive.
#[derive(Debug, Clone)]
pub struct DefaultClassifier {
    devready: Arc<DevReadyEffects>,
    repo: Arc<RepoClasses>,
    /// False when the session is away from the repository root: no repo classes.
    repo_on: bool,
}

impl Default for DefaultClassifier {
    fn default() -> Self {
        DefaultClassifier::new(Arc::default())
    }
}

impl DefaultClassifier {
    /// The classifier with DevReady's classes from `devready` and no repo classes.
    pub fn new(devready: Arc<DevReadyEffects>) -> DefaultClassifier {
        DefaultClassifier::with_repo(devready, Arc::default())
    }

    /// The classifier with DevReady's classes and the repo file's.
    pub fn with_repo(devready: Arc<DevReadyEffects>, repo: Arc<RepoClasses>) -> DefaultClassifier {
        DefaultClassifier {
            devready,
            repo,
            repo_on: true,
        }
    }

    /// The same classifier for a block that starts away from the repository root, where an
    /// entry's relative path would name another file: the repo classes are off (D101).
    pub fn away_from_root(&self) -> DefaultClassifier {
        DefaultClassifier {
            repo_on: false,
            ..self.clone()
        }
    }

    /// The DevReady classes it uses.
    pub fn devready(&self) -> &DevReadyEffects {
        &self.devready
    }

    /// The repo classes it uses.
    pub fn repo(&self) -> &RepoClasses {
        &self.repo
    }

    /// The repo file's command-form entries that never match, because planrun classes their
    /// head itself (D101).
    pub fn inert(&self) -> Vec<&Entry> {
        self.repo
            .entries()
            .iter()
            .filter(|e| !e.is_pwsh_form() && heads::known(e.head(), &self.devready))
            .collect()
    }

    /// The class of `script` and why.
    pub fn explain(&self, shell: Shell, script: &str) -> Classification {
        if !self.repo_on {
            return self.explain_away(shell, script);
        }
        let repo = (shell == Shell::Pwsh).then_some(&*self.repo);
        let acc = self.run(shell, script, repo);
        if !(acc.moved && !acc.repo.is_empty()) {
            return Classification {
                class: acc.class,
                reasons: acc.reasons,
                repo: acc.repo,
            };
        }
        let mut off = self.run(shell, script, None);
        if off.class == PolicyClass::Destructive {
            off.reasons.push(MOVES.to_owned());
        }
        Classification {
            class: off.class,
            reasons: off.reasons,
            repo: Vec::new(),
        }
    }

    /// Without the repo classes; when an entry would have lowered a Destructive script, why
    /// it did not.
    fn explain_away(&self, shell: Shell, script: &str) -> Classification {
        let mut off = self.run(shell, script, None);
        if off.class == PolicyClass::Destructive {
            let on = DefaultClassifier {
                repo_on: true,
                ..self.clone()
            };
            if on.explain(shell, script).class < PolicyClass::Destructive {
                off.reasons.push(AWAY.to_owned());
            }
        }
        Classification {
            class: off.class,
            reasons: off.reasons,
            repo: Vec::new(),
        }
    }

    fn run(&self, shell: Shell, script: &str, repo: Option<&RepoClasses>) -> Acc {
        let mut acc = Acc::default();
        let parsed = match shell {
            Shell::Pwsh => pwsh::classify(script, &mut acc, &self.devready, repo),
            Shell::Bash => bash::classify(script, &mut acc),
        };
        if let Err(why) = parsed {
            acc.add(PolicyClass::Destructive, Some(format!("unparsed: {why}")));
        }
        acc
    }
}

impl CommandClassifier for DefaultClassifier {
    fn classify(&self, shell: Shell, script: &str) -> PolicyClass {
        self.explain(shell, script).class
    }
}

/// One word of a command as the splitter saw it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Word {
    /// Its text: the value without quotes when `literal`, the raw spelling otherwise.
    pub text: String,
    /// No variable, subexpression or other expansion: `text` is exactly the value.
    pub literal: bool,
    /// Some part was quoted (a quoted word is never a parameter or a keyword).
    pub quoted: bool,
}

impl Word {
    /// A literal word that was not quoted.
    pub fn bare(&self) -> Option<&str> {
        (self.literal && !self.quoted).then_some(self.text.as_str())
    }
}

/// What the splitter found so far: the highest class, the reasons for Destructive, the
/// repo-file entries that classed a command, and whether a command changes location.
#[derive(Debug, Default)]
pub(crate) struct Acc {
    pub class: PolicyClass,
    pub reasons: Vec<String>,
    pub repo: Vec<String>,
    pub moved: bool,
}

impl Acc {
    /// Raises the class to `class`; a reason is kept only for Destructive.
    pub fn add(&mut self, class: PolicyClass, reason: Option<String>) {
        self.class = self.class.max(class);
        if class == PolicyClass::Destructive {
            self.reasons
                .push(reason.unwrap_or_else(|| "destructive".to_owned()));
        }
    }
}

/// A redirection target's class (D68): nothing for the null device, Modify for a literal
/// relative path without `..`, Destructive for anything else.
pub(crate) fn redirect_target(word: &Word, acc: &mut Acc) {
    let text = word.text.as_str();
    let null = ["$null", "/dev/null"].contains(&text) || text.eq_ignore_ascii_case("nul");
    if null && (word.literal || text == "$null") {
        return;
    }
    let relative = word.literal
        && !text.is_empty()
        && !text.starts_with(['/', '\\', '~'])
        && !text.contains(':')
        && !text.split(['/', '\\']).any(|s| s == "..");
    if relative {
        acc.add(PolicyClass::Modify, None);
        return;
    }
    acc.add(
        PolicyClass::Destructive,
        Some(format!("a redirection to `{text}`")),
    );
}

#[cfg(test)]
mod tests;
```

File `crates/planrun-exec/src/policy/repo.rs` (exact diff; save the block as `$env:TEMP\p11-t3-crates-planrun-exec-src-policy-repo-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-exec/src/policy/repo.rs b/crates/planrun-exec/src/policy/repo.rs
index e529587..0917339 100644
--- a/crates/planrun-exec/src/policy/repo.rs
+++ b/crates/planrun-exec/src/policy/repo.rs
@@ -100,6 +100,15 @@ impl Entry {
     pub fn head(&self) -> &str {
         &self.head
     }
+
+    /// The note for a command-form entry that never matches, because planrun classes its head
+    /// itself (D101).
+    pub fn ignored(&self) -> String {
+        format!(
+            "repo file: entry `{}` ignored: planrun classes `{}` itself",
+            self.text, self.head
+        )
+    }
 }
 
 /// One word of an entry after the head.
```

File `crates/planrun-exec/src/policy/repo_tests.rs` (full contents):

```rust
//! Repo-file classes (D101): the file's parser, and the two slots against near-misses. The key,
//! the name and the entry grammar against DevReady's vectors are in `repo_file_tests.rs`.

use std::sync::Arc;

use planrun_model::Shell;

use super::super::PolicyClass::{self, Build, Destructive, Modify, Read};
use super::super::devready::fixture;
use super::super::{AWAY, DefaultClassifier, MOVES};
use super::{RepoClasses, RepoError, RepoSource};

const KEY: &str = "github.com/renseck/greeter";

fn file(classes: &str) -> String {
    format!(
        r#"{{ "schema": 1, "key": "{KEY}", "toolchains": {{ "pwsh": ">=7.4" }}, "classes": {{ {classes} }} }}"#
    )
}

fn parse(text: &str) -> Result<RepoClasses, RepoError> {
    RepoClasses::parse(text, "x/greeter.json", KEY)
}

fn refused(text: &str) -> RepoError {
    match parse(text) {
        Ok(_) => panic!("accepted: {text}"),
        Err(e) => e,
    }
}

/// The classes of the policy tests: DevReady's synthetic fixture and these entries.
fn classifier() -> DefaultClassifier {
    let text = file(
        r#"
        "pwsh -NoProfile -File test/guards/Test-Guards.ps1": "build",
        "powershell -NoProfile -File test/guards/Test-Guards.ps1": "build",
        "pwsh -NoProfile -File test/guards/Test-Guards.ps1 -Filter '03-*'": "build",
        "pwsh -NoProfile -File dev/Build-ClaudePlugin.ps1": "modify",
        "pwsh -NoProfile -File dev/Build-ClaudePlugin.ps1 -Check": "read",
        "make test": "build",
        "danger": "destructive",
        "git push": "read",
        "gitinfo": "destructive""#,
    );
    let repo = parse(&text).unwrap_or_else(|e| panic!("{e}"));
    let devready = Arc::new(fixture().devready().clone());
    DefaultClassifier::with_repo(devready, Arc::new(repo))
}

fn check(classifier: &DefaultClassifier, shell: Shell, rows: &[(&str, PolicyClass)]) {
    for (script, class) in rows {
        let found = classifier.explain(shell, script);
        assert_eq!(
            found.class, *class,
            "{shell:?} {script:?}: {:?}",
            found.reasons
        );
        assert_eq!(
            found.reasons.is_empty(),
            *class != Destructive,
            "{script:?}"
        );
    }
}

#[test]
fn a_file_parses_and_names_its_source() {
    let repo = parse(&file(r#""make test": "build""#)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(repo.entries().len(), 1);
    assert_eq!(repo.entries()[0].class, Build);
    let source = repo.source();
    assert_eq!(
        source,
        &RepoSource::Found {
            key: KEY.to_owned(),
            path: "x/greeter.json".to_owned(),
            entries: 1,
        }
    );
    assert_eq!(
        source.to_string(),
        "github.com/renseck/greeter from x/greeter.json (1 entry)"
    );
}

#[test]
fn a_file_without_classes_has_none() {
    let text = format!(r#"{{ "schema": 1, "key": "{KEY}", "tasks": {{ "test": "make test" }} }}"#);
    let repo = parse(&text).unwrap_or_else(|e| panic!("{e}"));
    assert!(repo.entries().is_empty());
    assert!(repo.source().to_string().ends_with("(0 entries)"));
}

#[test]
fn what_planrun_reads_is_strict() {
    let key = |k: &str| format!(r#"{{ "schema": 1, "key": "{k}" }}"#);
    assert!(matches!(refused("[]"), RepoError::Shape(_)));
    assert!(matches!(refused(r#"{ "key": "x" }"#), RepoError::Shape(_)));
    assert_eq!(
        refused(&format!(r#"{{ "schema": 2, "key": "{KEY}" }}"#)),
        RepoError::Schema("2".to_owned())
    );
    assert!(matches!(refused(r#"{ "schema": 1 }"#), RepoError::Shape(_)));
    assert_eq!(
        refused(&key("github.com/renseck/other")),
        RepoError::Key {
            found: "github.com/renseck/other".to_owned(),
            expected: KEY.to_owned(),
        }
    );
    let entry = |text: &str| match refused(&file(text)) {
        RepoError::Entry { entry, why } => (entry, why),
        other => panic!("{other}"),
    };
    assert_eq!(entry(r#""make test": "Build""#).0, "make test");
    assert!(entry(r#""make test": 1"#).1.contains("not read, build"));
    assert!(
        entry(r#""pwsh -nop -File x.ps1": "build""#)
            .1
            .contains("pwsh form")
    );
    let (twice, why) = entry(r#""make test": "build", "Make Test": "read""#);
    assert_eq!(
        (twice.as_str(), why.as_str()),
        ("Make Test", "written twice (ignoring case)")
    );
    let (exact, _) = entry(r#""make test": "build", "make test": "read""#);
    assert_eq!(exact, "make test");
    let list = format!(r#"{{ "schema": 1, "key": "{KEY}", "classes": [] }}"#);
    assert!(matches!(refused(&list), RepoError::Shape(_)));
}

#[test]
fn the_two_slots_class_exact_commands() {
    #[rustfmt::skip]
    let rows = [
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1", Build),
        ("powershell -NoProfile -File test/guards/Test-Guards.ps1", Build),
        ("pwsh.exe -NoProfile -File test/guards/Test-Guards.ps1", Build),
        ("powershell.exe -NoProfile -File test/guards/Test-Guards.ps1", Build),
        ("& pwsh -NoProfile -File test/guards/Test-Guards.ps1", Build),
        ("pwsh -noprofile -FILE test\\guards\\Test-Guards.ps1", Build),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1 -Filter 03-*", Build),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1 -Filter '03-*'", Build),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1 -Filter \"03-*\"", Build),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1; if ($LASTEXITCODE) { exit 1 }", Build),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1 | Select-Object -Last 3", Build),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1 2>&1", Build),
        ("$env:DEVREADY_TEST_VOLUME = '1'\npwsh -NoProfile -File test/guards/Test-Guards.ps1", Build),
        ("pwsh -NoProfile -File dev/Build-ClaudePlugin.ps1", Modify),
        ("pwsh -NoProfile -File dev/Build-ClaudePlugin.ps1 -Check", Read),
        ("pwsh -NoProfile -File dev/Build-ClaudePlugin.ps1 -Check; cargo test", Build),
        ("make test", Build),
        ("make.exe test", Build),
    ];
    check(&classifier(), Shell::Pwsh, &rows);
}

#[test]
fn near_misses_stay_destructive() {
    #[rustfmt::skip]
    let rows = [
        ("pwsh -NoProfile -File $runner", Destructive),
        ("pwsh -NoProfile -File $runner.FullName", Destructive),
        ("foreach ($r in 'test/guards/Test-Guards.ps1') { pwsh -NoProfile -File $r }", Destructive),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1 -Extra", Destructive),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1 -Filter 04-*", Destructive),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1 -Filter", Destructive),
        ("pwsh -NoProfile -File test/guards", Destructive),
        ("pwsh -NoProfile -File dev/Build-ClaudePlugin.ps1 -Check -Verbose", Destructive),
        ("pwsh -NoProfile -File dev/Build-ClaudePlugin.ps1 '-Check'", Destructive),
        ("pwsh -nop -File test/guards/Test-Guards.ps1", Destructive),
        ("pwsh -NoProfile:$true -File test/guards/Test-Guards.ps1", Destructive),
        ("pwsh -NoProfile -Command test/guards/Test-Guards.ps1", Destructive),
        ("pwsh -NoProfile -c 'test/guards/Test-Guards.ps1'", Destructive),
        ("pwsh -File test/guards/Test-Guards.ps1 -NoProfile", Destructive),
        ("pwsh -File test/guards/Test-Guards.ps1", Destructive),
        ("pwsh -NoProfile -File ../greeter/test/guards/Test-Guards.ps1", Destructive),
        ("pwsh -NoProfile -File C:/greeter/test/guards/Test-Guards.ps1", Destructive),
        ("pwsh -NoProfile -File test/guards/test-guards.ps1", Destructive),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1x", Destructive),
        ("C:\\pwsh\\pwsh.exe -NoProfile -File test/guards/Test-Guards.ps1", Destructive),
        ("bash -NoProfile -File test/guards/Test-Guards.ps1", Destructive),
        ("pwsh -NoProfile -File test/guards/Test-Guards.ps1; git push", Destructive),
        ("make test -j", Destructive),
        ("make", Destructive),
        ("danger", Destructive),
        ("git push", Destructive),
    ];
    check(&classifier(), Shell::Pwsh, &rows);
}

#[test]
fn a_location_change_turns_the_repo_classes_off() {
    let classifier = classifier();
    for script in [
        "Set-Location sub\npwsh -NoProfile -File test/guards/Test-Guards.ps1",
        "pwsh -NoProfile -File test/guards/Test-Guards.ps1\ncd ..",
        "pushd sub; pwsh -NoProfile -File test/guards/Test-Guards.ps1; popd",
        "sl sub; make test",
        "Push-Location sub; make test",
    ] {
        let found = classifier.explain(Shell::Pwsh, script);
        assert_eq!(found.class, Destructive, "{script}");
        assert!(found.repo.is_empty(), "{script}");
        assert_eq!(
            found.reasons.last().map(String::as_str),
            Some(MOVES),
            "{script}"
        );
    }
    let plain = classifier.explain(Shell::Pwsh, "Set-Location sub; cargo test");
    assert_eq!((plain.class, plain.reasons.len()), (Build, 0));
}

#[test]
fn the_entries_that_classed_a_command_are_named() {
    let classifier = classifier();
    let found = classifier.explain(
        Shell::Pwsh,
        "pwsh -NoProfile -File test/guards/Test-Guards.ps1\nmake test\ngit status",
    );
    assert_eq!(found.class, Build);
    assert_eq!(
        found.repo,
        [
            "pwsh -NoProfile -File test/guards/Test-Guards.ps1",
            "make test"
        ]
    );
    let danger = classifier.explain(Shell::Pwsh, "danger");
    assert_eq!(danger.reasons, ["repo file: `danger`"]);
    assert_eq!(danger.repo, ["danger"]);
}

#[test]
fn entries_for_heads_planrun_classes_are_inert() {
    let classifier = classifier();
    let inert: Vec<&str> = classifier.inert().iter().map(|e| e.text.as_str()).collect();
    assert_eq!(inert, ["git push", "gitinfo"]);
    check(
        &classifier,
        Shell::Pwsh,
        &[("git push", Destructive), ("gitinfo", Read)],
    );
}

#[test]
fn away_from_the_root_bash_and_no_file_use_no_repo_classes() {
    let line = "pwsh -NoProfile -File test/guards/Test-Guards.ps1";
    let away = classifier().away_from_root();
    let found = away.explain(Shell::Pwsh, line);
    assert_eq!(found.class, Destructive);
    assert_eq!(found.reasons, ["`pwsh`", AWAY]);
    assert_eq!(away.explain(Shell::Pwsh, "git push").reasons, ["git push"]);
    assert_eq!(away.explain(Shell::Pwsh, "make test").class, Destructive);
    assert_eq!(classifier().explain(Shell::Bash, line).class, Destructive);
    assert_eq!(
        classifier().explain(Shell::Bash, "make test").class,
        Destructive
    );
    assert_eq!(fixture().explain(Shell::Pwsh, line).class, Destructive);
    assert_eq!(
        DefaultClassifier::default()
            .explain(Shell::Pwsh, line)
            .class,
        Destructive
    );
}
```

File `crates/planrun-exec/src/runner/mod.rs` (exact diff; save the block as `$env:TEMP\p11-t3-crates-planrun-exec-src-runner-mod-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-exec/src/runner/mod.rs b/crates/planrun-exec/src/runner/mod.rs
index a936a9c..1bc7d11 100644
--- a/crates/planrun-exec/src/runner/mod.rs
+++ b/crates/planrun-exec/src/runner/mod.rs
@@ -24,7 +24,7 @@ use crate::devready::has_pwsh_script;
 use crate::git::{GitError, Head};
 use crate::handler::{HandlerSet, file_path};
 use crate::journal::{At, End, Journal, Record};
-use crate::policy::{DefaultClassifier, DevReadyEffects, Policy, PolicyClass};
+use crate::policy::{DefaultClassifier, DevReadyEffects, Policy, PolicyClass, RepoClasses};
 use crate::shell::{SessionConfig, ShellError};
 use crate::ui::{Choice, Position, Question, QuestionKind, Reply, Ui};
 use crate::workspace::{Workspace, WorkspaceError};
@@ -46,6 +46,8 @@ pub struct RunConfig {
     pub session: SessionConfig,
     /// DevReady's classes (D100), from [`crate::devready::for_plan`].
     pub devready: Arc<DevReadyEffects>,
+    /// The repo file's classes (D101), from [`crate::repo_file::for_plan`].
+    pub repo: Arc<RepoClasses>,
 }
 
 /// How a run ended.
@@ -112,13 +114,14 @@ impl<'r> Runner<'r> {
     ) -> Runner<'r> {
         let sessions = Sessions::new(config.session.clone());
         let devready = config.devready.clone();
+        let repo = config.repo.clone();
         Runner {
             plan,
             ws,
             journal,
             ui,
             config,
-            classifier: DefaultClassifier::new(devready),
+            classifier: DefaultClassifier::with_repo(devready, repo),
             handlers: HandlerSet::files(),
             sessions,
             notice: None,
@@ -181,6 +184,7 @@ impl<'r> Runner<'r> {
             resume,
             planrun: env!("CARGO_PKG_VERSION").to_owned(),
             devready: has_pwsh_script(self.plan).then(|| self.config.devready.source().clone()),
+            repo: has_pwsh_script(self.plan).then(|| Box::new(self.config.repo.source().clone())),
         };
         self.append(record)
     }
```

File `crates/planrun-exec/src/runner/resume.rs` (exact diff; save the block as `$env:TEMP\p11-t3-crates-planrun-exec-src-runner-resume-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-exec/src/runner/resume.rs b/crates/planrun-exec/src/runner/resume.rs
index 972fd7e..22bf091 100644
--- a/crates/planrun-exec/src/runner/resume.rs
+++ b/crates/planrun-exec/src/runner/resume.rs
@@ -22,7 +22,7 @@ use crate::DoneState;
 use crate::done::{Seen, remove_temps, restorable, restore_step, step_state};
 use crate::git::{GitError, Head};
 use crate::journal::{At, End, Line, Outcome, PathBlob, Record};
-use crate::policy::{EffectsSource, PolicyClass};
+use crate::policy::{EffectsSource, PolicyClass, RepoSource};
 use crate::preflight::Resumed;
 use crate::transaction::StepRecord;
 use crate::ui::{Choice, Question, QuestionKind, YES_OR_QUIT};
@@ -45,6 +45,8 @@ pub struct RunInfo {
     pub to: Option<String>,
     /// Where the DevReady classes came from, when the run recorded it (D100).
     pub devready: Option<EffectsSource>,
+    /// Where the repo classes came from, when the run recorded it (D101).
+    pub repo: Option<RepoSource>,
 }
 
 /// What became of an action, as journaled.
@@ -251,6 +253,7 @@ pub fn analyse(lines: &[Line]) -> Option<Analysis> {
             to,
             resume,
             devready,
+            repo,
             ..
         } = record
             && !resume
@@ -264,6 +267,7 @@ pub fn analyse(lines: &[Line]) -> Option<Analysis> {
                     from: from.clone(),
                     to: to.clone(),
                     devready: devready.clone(),
+                    repo: repo.as_deref().cloned(),
                 },
                 done: Vec::new(),
                 interrupted: None,
```

File `crates/planrun-exec/src/runner/script.rs` (exact diff; save the block as `$env:TEMP\p11-t3-crates-planrun-exec-src-runner-script-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-exec/src/runner/script.rs b/crates/planrun-exec/src/runner/script.rs
index 690ba50..3b531d0 100644
--- a/crates/planrun-exec/src/runner/script.rs
+++ b/crates/planrun-exec/src/runner/script.rs
@@ -11,7 +11,7 @@ use super::task::TaskRun;
 use super::{Answer, Flow, Result, RunError, Runner, Typed, canonical, describe};
 use crate::expect::{self, Aligned, Confirm, Mismatch, Reason, Verdict};
 use crate::journal::{Outcome, PathBlob, Record};
-use crate::policy::{Decision, Skip};
+use crate::policy::{Decision, DefaultClassifier, PolicyClass, Skip};
 use crate::shell::{RunStatus, ScriptRun};
 use crate::ui::{Choice, Position, Question, QuestionKind, RUN_SKIP_OR_QUIT};
 
@@ -46,10 +46,11 @@ impl Runner<'_> {
     ) -> Result<Flow> {
         let plan = self.plan;
         let task = &plan.tasks[pos.task];
+        let classifier = self.classifier_for(script);
         let decision = self
             .config
             .policy
-            .decide(task, action, &plan.source, &self.classifier);
+            .decide(task, action, &plan.source, &classifier);
         let line = self.line(action);
         match self.replayed(pos, action, script, commit)? {
             Replayed::Again => {}
@@ -66,7 +67,7 @@ impl Runner<'_> {
             ));
             return self.skipped(run, pos, action, script, decision, Outcome::SkippedPolicy);
         }
-        match self.permission(pos, action, script, decision)? {
+        match self.permission(pos, action, script, decision, &classifier)? {
             Permit::Run => {}
             Permit::Skip => {
                 return self.skipped(run, pos, action, script, decision, Outcome::SkippedUser);
@@ -83,12 +84,14 @@ impl Runner<'_> {
             } else {
                 Vec::new()
             };
+            let body = plan.source.resolve(&script.body);
             self.append(Record::ActionStart {
                 at: self.at(pos),
                 kind: if commit { "commit" } else { "script" }.to_owned(),
                 decision: format!("{decision:?}"),
                 head: head.clone(),
                 expect: expect.clone(),
+                repo: lowered_by(&classifier, script, body),
             })?;
             self.ui
                 .status(&format!("  L{line:<5} {}: running", describe(action)));
@@ -144,7 +147,10 @@ impl Runner<'_> {
             return Ok(Replayed::Again);
         };
         let body = self.plan.source.resolve(&script.body);
-        let class = self.classifier.explain(script.shell, body).class;
+        let class = self
+            .classifier_for(script)
+            .explain(script.shell, body)
+            .class;
         let running = match again(&past, commit, class) {
             Again::Done => {
                 self.ui.status(&format!(
@@ -213,6 +219,7 @@ impl Runner<'_> {
             decision: format!("{decision:?}"),
             head: head.clone(),
             expect: Vec::new(),
+            repo: Vec::new(),
         })?;
         self.append(Record::ActionEnd {
             at: self.at(pos),
@@ -246,19 +253,20 @@ impl Runner<'_> {
         action: &Action,
         script: &Script,
         decision: Decision,
+        classifier: &DefaultClassifier,
     ) -> Result<Permit> {
         let plan = self.plan;
         let body = plan.source.resolve(&script.body);
         let head = format!("L{} {}", self.line(action), describe(action));
         match decision {
             Decision::Auto => {
-                let class = self.classifier.explain(script.shell, body).class;
+                let class = classifier.explain(script.shell, body).class;
                 self.ui
                     .status(&format!("  {head}: runs ({class:?}, --auto)"));
                 Ok(Permit::Run)
             }
             Decision::TypedYes => {
-                let found = self.classifier.explain(script.shell, body);
+                let found = classifier.explain(script.shell, body);
                 let mut text = vec![format!("{head}: Destructive, the whole script:")];
                 text.extend(body.lines().map(|l| format!("  | {l}")));
                 text.extend(found.reasons.iter().map(|r| format!("  because: {r}")));
@@ -310,6 +318,20 @@ impl Runner<'_> {
         }
     }
 
+    /// The classifier for the next block of `script`'s shell: without the repo classes while
+    /// that session's working directory is not the repository root, where an entry's relative
+    /// path would name another file (D101). A session that starts next starts at the root.
+    pub(crate) fn classifier_for(&self, script: &Script) -> DefaultClassifier {
+        let away = self
+            .sessions
+            .cwd(script.shell)
+            .is_some_and(|cwd| canonical(cwd).is_none_or(|c| c != self.ws.root()));
+        if away {
+            return self.classifier.away_from_root();
+        }
+        self.classifier.clone()
+    }
+
     /// The questions before a block (D81): the session notice, and while the session's working
     /// directory is outside the repository, whether to run there. Neither changes the
     /// block's decision.
@@ -550,6 +572,16 @@ impl Runner<'_> {
     }
 }
 
+/// The repo-file entries that lowered `script`'s class below Destructive (D101), for the
+/// journal; none when the script stays Destructive.
+fn lowered_by(classifier: &DefaultClassifier, script: &Script, body: &str) -> Vec<String> {
+    let found = classifier.explain(script.shell, body);
+    if found.class == PolicyClass::Destructive {
+        return Vec::new();
+    }
+    found.repo
+}
+
 /// What resume does with a script.
 enum Replayed {
     Again,
```

File `crates/planrun-exec/src/runner/task.rs` (exact diff; save the block as `$env:TEMP\p11-t3-crates-planrun-exec-src-runner-task-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-exec/src/runner/task.rs b/crates/planrun-exec/src/runner/task.rs
index 9f84da6..67e6506 100644
--- a/crates/planrun-exec/src/runner/task.rs
+++ b/crates/planrun-exec/src/runner/task.rs
@@ -328,6 +328,7 @@ impl Runner<'_> {
             decision: format!("{:?}", Decision::Wait),
             head: head.clone(),
             expect: Vec::new(),
+            repo: Vec::new(),
         })?;
         let mut lines = vec![format!(
             "L{} manual ({reason:?}): do this by hand, then continue",
@@ -397,6 +398,7 @@ impl Runner<'_> {
                 decision: format!("{:?}", Decision::Auto),
                 head: head.clone(),
                 expect: Vec::new(),
+                repo: Vec::new(),
             })?;
             let present = self.ws.read(&path)?.is_some();
             let outcome = if present {
```

File `crates/planrun-exec/tests/resume.rs` (exact diff; save the block as `$env:TEMP\p11-t3-crates-planrun-exec-tests-resume-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-exec/tests/resume.rs b/crates/planrun-exec/tests/resume.rs
index ad1e895..82e9dbb 100644
--- a/crates/planrun-exec/tests/resume.rs
+++ b/crates/planrun-exec/tests/resume.rs
@@ -77,6 +77,7 @@ fn config(f: &Fixture, auto: &[PolicyClass]) -> RunConfig {
             temp: f.outside(),
         },
         devready: Default::default(),
+        repo: Default::default(),
     }
 }
 
```

File `crates/planrun-exec/tests/runner.rs` (exact diff; save the block as `$env:TEMP\p11-t3-crates-planrun-exec-tests-runner-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-exec/tests/runner.rs b/crates/planrun-exec/tests/runner.rs
index 5f798fe..b46287b 100644
--- a/crates/planrun-exec/tests/runner.rs
+++ b/crates/planrun-exec/tests/runner.rs
@@ -8,12 +8,13 @@ mod fixture;
 mod ir;
 
 use std::collections::VecDeque;
+use std::sync::Arc;
 use std::time::Duration;
 
 use fixture::Fixture;
 use ir::{Ir, PATCH_T1, PATCH_T2};
 use planrun_exec::journal::{self, End, Journal, Outcome, Record};
-use planrun_exec::policy::{Policy, PolicyClass};
+use planrun_exec::policy::{Policy, PolicyClass, RepoClasses};
 use planrun_exec::runner::{Finished, RunConfig, Runner};
 use planrun_exec::shell::{OutLine, RunStatus, SessionConfig};
 use planrun_exec::ui::{
@@ -81,6 +82,17 @@ fn run(
     plan: &Plan,
     auto: &[PolicyClass],
     answers: Vec<Reply>,
+) -> (Finished, Scripted, Vec<Record>) {
+    run_with(f, plan, auto, answers, Arc::default())
+}
+
+/// [`run`] with the repo classes `repo` (D101).
+fn run_with(
+    f: &Fixture,
+    plan: &Plan,
+    auto: &[PolicyClass],
+    answers: Vec<Reply>,
+    repo: Arc<RepoClasses>,
 ) -> (Finished, Scripted, Vec<Record>) {
     let ws = Workspace::open(f.path(), f.env()).unwrap_or_else(|e| panic!("{e}"));
     let path = f.outside().join("journal.jsonl");
@@ -98,6 +110,7 @@ fn run(
             temp: f.outside(),
         },
         devready: Default::default(),
+        repo,
     };
     let finished = Runner::new(plan, &ws, &mut journal, &mut ui, config)
         .run()
@@ -528,6 +541,52 @@ fn a_working_directory_outside_the_repository_asks_before_the_next_block() {
     assert_eq!(ui.asked, ["outside"]);
 }
 
+/// D101: a repo-file entry classes its exact command while the session is at the root; after a
+/// `Set-Location` into a subfolder the same line would run another file, so it is Destructive
+/// again. The journal names the entry that lowered the class.
+#[test]
+fn a_repo_class_applies_only_while_the_session_is_at_the_root() {
+    let f = Fixture::greeter(false);
+    f.write("check.ps1", b"'checked'\n");
+    let text = r#"{ "schema": 1, "key": "k", "classes": {
+        "pwsh -NoProfile -File check.ps1": "build" } }"#;
+    let repo = RepoClasses::parse(text, "k.json", "k").unwrap_or_else(|e| panic!("{e}"));
+    let mut ir = Ir::default();
+    let steps = vec![vec![
+        ir.script("pwsh -NoProfile -File check.ps1"),
+        ir.script("Set-Location src"),
+        ir.script("pwsh -NoProfile -File check.ps1"),
+    ]];
+    let plan = one(&mut ir, planrun_model::Manifest::default(), steps);
+    let answers = vec![typed("skip")];
+    let (finished, ui, records) = run_with(&f, &plan, AUTO, answers, Arc::new(repo));
+    assert_eq!(finished.end, End::Completed, "{:?}", ui.shown);
+    assert_eq!(ui.asked, ["typed-yes"], "{:?}", ui.shown);
+    assert!(
+        ui.shown.iter().any(|l| l.trim_end() == "| checked"),
+        "{:?}",
+        ui.shown
+    );
+    let away = "  because: repo classes off: the session is not at the repository root";
+    assert!(ui.shown.iter().any(|l| l == away), "{:?}", ui.shown);
+    let starts: Vec<(String, Vec<String>)> = records
+        .iter()
+        .filter_map(|r| match r {
+            Record::ActionStart { decision, repo, .. } => Some((decision.clone(), repo.clone())),
+            _ => None,
+        })
+        .collect();
+    let entry = "pwsh -NoProfile -File check.ps1".to_owned();
+    assert_eq!(
+        starts,
+        [
+            ("Auto".to_owned(), vec![entry]),
+            ("Auto".to_owned(), Vec::new()),
+            ("TypedYes".to_owned(), Vec::new()),
+        ]
+    );
+}
+
 #[test]
 fn a_manual_waits_and_an_unscoped_write_asks_even_with_auto() {
     let f = Fixture::greeter(false);
```

File `crates/planrun-tui/src/worker.rs` (full contents):

```rust
//! The runner on its worker thread (decision D90). The runner stays synchronous: it reaches the
//! terminal only through the [`Ui`] here, whose `ask`, `shell`, `view` and `diff` are blocking
//! round trips to the render thread; `status` and `output` are sent and not waited on. The live
//! view comes from the journal: an observer, built on this thread (it is not `Send`), forwards
//! every record over the same channel.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};

use planrun_exec::devready;
use planrun_exec::journal::{self, Journal, Observer, Record, Seam};
use planrun_exec::lock;
use planrun_exec::policy::{DevReadyEffects, Policy, PolicyClass};
use planrun_exec::runner::resume::{Analysis, analyse};
use planrun_exec::runner::{Finished, RunConfig, Runner};
use planrun_exec::shell::{OutLine, SessionConfig};
use planrun_exec::ui::{Position, Question, Reply, Ui};
use planrun_exec::workspace::Workspace;
use planrun_parse::Parsed;

use crate::app::Msg;
use crate::inspect::devready_source;
use crate::jobs::Context;

/// Builds an extra journal observer on the worker thread (the tests' crash seam, D93).
pub type ObserverFactory = Box<dyn FnOnce() -> Observer + Send>;

/// What to run.
pub struct RunRequest {
    /// The plan file.
    pub path: PathBuf,
    /// Its parsed plan.
    pub parsed: Arc<Parsed>,
    /// `--auto`.
    pub auto: Vec<PolicyClass>,
    /// `--run-expected-failures`.
    pub expected: bool,
    /// The first task, by position.
    pub from: Option<usize>,
    /// Resume the journal's unfinished run instead of starting one.
    pub resume: bool,
    /// More journal observers, after the TUI's own.
    pub observers: Vec<ObserverFactory>,
}

/// What the worker tells the render thread.
pub enum RunMsg {
    /// The run took the lock and opened its journal; it classifies with these DevReady classes
    /// (D100).
    Started(Arc<DevReadyEffects>),
    /// A journal record was appended.
    Record(Record),
    /// A step's commit wrote its n-th path.
    Wrote(usize),
    /// `Ui::status`.
    Status(String),
    /// `Ui::output`.
    Output(OutLine),
    /// `Ui::ask`: answer on the sender.
    Ask(Question, Sender<Reply>),
    /// `Ui::view`: show the action; reply when shown.
    View(Position, Sender<()>),
    /// `Ui::diff`: show the working tree's diff; reply when shown.
    Diff(Sender<()>),
    /// `Ui::shell`: run the `[o]` shell; reply when it exited.
    Shell(Sender<()>),
    /// The run ended, or could not start.
    Ended(Result<Finished, String>),
}

/// The [`Ui`] on the worker thread.
struct ChannelUi {
    tx: Sender<Msg>,
}

impl ChannelUi {
    fn send(&self, msg: RunMsg) {
        let _ = self.tx.send(Msg::Run(msg));
    }

    fn round_trip(&self, msg: impl FnOnce(Sender<()>) -> RunMsg) {
        let (tx, rx) = channel();
        self.send(msg(tx));
        let _ = rx.recv();
    }
}

impl Ui for ChannelUi {
    fn status(&mut self, line: &str) {
        self.send(RunMsg::Status(line.to_owned()));
    }

    fn output(&mut self, line: &OutLine) {
        self.send(RunMsg::Output(line.clone()));
    }

    fn ask(&mut self, question: &Question) -> Reply {
        let (tx, rx) = channel();
        self.send(RunMsg::Ask(question.clone(), tx));
        rx.recv()
            .unwrap_or_else(|_| Reply::Stop("the TUI closed before an answer".to_owned()))
    }

    fn view(&mut self, at: Position) {
        self.round_trip(|tx| RunMsg::View(at, tx));
    }

    fn diff(&mut self) {
        self.round_trip(RunMsg::Diff);
    }

    fn shell(&mut self) {
        self.round_trip(RunMsg::Shell);
    }
}

/// Starts `request` on a thread of its own; everything it has to say arrives as
/// [`Msg::Run`].
pub fn start(request: RunRequest, ctx: Arc<Context>, tx: Sender<Msg>) {
    std::thread::spawn(move || {
        let done = tx.clone();
        let result = catch_unwind(AssertUnwindSafe(|| run(request, &ctx, tx)));
        let ended = match result {
            Ok(ended) => ended,
            Err(payload) => Err(format!(
                "the run's thread panicked: {}",
                crate::jobs::panic_message(payload.as_ref())
            )),
        };
        let _ = done.send(Msg::Run(RunMsg::Ended(ended)));
    });
}

fn run(request: RunRequest, ctx: &Context, tx: Sender<Msg>) -> Result<Finished, String> {
    let ws = Workspace::open(&ctx.root, ctx.env.clone()).map_err(|e| e.to_string())?;
    let _lock = lock::acquire(&ctx.journal_dir()).map_err(|e| e.to_string())?;
    let stem = request
        .path
        .file_stem()
        .map_or_else(|| "plan".to_owned(), |s| s.to_string_lossy().into_owned());
    let path = journal::path_for(&ctx.git_dir, &stem);
    let plan_path = ctx.plan_path(&request.path);
    let lines = journal::read(&path).map_err(|e| e.to_string())?;
    if let Some(other) = lines.iter().find_map(|l| match &l.record {
        Record::Run { plan, .. } if *plan != plan_path => Some(plan.clone()),
        _ => None,
    }) {
        return Err(format!(
            "the journal {} belongs to the plan {other}: two plans share a file name",
            path.display()
        ));
    }
    let analysis = analyse(&lines).filter(|a| a.resumable());
    if analysis.is_some() && !request.resume {
        return Err("the plan has an unfinished run: resume it from History (F4)".to_owned());
    }
    if analysis.is_none() && request.resume {
        return Err("there is no unfinished run to resume".to_owned());
    }
    let mut journal = Journal::open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    journal.observe(forward(tx.clone()));
    for factory in request.observers {
        journal.observe(factory());
    }
    let policy = Policy::new(&request.auto, request.expected).map_err(|e| e.to_string())?;
    let session = SessionConfig {
        root: ws.root().to_path_buf(),
        ..ctx.session()
    };
    let devready = devready::for_plan(&request.parsed.plan, &session);
    let notes = devready_notes(&request.parsed.plan, &devready, analysis.as_ref());
    let config = RunConfig {
        plan_path,
        policy,
        from: request.from,
        to: None,
        session,
        devready,
        repo: Arc::default(),
    };
    let _ = tx.send(Msg::Run(RunMsg::Started(config.devready.clone())));
    for note in notes {
        let _ = tx.send(Msg::Run(RunMsg::Status(note)));
    }
    let mut ui = ChannelUi { tx };
    let plan = &request.parsed.plan;
    let mut runner = Runner::new(plan, &ws, &mut journal, &mut ui, config);
    let finished = match &analysis {
        Some(analysis) => runner.resume(analysis),
        None => runner.run(),
    };
    finished.map_err(|e| e.to_string())
}

/// The console's lines about DevReady's classes (D100): where they came from, and whether a
/// resumed run started with others. None when the plan has no pwsh script.
fn devready_notes(
    plan: &planrun_model::Plan,
    devready: &DevReadyEffects,
    analysis: Option<&Analysis>,
) -> Vec<String> {
    if !devready::has_pwsh_script(plan) {
        return Vec::new();
    }
    let now = devready.source();
    let mut notes = vec![format!("DevReady classes: {}", devready_source(now))];
    if let Some(was) = analysis.and_then(|a| a.run.devready.as_ref())
        && was != now
    {
        notes.push(format!(
            "DevReady classes changed since the run started: {} → {}",
            devready_source(was),
            devready_source(now)
        ));
    }
    notes
}

/// The TUI's observer: every record and write, forwarded.
fn forward(tx: Sender<Msg>) -> Observer {
    Box::new(move |seam| {
        let msg = match seam {
            Seam::Appended(record) => RunMsg::Record(record.clone()),
            Seam::Wrote(n) => RunMsg::Wrote(n),
        };
        let _ = tx.send(Msg::Run(msg));
    })
}
```

**Step 2 — verify**

Targeted: the journal records, the runner at and away from the root, and the CLI dry runs:

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; cargo test -p planrun-exec --lib journal; if ($LASTEXITCODE -eq 0) { cargo test -p planrun-exec --test runner repo_class }; if ($LASTEXITCODE -eq 0) { cargo test -p planrun-cli --test dry_run }
```

Expected (exit code 0; summary lines):

```text
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 92 filtered out; finished in …s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 13 filtered out; finished in …s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
```

Gate:

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; cargo fmt --check; if ($LASTEXITCODE -eq 0) { cargo clippy --all-targets -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo clippy -p planrun-cli --all-targets --features e2e -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo test }; if ($LASTEXITCODE -eq 0) { cargo test -p planrun-cli --features e2e --test run }; $gate = $LASTEXITCODE; "gate exit code: $gate"
```

Expected (exit code 0; summary lines):

```text
gate exit code: 0
```

**Step 3 — commit**

Only the task's paths are staged, only when the gate's exit code above was 0, and only when every staged file is the verified one. `git status --porcelain` prints nothing after it:

```powershell
if ($gate -ne 0) { "the gate failed (exit code $gate): fix the task before committing"; exit 1 }
git add -A -- crates/planrun-cli/src/dry_run.rs crates/planrun-cli/src/main.rs crates/planrun-cli/src/run.rs crates/planrun-cli/tests/dry_run.rs crates/planrun-cli/tests/snapshots/dry_run__dry_run_assay_style.snap crates/planrun-cli/tests/snapshots/dry_run__dry_run_create_exists.snap crates/planrun-cli/tests/snapshots/dry_run__dry_run_repo_classes.snap crates/planrun-exec/src/journal.rs crates/planrun-exec/src/journal_tests.rs crates/planrun-exec/src/policy/mod.rs crates/planrun-exec/src/policy/repo.rs crates/planrun-exec/src/policy/repo_tests.rs crates/planrun-exec/src/runner/mod.rs crates/planrun-exec/src/runner/resume.rs crates/planrun-exec/src/runner/script.rs crates/planrun-exec/src/runner/task.rs crates/planrun-exec/tests/resume.rs crates/planrun-exec/tests/runner.rs crates/planrun-tui/src/worker.rs
$verified = [ordered]@{
    'crates/planrun-cli/src/dry_run.rs' = '82da749661ac47b4085aef4ad760e7c1eeaa3de6'
    'crates/planrun-cli/src/main.rs' = 'c752ce7cd10fc70f1405f0562dd9664901bac838'
    'crates/planrun-cli/src/run.rs' = '1a6da2231a4c2a4d30f858e4eba66a961d794055'
    'crates/planrun-cli/tests/dry_run.rs' = '700c285afb9aa20d9f7b91277b27b5fa2792489c'
    'crates/planrun-cli/tests/snapshots/dry_run__dry_run_assay_style.snap' = 'fa42031049f4c08a33470d5cdc3b30b864078da4'
    'crates/planrun-cli/tests/snapshots/dry_run__dry_run_create_exists.snap' = '0f84bc07181df095a49e6cb5fe31526077a2c56d'
    'crates/planrun-cli/tests/snapshots/dry_run__dry_run_repo_classes.snap' = '36b1998865ff68e938455c7effa7ee5692fe95e6'
    'crates/planrun-exec/src/journal.rs' = '53d64c5fd5ce8e30bd0aea678ec343d95b1bce31'
    'crates/planrun-exec/src/journal_tests.rs' = '081ead1e2c440270ee3ecc17a88ddc6b29cd1cad'
    'crates/planrun-exec/src/policy/mod.rs' = '6ce7bbfadcb4140e7d370bf3977a608232352198'
    'crates/planrun-exec/src/policy/repo.rs' = '0917339ec4853a846ab5c2aa98ff129902746820'
    'crates/planrun-exec/src/policy/repo_tests.rs' = '842321ce43c96558956e47760f373a95907b402a'
    'crates/planrun-exec/src/runner/mod.rs' = '1bc7d11d6b5f04dad7bafc3dcb066671c20c0896'
    'crates/planrun-exec/src/runner/resume.rs' = '22bf0917cf15c82a3cce074fa88ab14f5d510f30'
    'crates/planrun-exec/src/runner/script.rs' = '3b531d03cba58f8ce57cd0140673c8d71a6ee178'
    'crates/planrun-exec/src/runner/task.rs' = '67e6506a324df27495616d942baca77c7da6a91a'
    'crates/planrun-exec/tests/resume.rs' = '82e9dbb7573bf4ab8bed1b4f59631f800ea9f884'
    'crates/planrun-exec/tests/runner.rs' = 'b46287ba7de25246a43c47158afe17799b71add4'
    'crates/planrun-tui/src/worker.rs' = '4961c25fd578fa1c7aeb8d71c91cc0ad80a012a0'
}
$differ = @($verified.Keys | Where-Object { (git rev-parse ":$_") -ne $verified[$_] })
if ($differ.Count -ne 0) { "staged files differ from the verified tree: $($differ -join ', ')"; exit 1 }
git commit -q -m "P11-T3: the runner, the journal and the CLI use the repo classes"
if ($LASTEXITCODE -ne 0) { exit 1 }
"committed P11-T3"
git status --porcelain
```

Expected (exit code 0; summary lines):

```text
committed P11-T3
```

### P11-T4: The TUI shows and uses the repo classes

**Goal:** Spec §6. The dry-run job, the preview and the run's worker look the repo classes up; DRY RUN and the run's console show `Repo classes: <key> (<n> entries)` or why there are none, the notes for inert entries and a changed source on resume; ACTION's class line names the entries (`Build · repo file: …`). One snapshot gains the DRY RUN line `Repo classes: none (no repo file)`; two unit tests cover the source and the class line.

**Files**

- Modify `crates/planrun-tui/src/app.rs`
- Modify `crates/planrun-tui/src/inspect.rs`
- Modify `crates/planrun-tui/src/inspect/draw.rs`
- Modify `crates/planrun-tui/src/jobs.rs`
- Modify `crates/planrun-tui/src/run.rs`
- Modify `crates/planrun-tui/src/worker.rs`
- Modify `crates/planrun-tui/tests/snapshots/inspect__inspect_shows_the_selected_patch_its_verdict_and_the_dry_run.snap`

Over 300 lines, so they come as exact diffs: `crates/planrun-tui/src/app.rs`, `crates/planrun-tui/src/inspect.rs`, `crates/planrun-tui/src/inspect/draw.rs`, `crates/planrun-tui/src/jobs.rs`, `crates/planrun-tui/src/run.rs`.

**Step 1 — write the files**

File `crates/planrun-tui/src/app.rs` (exact diff; save the block as `$env:TEMP\p11-t4-crates-planrun-tui-src-app-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/app.rs b/crates/planrun-tui/src/app.rs
index e49cff4..68c4782 100644
--- a/crates/planrun-tui/src/app.rs
+++ b/crates/planrun-tui/src/app.rs
@@ -249,6 +249,7 @@ impl App {
                 fingerprint,
                 result,
                 devready,
+                repo,
             } => {
                 let Some(inspect) = self.inspect.as_mut() else {
                     return Vec::new();
@@ -258,7 +259,7 @@ impl App {
                         Ok(dry) => Bg::Current(dry),
                         Err(e) => Bg::Failed(e),
                     };
-                    inspect.classifier = DefaultClassifier::new(devready);
+                    inspect.classifier = DefaultClassifier::with_repo(devready, repo);
                     inspect.classes_pending = false;
                 }
                 Vec::new()
@@ -308,7 +309,7 @@ impl App {
             return Vec::new();
         };
         match msg {
-            RunMsg::Started(devready) => run.started(devready),
+            RunMsg::Started(devready, repo) => run.started(devready, repo),
             RunMsg::Record(record) => {
                 if let Follow::Changes(task, paths) = run.record(now, &record) {
                     return vec![Effect::Job(Job::Changes { task, paths })];
```

File `crates/planrun-tui/src/inspect.rs` (exact diff; save the block as `$env:TEMP\p11-t4-crates-planrun-tui-src-inspect-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/inspect.rs b/crates/planrun-tui/src/inspect.rs
index 9a9d773..565ad96 100644
--- a/crates/planrun-tui/src/inspect.rs
+++ b/crates/planrun-tui/src/inspect.rs
@@ -12,7 +12,9 @@ use ratatui::layout::Rect;
 use ratatui::style::Style;
 
 use planrun_exec::finding::{Finding, Severity};
-use planrun_exec::policy::{Decision, DefaultClassifier, EffectsSource, Policy, PolicyClass};
+use planrun_exec::policy::{
+    Decision, DefaultClassifier, EffectsSource, Policy, PolicyClass, RepoSource,
+};
 use planrun_exec::preflight::{ActionReport, DryRun, Outcome};
 use planrun_model::{Action, ActionKind, PathOrigin, Plan, Shell};
 use planrun_parse::Parsed;
@@ -492,6 +494,9 @@ fn class_line(
             if !c.reasons.is_empty() {
                 text.push_str(": ");
                 text.push_str(&c.reasons.join("; "));
+            } else if !c.repo.is_empty() {
+                text.push_str(" · repo file: ");
+                text.push_str(&c.repo.join("; "));
             }
             (text, color)
         }
@@ -581,6 +586,18 @@ fn crumb_label(plan: &Plan, action: &Action) -> String {
     }
 }
 
+/// Where the repo file's classes came from, as the TUI shows it: the key and the number of
+/// entries, or why there are none (the CLI also names the file; D101).
+pub fn repo_source(source: &RepoSource) -> String {
+    match source {
+        RepoSource::Found { key, entries, .. } => {
+            let s = if *entries == 1 { "y" } else { "ies" };
+            format!("{key} ({entries} entr{s})")
+        }
+        missing => missing.to_string(),
+    }
+}
+
 /// Where DevReady's classes came from, as the TUI shows it: the version, or why there are none
 /// (the CLI also names the file; D100).
 pub fn devready_source(source: &EffectsSource) -> String {
@@ -589,3 +606,62 @@ pub fn devready_source(source: &EffectsSource) -> String {
         missing => missing.to_string(),
     }
 }
+
+#[cfg(test)]
+mod repo_tests {
+    //! D101 in Inspect: the source as the TUI shows it, and ACTION's class line naming the
+    //! entries that classed a script.
+
+    use std::sync::Arc;
+
+    use planrun_exec::policy::{DefaultClassifier, RepoClasses, RepoSource};
+    use planrun_parse::{Registry, parse_plan};
+
+    use super::{class_line, repo_source};
+    use crate::theme::Token;
+
+    const PLAN: &str = "# P
+
+### Task 1: t
+
+- [ ] **Step 1: s**
+
+Run: `pwsh -NoProfile -File t.ps1`
+Expected: passes
+
+## End
+";
+
+    #[test]
+    fn the_source_is_the_key_and_the_entries() {
+        let found = RepoSource::Found {
+            key: "github.com/renseck/greeter".to_owned(),
+            path: "C:/h/x.json".to_owned(),
+            entries: 1,
+        };
+        assert_eq!(repo_source(&found), "github.com/renseck/greeter (1 entry)");
+        let missing = RepoSource::Missing {
+            why: "no repo file".to_owned(),
+        };
+        assert_eq!(repo_source(&missing), "none (no repo file)");
+    }
+
+    #[test]
+    fn the_class_line_names_the_entry() {
+        let registry = Registry::with_builtins().unwrap_or_else(|e| panic!("{e}"));
+        let plan = parse_plan(&registry, "p.md", PLAN.as_bytes(), Some("superpowers"))
+            .unwrap_or_else(|d| panic!("{:?}", d.error_codes()))
+            .plan;
+        let text =
+            r#"{ "schema": 1, "key": "k", "classes": { "pwsh -NoProfile -File t.ps1": "build" } }"#;
+        let repo = RepoClasses::parse(text, "k.json", "k").unwrap_or_else(|e| panic!("{e}"));
+        let classifier = DefaultClassifier::with_repo(Arc::default(), Arc::new(repo));
+        let task = &plan.tasks[0];
+        let action = &task.steps[0].actions[0];
+        let (line, color) = class_line(&plan, task, action, &classifier, false);
+        assert_eq!(line, "Build · repo file: pwsh -NoProfile -File t.ps1");
+        assert_eq!(color, Token::Fg2);
+        let (bare, _) = class_line(&plan, task, action, &DefaultClassifier::default(), false);
+        assert_eq!(bare, "Destructive: `pwsh`");
+    }
+}
```

File `crates/planrun-tui/src/inspect/draw.rs` (exact diff; save the block as `$env:TEMP\p11-t4-crates-planrun-tui-src-inspect-draw-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/inspect/draw.rs b/crates/planrun-tui/src/inspect/draw.rs
index 0bc61fc..557ee65 100644
--- a/crates/planrun-tui/src/inspect/draw.rs
+++ b/crates/planrun-tui/src/inspect/draw.rs
@@ -413,6 +413,11 @@ impl Inspect {
         if has_pwsh_script(plan) {
             let source = devready_source(self.classifier.devready().source());
             lines.push(DryLine::Note(format!("DevReady classes: {source}")));
+            let repo = repo_source(self.classifier.repo().source());
+            lines.push(DryLine::Note(format!("Repo classes: {repo}")));
+            for entry in self.classifier.inert() {
+                lines.push(DryLine::Note(entry.ignored()));
+            }
         }
         lines
     }
```

File `crates/planrun-tui/src/jobs.rs` (exact diff; save the block as `$env:TEMP\p11-t4-crates-planrun-tui-src-jobs-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/jobs.rs b/crates/planrun-tui/src/jobs.rs
index ee41a0a..4af1551 100644
--- a/crates/planrun-tui/src/jobs.rs
+++ b/crates/planrun-tui/src/jobs.rs
@@ -8,15 +8,15 @@ use std::path::{Path, PathBuf};
 use std::sync::Arc;
 use std::time::UNIX_EPOCH;
 
-use planrun_exec::devready;
 use planrun_exec::discover::Discovery;
 use planrun_exec::journal::{self, End, Line, Record};
 use planrun_exec::lock;
-use planrun_exec::policy::{DefaultClassifier, DevReadyEffects};
+use planrun_exec::policy::{DefaultClassifier, DevReadyEffects, RepoClasses};
 use planrun_exec::preflight::{self, DryRun};
 use planrun_exec::runner::resume::analyse;
 use planrun_exec::shell::SessionConfig;
 use planrun_exec::workspace::Workspace;
+use planrun_exec::{devready, repo_file};
 use planrun_parse::{Parsed, Registry, Severity, parse_plan, source};
 
 /// What the TUI knows about the repository and itself, shared with every job.
@@ -306,6 +306,8 @@ pub enum Done {
         result: Result<DryRun, String>,
         /// DevReady's classes for the plan (D100), looked up with the dry run.
         devready: Arc<DevReadyEffects>,
+        /// The repo file's classes for the plan (D101), looked up with the dry run.
+        repo: Arc<RepoClasses>,
     },
 }
 
@@ -363,6 +365,7 @@ impl Job {
                     fingerprint,
                     result: Err(e),
                     devready: Arc::default(),
+                    repo: Arc::default(),
                 })
             }
         }
@@ -400,11 +403,13 @@ impl Job {
                     .and_then(|ws| preflight::dry_run(&ws, plan))
                     .map_err(|e| e.to_string());
                 let devready = devready::for_plan(plan, &ctx.session());
+                let repo = repo_file::for_plan(plan, &ctx.session());
                 Done::DryRun {
                     path,
                     fingerprint: plan.source.fingerprint.to_string(),
                     result,
                     devready,
+                    repo,
                 }
             }
         }
@@ -431,7 +436,10 @@ fn preview(
     let lines = journal::read(journal_path).map_err(|e| e.to_string())?;
     let analysis = analyse(&lines).ok_or_else(|| "the journal has no run".to_owned())?;
     let ws = Workspace::open(&ctx.root, ctx.env.clone()).map_err(|e| e.to_string())?;
-    let classifier = DefaultClassifier::new(devready::for_plan(&parsed.plan, &ctx.session()));
+    let classifier = DefaultClassifier::with_repo(
+        devready::for_plan(&parsed.plan, &ctx.session()),
+        repo_file::for_plan(&parsed.plan, &ctx.session()),
+    );
     let preview = planrun_exec::runner::preview::preview(&ws, &parsed.plan, &analysis, &classifier)
         .map_err(|e| e.to_string())?;
     let untracked = git_out(ctx, &["ls-files", "--others", "--exclude-standard"])
```

File `crates/planrun-tui/src/run.rs` (exact diff; save the block as `$env:TEMP\p11-t4-crates-planrun-tui-src-run-rs.patch`, outside the repository, then apply it):

```diff
diff --git a/crates/planrun-tui/src/run.rs b/crates/planrun-tui/src/run.rs
index 6d18734..ce9e890 100644
--- a/crates/planrun-tui/src/run.rs
+++ b/crates/planrun-tui/src/run.rs
@@ -15,7 +15,7 @@ use ratatui::layout::Rect;
 use ratatui::style::Style;
 
 use planrun_exec::journal::{At, Outcome, Record};
-use planrun_exec::policy::{DefaultClassifier, DevReadyEffects};
+use planrun_exec::policy::{DefaultClassifier, DevReadyEffects, RepoClasses};
 use planrun_exec::runner::Finished;
 use planrun_exec::shell::{OutLine, Stream};
 use planrun_exec::ui::{Question, Reply};
@@ -280,10 +280,10 @@ impl Run {
         });
     }
 
-    /// The run started, classifying with `devready`.
-    pub fn started(&mut self, devready: Arc<DevReadyEffects>) {
+    /// The run started, classifying with `devready` and `repo`.
+    pub fn started(&mut self, devready: Arc<DevReadyEffects>, repo: Arc<RepoClasses>) {
         self.phase = Phase::Executing;
-        self.classifier = DefaultClassifier::new(devready);
+        self.classifier = DefaultClassifier::with_repo(devready, repo);
     }
 
     /// The run ended.
```

File `crates/planrun-tui/src/worker.rs` (full contents):

```rust
//! The runner on its worker thread (decision D90). The runner stays synchronous: it reaches the
//! terminal only through the [`Ui`] here, whose `ask`, `shell`, `view` and `diff` are blocking
//! round trips to the render thread; `status` and `output` are sent and not waited on. The live
//! view comes from the journal: an observer, built on this thread (it is not `Send`), forwards
//! every record over the same channel.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};

use planrun_exec::journal::{self, Journal, Observer, Record, Seam};
use planrun_exec::lock;
use planrun_exec::policy::{DefaultClassifier, DevReadyEffects, Policy, PolicyClass, RepoClasses};
use planrun_exec::runner::resume::{Analysis, analyse};
use planrun_exec::runner::{Finished, RunConfig, Runner};
use planrun_exec::shell::{OutLine, SessionConfig};
use planrun_exec::ui::{Position, Question, Reply, Ui};
use planrun_exec::workspace::Workspace;
use planrun_exec::{devready, repo_file};
use planrun_parse::Parsed;

use crate::app::Msg;
use crate::inspect::{devready_source, repo_source};
use crate::jobs::Context;

/// Builds an extra journal observer on the worker thread (the tests' crash seam, D93).
pub type ObserverFactory = Box<dyn FnOnce() -> Observer + Send>;

/// What to run.
pub struct RunRequest {
    /// The plan file.
    pub path: PathBuf,
    /// Its parsed plan.
    pub parsed: Arc<Parsed>,
    /// `--auto`.
    pub auto: Vec<PolicyClass>,
    /// `--run-expected-failures`.
    pub expected: bool,
    /// The first task, by position.
    pub from: Option<usize>,
    /// Resume the journal's unfinished run instead of starting one.
    pub resume: bool,
    /// More journal observers, after the TUI's own.
    pub observers: Vec<ObserverFactory>,
}

/// What the worker tells the render thread.
pub enum RunMsg {
    /// The run took the lock and opened its journal; it classifies with these DevReady classes
    /// (D100) and repo classes (D101).
    Started(Arc<DevReadyEffects>, Arc<RepoClasses>),
    /// A journal record was appended.
    Record(Record),
    /// A step's commit wrote its n-th path.
    Wrote(usize),
    /// `Ui::status`.
    Status(String),
    /// `Ui::output`.
    Output(OutLine),
    /// `Ui::ask`: answer on the sender.
    Ask(Question, Sender<Reply>),
    /// `Ui::view`: show the action; reply when shown.
    View(Position, Sender<()>),
    /// `Ui::diff`: show the working tree's diff; reply when shown.
    Diff(Sender<()>),
    /// `Ui::shell`: run the `[o]` shell; reply when it exited.
    Shell(Sender<()>),
    /// The run ended, or could not start.
    Ended(Result<Finished, String>),
}

/// The [`Ui`] on the worker thread.
struct ChannelUi {
    tx: Sender<Msg>,
}

impl ChannelUi {
    fn send(&self, msg: RunMsg) {
        let _ = self.tx.send(Msg::Run(msg));
    }

    fn round_trip(&self, msg: impl FnOnce(Sender<()>) -> RunMsg) {
        let (tx, rx) = channel();
        self.send(msg(tx));
        let _ = rx.recv();
    }
}

impl Ui for ChannelUi {
    fn status(&mut self, line: &str) {
        self.send(RunMsg::Status(line.to_owned()));
    }

    fn output(&mut self, line: &OutLine) {
        self.send(RunMsg::Output(line.clone()));
    }

    fn ask(&mut self, question: &Question) -> Reply {
        let (tx, rx) = channel();
        self.send(RunMsg::Ask(question.clone(), tx));
        rx.recv()
            .unwrap_or_else(|_| Reply::Stop("the TUI closed before an answer".to_owned()))
    }

    fn view(&mut self, at: Position) {
        self.round_trip(|tx| RunMsg::View(at, tx));
    }

    fn diff(&mut self) {
        self.round_trip(RunMsg::Diff);
    }

    fn shell(&mut self) {
        self.round_trip(RunMsg::Shell);
    }
}

/// Starts `request` on a thread of its own; everything it has to say arrives as
/// [`Msg::Run`].
pub fn start(request: RunRequest, ctx: Arc<Context>, tx: Sender<Msg>) {
    std::thread::spawn(move || {
        let done = tx.clone();
        let result = catch_unwind(AssertUnwindSafe(|| run(request, &ctx, tx)));
        let ended = match result {
            Ok(ended) => ended,
            Err(payload) => Err(format!(
                "the run's thread panicked: {}",
                crate::jobs::panic_message(payload.as_ref())
            )),
        };
        let _ = done.send(Msg::Run(RunMsg::Ended(ended)));
    });
}

fn run(request: RunRequest, ctx: &Context, tx: Sender<Msg>) -> Result<Finished, String> {
    let ws = Workspace::open(&ctx.root, ctx.env.clone()).map_err(|e| e.to_string())?;
    let _lock = lock::acquire(&ctx.journal_dir()).map_err(|e| e.to_string())?;
    let stem = request
        .path
        .file_stem()
        .map_or_else(|| "plan".to_owned(), |s| s.to_string_lossy().into_owned());
    let path = journal::path_for(&ctx.git_dir, &stem);
    let plan_path = ctx.plan_path(&request.path);
    let lines = journal::read(&path).map_err(|e| e.to_string())?;
    if let Some(other) = lines.iter().find_map(|l| match &l.record {
        Record::Run { plan, .. } if *plan != plan_path => Some(plan.clone()),
        _ => None,
    }) {
        return Err(format!(
            "the journal {} belongs to the plan {other}: two plans share a file name",
            path.display()
        ));
    }
    let analysis = analyse(&lines).filter(|a| a.resumable());
    if analysis.is_some() && !request.resume {
        return Err("the plan has an unfinished run: resume it from History (F4)".to_owned());
    }
    if analysis.is_none() && request.resume {
        return Err("there is no unfinished run to resume".to_owned());
    }
    let mut journal = Journal::open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    journal.observe(forward(tx.clone()));
    for factory in request.observers {
        journal.observe(factory());
    }
    let policy = Policy::new(&request.auto, request.expected).map_err(|e| e.to_string())?;
    let session = SessionConfig {
        root: ws.root().to_path_buf(),
        ..ctx.session()
    };
    let devready = devready::for_plan(&request.parsed.plan, &session);
    let repo = repo_file::for_plan(&request.parsed.plan, &session);
    let mut notes = devready_notes(&request.parsed.plan, &devready, analysis.as_ref());
    notes.extend(repo_notes(
        &request.parsed.plan,
        &devready,
        &repo,
        analysis.as_ref(),
    ));
    let config = RunConfig {
        plan_path,
        policy,
        from: request.from,
        to: None,
        session,
        devready,
        repo,
    };
    let started = RunMsg::Started(config.devready.clone(), config.repo.clone());
    let _ = tx.send(Msg::Run(started));
    for note in notes {
        let _ = tx.send(Msg::Run(RunMsg::Status(note)));
    }
    let mut ui = ChannelUi { tx };
    let plan = &request.parsed.plan;
    let mut runner = Runner::new(plan, &ws, &mut journal, &mut ui, config);
    let finished = match &analysis {
        Some(analysis) => runner.resume(analysis),
        None => runner.run(),
    };
    finished.map_err(|e| e.to_string())
}

/// The console's lines about DevReady's classes (D100): where they came from, and whether a
/// resumed run started with others. None when the plan has no pwsh script.
fn devready_notes(
    plan: &planrun_model::Plan,
    devready: &DevReadyEffects,
    analysis: Option<&Analysis>,
) -> Vec<String> {
    if !devready::has_pwsh_script(plan) {
        return Vec::new();
    }
    let now = devready.source();
    let mut notes = vec![format!("DevReady classes: {}", devready_source(now))];
    if let Some(was) = analysis.and_then(|a| a.run.devready.as_ref())
        && was != now
    {
        notes.push(format!(
            "DevReady classes changed since the run started: {} → {}",
            devready_source(was),
            devready_source(now)
        ));
    }
    notes
}

/// The console's lines about the repo file's classes (D101): where they came from, every entry
/// that never matches, and whether a resumed run started with others. None when the plan has no
/// pwsh script.
fn repo_notes(
    plan: &planrun_model::Plan,
    devready: &Arc<DevReadyEffects>,
    repo: &Arc<RepoClasses>,
    analysis: Option<&Analysis>,
) -> Vec<String> {
    if !devready::has_pwsh_script(plan) {
        return Vec::new();
    }
    let now = repo.source();
    let mut notes = vec![format!("Repo classes: {}", repo_source(now))];
    let classifier = DefaultClassifier::with_repo(devready.clone(), repo.clone());
    notes.extend(classifier.inert().iter().map(|e| e.ignored()));
    if let Some(was) = analysis.and_then(|a| a.run.repo.as_ref())
        && was != now
    {
        notes.push(format!(
            "Repo classes changed since the run started: {} → {}",
            repo_source(was),
            repo_source(now)
        ));
    }
    notes
}

/// The TUI's observer: every record and write, forwarded.
fn forward(tx: Sender<Msg>) -> Observer {
    Box::new(move |seam| {
        let msg = match seam {
            Seam::Appended(record) => RunMsg::Record(record.clone()),
            Seam::Wrote(n) => RunMsg::Wrote(n),
        };
        let _ = tx.send(Msg::Run(msg));
    })
}
```

File `crates/planrun-tui/tests/snapshots/inspect__inspect_shows_the_selected_patch_its_verdict_and_the_dry_run.snap` (full contents):

```text
---
source: crates/planrun-tui/tests/inspect.rs
expression: screen(&mut core)
---
 0  PLANRUN   Plans  Plan  History   greeter › assay-style.md › P1-T1 › ± src/l…  INSPECT   policy default  dry run ✓ 4 ok
   0-0 fg/bg1, 1-7 fg/bg1 b, 8-9 fg/bg1, 10-16 fg3/bg1, 17-22 act/bg2 b, 23-31 fg3/bg1, 32-33 fg/bg1, 34-40 fg2/bg1, 41-43 fg3/bg1, 44-57 fg2/bg1, 58-60 fg3/bg1, 61-65 fg2/bg1, 66-68 fg3/bg1, 69-76 fg/bg1 b, 77-77 fg/bg1, 78-86 meta/bg1 b, 87-95 fg3/bg1, 96-102 fg/bg1 b, 103-112 fg3/bg1, 113-114 ok/bg1, 115-118 fg2/bg1, 119-119 fg/bg1
 1 ▎ PLAN  2 tasks                        ACTION  2 of 2 in step 1                                       assay-style.md:54
   0-0 act/sideband, 1-1 fg/sideband, 2-5 act/sideband b, 6-7 fg/sideband, 8-14 fg3/sideband, 15-35 fg/sideband, 36-36 fg/gut, 37-38 fg/bg1, 39-44 fg2/bg1 b, 45-46 fg/bg1, 47-62 fg3/bg1, 63-101 fg/bg1, 102-118 fg3/bg1, 119-119 fg/bg1
 2 
   0-35 fg/side, 36-36 fg/gut
 3  ✓ ▾ P1-T1 the greet module            ± APPLY PATCH  src/lib.rs
   0-0 fg/side, 1-1 ok/side b, 2-2 fg/side, 3-3 fg3/side b, 4-4 fg/side, 5-9 meta/side b, 10-10 fg/side, 11-26 fg/side b, 27-35 fg/side, 36-36 fg/gut, 39-39 fg2/bg0 b, 41-51 fg/bg0 b, 54-63 fg/bg0 b
 4  ✓   1 write the files
   0-0 fg/side, 1-1 ok/side b, 2-4 fg/side, 5-5 fg2/side, 6-6 fg/side, 7-21 fg2/side, 22-35 fg/side, 36-36 fg/gut
 5  ✓     + src/greet.rs                  class    Modify · in task scope (manifest: modify src/lib.rs)
   0-0 fg/side, 1-1 ok/side b, 2-6 fg/side, 7-7 fg3/side, 8-8 fg/side, 9-20 fg3/side, 21-35 fg/side, 36-36 fg/gut, 39-43 fg3/bg0, 48-99 fg2/bg0
 6 ▌✓     ± src/lib.rs                    policy   runs without asking: a file action inside the task's scope
   0-0 act/bg2, 1-1 ok/bg2 b, 2-6 fg/bg2, 7-7 fg/bg2 b, 8-8 fg/bg2, 9-18 fg/bg2 b, 19-35 fg/bg2, 36-36 fg/gut, 39-44 fg3/bg0, 48-105 fg2/bg0
 7  ·   2 verify                          dry run  ✓ aa80cf1 → 97bd92a · simulates cleanly
   0-0 fg/side, 1-1 fg3/side b, 2-4 fg/side, 5-5 fg2/side, 6-6 fg/side, 7-12 fg2/side, 13-35 fg/side, 36-36 fg/gut, 39-45 fg3/bg0, 48-48 ok/bg0, 50-86 fg2/bg0
 8  ·     $ cargo test greet       ask
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg3/side, 8-8 fg/side, 9-24 fg3/side, 25-31 fg/side, 32-34 fg2/side, 35-35 fg/side, 36-36 fg/gut
 9  ·     $ cargo test; $gate = $… ask    src/lib.rs  +2 −1     PLANNED                                          unified
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg3/side, 8-8 fg/side, 9-30 fg3/side, 31-31 fg/side, 32-34 fg2/side, 35-35 fg/side, 36-36 fg/gut, 38-38 fg/bg1, 39-48 fg/bg1 b, 49-50 fg/bg1, 51-55 fg2/bg1, 56-59 fg/bg1, 60-68 fg2/bg2 b, 69-109 fg/bg1, 110-116 fg3/bg1, 117-118 fg/bg1
10  ·   3 commit                                    @@ -1,8 +1,9 @@
   0-0 fg/side, 1-1 fg3/side b, 2-4 fg/side, 5-5 fg2/side, 6-6 fg/side, 7-12 fg2/side, 13-35 fg/side, 36-36 fg/gut, 49-63 fg3/bg0
11  ·     ⊙ commit                           1    1   //! A tiny fixture crate for the planrun corpus.
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg3/side, 8-8 fg/side, 9-14 fg3/side, 15-35 fg/side, 36-36 fg/gut, 39-42 fg3/bg0, 44-47 fg3/bg0, 49-49 fg3/bg0, 51-98 fg2/bg0
12                                           2    2
   0-35 fg/side, 36-36 fg/gut, 39-42 fg3/bg0, 44-47 fg3/bg0, 49-49 fg3/bg0
13  ✓ ▾ P1-T2 re-export greeting, re…             3 + pub mod greet;
   0-0 fg/side, 1-1 ok/side b, 2-2 fg/side, 3-3 fg3/side b, 4-4 fg/side, 5-9 meta/side b, 10-10 fg/side, 11-33 fg/side b, 34-35 fg/side, 36-36 fg/gut, 38-38 fg/addbg, 39-42 fg3/addbg, 43-43 fg/addbg, 44-47 fg3/addbg, 48-48 fg/addbg, 49-49 ok/addbg b, 50-118 fg/addbg
14  ·   ·                                    3    4   pub mod old;
   0-0 fg/side, 1-1 fg3/side b, 2-4 fg/side, 5-5 fg2/side, 6-35 fg/side, 36-36 fg/gut, 39-42 fg3/bg0, 44-47 fg3/bg0, 49-49 fg3/bg0, 51-62 fg2/bg0
15  ·     ∗ docs/modules.txt                 4    5
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg3/side, 8-8 fg/side, 9-24 fg3/side, 25-35 fg/side, 36-36 fg/gut, 39-42 fg3/bg0, 44-47 fg3/bg0, 49-49 fg3/bg0
16  ✓   1 write the files                    5    6   /// The greeting for `name`.
   0-0 fg/side, 1-1 ok/side b, 2-4 fg/side, 5-5 fg2/side, 6-6 fg/side, 7-21 fg2/side, 22-35 fg/side, 36-36 fg/gut, 39-42 fg3/bg0, 44-47 fg3/bg0, 49-49 fg3/bg0, 51-78 fg2/bg0
17  ✓     ± src/lib.rs                       6    7   pub fn greeting(name: &str) -> String {
   0-0 fg/side, 1-1 ok/side b, 2-6 fg/side, 7-7 fg3/side, 8-8 fg/side, 9-18 fg3/side, 19-35 fg/side, 36-36 fg/gut, 39-42 fg3/bg0, 44-47 fg3/bg0, 49-49 fg3/bg0, 51-89 fg2/bg0
18  ✓     − src/old.rs                       7      -     old::legacy_greeting(name)
   0-0 fg/side, 1-1 ok/side b, 2-6 fg/side, 7-7 fg3/side, 8-8 fg/side, 9-18 fg3/side, 19-35 fg/side, 36-36 fg/gut, 38-38 fg/delbg, 39-42 fg3/delbg, 43-43 fg/delbg, 44-47 fg3/delbg, 48-48 fg/delbg, 49-49 err/delbg b, 50-118 fg/delbg
19  ·     ∗ docs/modules.txt
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg3/side, 8-8 fg/side, 9-24 fg3/side, 25-35 fg/side, 36-119 fg/gut
20  ·   2 verify                          DRY RUN  advisory · preflight decides at run time                            ✓ 4
   0-0 fg/side, 1-1 fg3/side b, 2-4 fg/side, 5-5 fg2/side, 6-6 fg/side, 7-12 fg2/side, 13-35 fg/side, 36-36 fg/gut, 37-38 fg/wellband, 39-45 fg2/wellband b, 46-47 fg/wellband, 48-87 fg3/wellband, 88-115 fg/wellband, 116-118 ok/wellband, 119-119 fg/wellband
21  ·     $ New-Item -ItemType Di… ask
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg3/side, 8-8 fg/side, 9-30 fg3/side, 31-31 fg/side, 32-34 fg2/side, 35-35 fg/side, 36-36 fg/gut, 37-119 fg/well
22  ·     $ cargo test; $gate = $… ask   NEEDS YOU ───────────────────────────────────────────────────────────────────────
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg3/side, 8-8 fg/side, 9-30 fg3/side, 31-31 fg/side, 32-34 fg2/side, 35-35 fg/side, 36-36 fg/gut, 37-37 fg/well, 38-46 fg3/well b, 47-47 fg/well, 48-118 rule/well, 119-119 fg/well
23  ·   3 commit                          ◆ P1-T1  $ cargo test greet                 would ask (Build)
   0-0 fg/side, 1-1 fg3/side b, 2-4 fg/side, 5-5 fg2/side, 6-6 fg/side, 7-12 fg2/side, 13-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 warn/well b, 40-40 fg/well, 41-45 meta/well, 46-82 fg/well, 83-99 fg2/well, 100-119 fg/well
24  ·     ⊙ commit                        ◆ P1-T1  $ cargo test; $gate = $LASTEXITCO… would ask (Build)
   0-0 fg/side, 1-1 fg3/side b, 2-6 fg/side, 7-7 fg3/side, 8-8 fg/side, 9-14 fg3/side, 15-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 warn/well b, 40-40 fg/well, 41-45 meta/well, 46-82 fg/well, 83-99 fg2/well, 100-119 fg/well
25                                        ◆ P1-T1  ⊙ commit                           would ask (Modify)
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 warn/well b, 40-40 fg/well, 41-45 meta/well, 46-82 fg/well, 83-100 fg2/well, 101-119 fg/well
26                                        ◆ P1-T2  $ New-Item -ItemType Directory -F… would ask (Modify)
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 warn/well b, 40-40 fg/well, 41-45 meta/well, 46-82 fg/well, 83-100 fg2/well, 101-119 fg/well
27                                        ◆ P1-T2  $ cargo test; $gate = $LASTEXITCO… would ask (Build)
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 warn/well b, 40-40 fg/well, 41-45 meta/well, 46-82 fg/well, 83-99 fg2/well, 100-119 fg/well
28                                        ◆ P1-T2  ⊙ commit                           would ask (Modify)
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-39 warn/well b, 40-40 fg/well, 41-45 meta/well, 46-82 fg/well, 83-100 fg2/well, 101-119 fg/well
29                                        ✓ 4 simulate cleanly · 2 not simulated · no dirt in the plan's paths
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-58 ok/well, 59-79 fg3/well, 80-106 fg2/well, 107-119 fg/well
30                                        DevReady classes: 0.0.0-fixture
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-69 fg3/well, 70-119 fg/well
31                                        Repo classes: none (no repo file)
   0-35 fg/side, 36-36 fg/gut, 37-38 fg/well, 39-71 fg3/well, 72-119 fg/well
32 
   0-35 fg/side, 36-36 fg/gut, 37-119 fg/well
33 
   0-35 fg/side, 36-36 fg/gut, 37-119 fg/well
34 
   0-35 fg/side, 36-36 fg/gut, 37-119 fg/well
35  R run with this policy   shift+R from this task   a policy…   enter fold   tab panel   ? all keys        planrun 0.1.0
   0-0 fg/bg1, 1-1 fg/bg1 b, 2-2 fg/bg1, 3-22 fg3/bg1, 23-25 fg/bg1, 26-32 fg/bg1 b, 33-33 fg/bg1, 34-47 fg3/bg1, 48-50 fg/bg1, 51-51 fg/bg1 b, 52-52 fg/bg1, 53-59 fg3/bg1, 60-62 fg/bg1, 63-67 fg/bg1 b, 68-68 fg/bg1, 69-72 fg3/bg1, 73-75 fg/bg1, 76-78 fg/bg1 b, 79-79 fg/bg1, 80-84 fg3/bg1, 85-87 fg/bg1, 88-88 fg/bg1 b, 89-89 fg/bg1, 90-97 fg3/bg1, 98-105 fg/bg1, 106-118 fg3/bg1, 119-119 fg/bg1
```

**Step 2 — verify**

Targeted: the new unit tests and Inspect's snapshots:

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; cargo test -p planrun-tui --lib repo_tests; if ($LASTEXITCODE -eq 0) { cargo test -p planrun-tui --test inspect }
```

Expected (exit code 0; summary lines):

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 25 filtered out; finished in …s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
```

Gate:

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; cargo fmt --check; if ($LASTEXITCODE -eq 0) { cargo clippy --all-targets -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo clippy -p planrun-cli --all-targets --features e2e -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo test }; if ($LASTEXITCODE -eq 0) { cargo test -p planrun-cli --features e2e --test run }; $gate = $LASTEXITCODE; "gate exit code: $gate"
```

Expected (exit code 0; summary lines):

```text
gate exit code: 0
```

**Step 3 — commit**

Only the task's paths are staged, only when the gate's exit code above was 0, and only when every staged file is the verified one. `git status --porcelain` prints nothing after it:

```powershell
if ($gate -ne 0) { "the gate failed (exit code $gate): fix the task before committing"; exit 1 }
git add -A -- crates/planrun-tui/src/app.rs crates/planrun-tui/src/inspect.rs crates/planrun-tui/src/inspect/draw.rs crates/planrun-tui/src/jobs.rs crates/planrun-tui/src/run.rs crates/planrun-tui/src/worker.rs crates/planrun-tui/tests/snapshots/inspect__inspect_shows_the_selected_patch_its_verdict_and_the_dry_run.snap
$verified = [ordered]@{
    'crates/planrun-tui/src/app.rs' = '68c4782b7d2e6ff7613342bb4e995c76d2edbc27'
    'crates/planrun-tui/src/inspect.rs' = '565ad9658ea10780b44ddd86e497d5b27f192526'
    'crates/planrun-tui/src/inspect/draw.rs' = '557ee65e97dce2472a5fb3df68f3a6e4f8b2f6bb'
    'crates/planrun-tui/src/jobs.rs' = '4af1551167068060f752e7c3feaa05780966ea21'
    'crates/planrun-tui/src/run.rs' = 'ce9e89008a2567198f12b589a9910206f322582f'
    'crates/planrun-tui/src/worker.rs' = '9fbb068ca9497294698c647005d4f80a2f17ddfc'
    'crates/planrun-tui/tests/snapshots/inspect__inspect_shows_the_selected_patch_its_verdict_and_the_dry_run.snap' = '1c5dce2cf51d1f167da5a71f31c0cf8fd652d9b3'
}
$differ = @($verified.Keys | Where-Object { (git rev-parse ":$_") -ne $verified[$_] })
if ($differ.Count -ne 0) { "staged files differ from the verified tree: $($differ -join ', ')"; exit 1 }
git commit -q -m "P11-T4: the TUI shows and uses the repo classes"
if ($LASTEXITCODE -ne 0) { exit 1 }
"committed P11-T4"
git status --porcelain
```

Expected (exit code 0; summary lines):

```text
committed P11-T4
```

### P11-T5: D101, the architecture and the roadmap; planrun 0.3.0

**Goal:** Spec §13 and §14. `docs/decisions.md` gains D101 and notes on D68, D72 and D100; architecture §6.5 a paragraph on the repo classes; the roadmap P11; CLAUDE.md the module and the vendored vectors; the workspace version 0.3.0 (`Cargo.toml`, `Cargo.lock`). The release follows the plan (After P11-T5).

**Files**

- Modify `CLAUDE.md`
- Modify `Cargo.lock`
- Modify `Cargo.toml`
- Modify `docs/architecture.md`
- Modify `docs/decisions.md`
- Modify `docs/roadmap.md`

Over 300 lines, so they come as exact diffs: `Cargo.lock`, `docs/architecture.md`, `docs/decisions.md`.

**Step 1 — write the files**

File `CLAUDE.md` (full contents):

````markdown
# planrun

A Rust CLI that executes structured Markdown implementation plans against a git repository, task by
task, step by step: exactly what the plan says, nothing more. It is not an agent. Read
`docs/architecture.md` before changing code; `docs/decisions.md` holds the rules below with their
reasons (cited as `D<n>`).

## Priorities (D1, D25)

Correctness > maintainability/extensibility > execution speed > low memory > predictability.
When two of these conflict, the earlier one wins. Speed means no wasted process starts or repeated
reads; don't optimize I/O speculatively (cargo/npm dominate wall time).

## Layout

```
crates/planrun-model   the IR: Plan, Task, Step, Action, Span/TextRef, RepoPath, PathOrigin,
                       ManifestPath/PathPattern,
                       AbbrevBlobId
crates/planrun-parse   Markdown → IR: source, document, format, spec, registry, outline,
                       manifest, recognizer, recognize, kinds/ (one file per recognizer kind),
                       patch, check, diagnostic
crates/planrun-exec    IR → effects: git, workspace, eol, tree, handler, transaction,
                       preflight, finding (P3); shell/ (sessions, kill.rs: the only unsafe
                       code), expect, policy/ (classifier, decisions; devready: DevReady's
                       classes, P10) (P4); journal, lock,
                       done, ui, runner/ (tasks, scripts, sessions, gate, resume) (P5);
                       lock.live, runner/preview (P6b); discover (P7: format specs, plan
                       globs, plan names); devready (P10: the probe for DevReady's
                       effects file); repo_file (P11: Rens' DevReady repo file, its key
                       and name; policy/repo: its classes, D101)
crates/planrun-cli     the `planrun` binary: check, show (view, render), run (dry_run, run,
                       ui: line prompts), resume, status, update (P6a, D83), tui, list (P7);
                       the `e2e` test feature (e2e.rs)
crates/planrun-tui     the TUI (P6c, docs/tui-design.md): app, driver, terminal, jobs,
                       worker (the runner's thread and its Ui); views plans, inspect, run,
                       dock, history, preview, palette, help; theme, glyph, draw, chrome,
                       tree, diff, grid (snapshots); README.md: the manual check list
formats/*.toml         built-in plan formats (embedded): assay, superpowers, before-after; the
                       file name is the format id
docs/                  architecture, plan-grammar, extending, decisions, roadmap,
                       tui-design, plans/, handovers/ (one per finished phase)
tests/corpus/          synthetic/ (one plan per format), invalid/ (one error each), local/ (private)
tests/fixtures/greeter the repo the synthetic assay plan applies to
tests/support          fixture.rs: a temporary git copy of the greeter fixture, included
                       with #[path] by the exec and cli tests
scripts/               install.ps1, install.sh (release or --from-source, D83); unplus.ps1
.github/workflows/     ci.yml (the gate on Windows and Linux), release.yml (on a v*.*.* tag)
```

## Hard rules

1. **planrun-parse never executes and never touches the repository. planrun-exec never depends on
   planrun-parse** (D2). Don't add a dependency that crosses these lines.
2. **No partial plans** (D3). Any error means no `Plan`, nothing runs.
3. **Nothing is dropped.** Every block of a task becomes an action, `Note` or `Manual` (D21). Once
   a recognizer's distinctive lead matched, a broken idiom is a `Malformed` error, never a
   fallback.
4. **The action set is closed** (D4). New plan wording maps onto existing actions. Adding an
   `ActionKind` follows docs/extending.md §4, all in one change, and only with Rens' agreement.
5. **New plan styles are data first** (D8): a TOML spec, then a recognizer kind, then a hand-written
   `Format`, in that order of preference (docs/extending.md).
6. **Paths in actions are `RepoPath`** (D7). Nothing outside the repository is written except
   `.git/planrun/` and the OS temp directory. The working tree gets only what the plan writes.
7. **Patches go through `git apply`** with exact context (D20). No fuzz, no `similar`-based
   patching.
8. **Prose never passes a script on its own** (D11); expected failures are skipped by default (D12).
9. **No new dependency without a line in docs/decisions.md D9.**
10. **Real plans stay in `tests/corpus/local/`** (git-ignored, D16). Never copy their content into
    committed files, tests, snapshots, docs or commit messages. Synthetic plans only.

## Commands

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo test -- --ignored local_corpus      # parses the private real plans, when present
cargo test -p planrun-cli --test local_classes -- --ignored --nocapture   # their script classes
cargo test -p planrun-exec --test local_devready_effects -- --ignored --nocapture   # ../DevReady's file
cargo clippy -p planrun-cli --all-targets --features e2e -- -D warnings
cargo test -p planrun-cli --features e2e --test run   # the end-to-end runs (D82)
cargo run -p planrun-cli -- check tests/corpus/synthetic/assay-style.md
```

The gate for every task is fmt, clippy (warnings are errors) and test, each also with the `e2e`
feature of planrun-cli (D82).

## Code conventions

- Library code: no `unwrap`/`expect` (clippy warns; the gate fails). Tests may use
  `unwrap_or_else(|e| panic!("{e}"))`.
- Every public item has a doc comment (`missing_docs` warns).
- Diagnostics have a stable kebab-case `code`; tests pin codes, snapshots pin messages.
- Text from the plan is a `TextRef`, never a copied `String`, except `TextRef::Owned` where the
  source isn't contiguous.
- Prefer enums over strings, traits for extension points, composition over deep generic layering.
- Keep functions flat: guard clauses and early returns, at most three levels of nesting.
- Recognizers are pure; parameters are validated when a spec loads, not when a plan is parsed.

## Tests

- Unit tests sit next to the code (`mod tests`), or in `<module>_tests.rs` once a file passes
  ~400 lines.
- `insta` snapshots for IR and CLI output. A changed snapshot is a review item: explain it in the
  commit, never re-pin by reflex.
- Adding a check rule adds a file to `tests/corpus/invalid/`. Adding a format adds a plan to
  `tests/corpus/synthetic/` with its snapshot.
- Execution tests run on a temporary copy of `tests/fixtures/greeter` (`git init` in the copy),
  never on this repository: `tests/support/fixture.rs` makes one under the OS temp directory,
  with an environment that keeps the user's git configuration out, and DevReady's effects file
  and repo files out (`PLANRUN_DEVREADY_EFFECTS`, `DEVREADY_REPOS_DIR`). A test keeps its state in
  its fixture (git config, the shells' `XDG_CACHE_HOME`), never in the runner's home or in
  state shared with parallel tests (D99): Linux CI runs them concurrently and fast. Exec tests
  build the IR by hand (`crates/planrun-exec/tests/support/ir.rs`, D2); tests that need a
  parsed plan live in planrun-cli.
- Shell tests (`crates/planrun-exec/tests/shell.rs`) skip a missing shell with a message;
  `PLANRUN_REQUIRE_SHELLS=1` makes it a failure, and every plan's verification sets it (D63).
- Runner tests (`crates/planrun-exec/tests/runner.rs`, `resume.rs`) drive the runner with a
  scripted `Ui` and crash it from the journal's observer; the binary's end-to-end runs are
  `crates/planrun-cli/tests/run.rs`, behind the `e2e` feature (D82).
- Table tests (classifier, matcher) keep their rows on one line each under `#[rustfmt::skip]`.
- `tests/fixtures/devready-repo-vectors.json` is DevReady's `docs/design/repo-vectors.json`,
  vendored (D101): never edit it; copy DevReady's over it and update `VECTORS_SHA256` in
  `crates/planrun-exec/src/repo_file_tests.rs`. Without a sibling `../DevReady` that has the file,
  the drift test prints `SKIPPED:`.

## Docs stay in step

- A changed decision: a new `D<n>` in docs/decisions.md that supersedes the old one.
- A changed spec schema: `spec.rs`, docs/extending.md §2 and `formats/*.toml` together (the
  `spec_files` test checks the files).
- A new recognizer kind: docs/extending.md §3.
- A new format: docs/plan-grammar.md.

## Working with Rens

- Workflow: brainstorm → design spec → implementation plan (`docs/plans/`, assay format, see
  `docs/plans/README.md`) → execution. Propose before making non-trivial edits; stop after writing
  a plan.
- Direct, technically precise; no flattery. Put review text and anything meant to be pasted in
  code blocks.
- Rens works on Windows with PowerShell 7. Commands in plans are PowerShell 7.
- Rulings relayed from a review seat (another Claude session with less context) are checked
  against the code and the plans before acting. Where one rests on a wrong premise, keep the
  correct position and state the evidence (file, task, what the plan says) in the plan's
  stated decisions or the reply, so a further review can settle it.
- One commit per task, message `P<N>-T<n>: <title>`. Don't push.
- When a phase is done, write a handover for the next session:
  `docs/handovers/YYYY-MM-DD-p<N>-to-p<N+1>.md` (state, what the phase built, open items, notes
  for the next phase, how plans are verified). A new session starts from the latest one.
  
````

File `Cargo.lock` (exact diff; save the block as `$env:TEMP\p11-t5-Cargo-lock.patch`, outside the repository, then apply it):

```diff
diff --git a/Cargo.lock b/Cargo.lock
index ea880dc..23137b2 100644
--- a/Cargo.lock
+++ b/Cargo.lock
@@ -681,7 +681,7 @@ dependencies = [
 
 [[package]]
 name = "planrun-cli"
-version = "0.2.3"
+version = "0.3.0"
 dependencies = [
  "annotate-snippets",
  "clap",
@@ -696,7 +696,7 @@ dependencies = [
 
 [[package]]
 name = "planrun-exec"
-version = "0.2.3"
+version = "0.3.0"
 dependencies = [
  "planrun-model",
  "serde",
@@ -709,7 +709,7 @@ dependencies = [
 
 [[package]]
 name = "planrun-model"
-version = "0.2.3"
+version = "0.3.0"
 dependencies = [
  "serde",
  "thiserror",
@@ -717,7 +717,7 @@ dependencies = [
 
 [[package]]
 name = "planrun-parse"
-version = "0.2.3"
+version = "0.3.0"
 dependencies = [
  "insta",
  "planrun-model",
@@ -732,7 +732,7 @@ dependencies = [
 
 [[package]]
 name = "planrun-tui"
-version = "0.2.3"
+version = "0.3.0"
 dependencies = [
  "insta",
  "planrun-exec",
```

File `Cargo.toml` (full contents):

```toml
[workspace]
resolver = "3"
members = ["crates/*"]
# The fixture repos are inputs of the tests, not workspace members.
exclude = ["tests/fixtures"]

[workspace.package]
version = "0.3.0"
edition = "2024"
license = "MIT"
publish = false

[workspace.dependencies]
planrun-model = { path = "crates/planrun-model" }
planrun-parse = { path = "crates/planrun-parse" }
planrun-exec = { path = "crates/planrun-exec" }
planrun-tui = { path = "crates/planrun-tui" }

# Each dependency is justified in docs/decisions.md (D9). Add none without a line there.
annotate-snippets = "0.12"
clap = { version = "4.6", features = ["derive"] }
insta = { version = "1.49", features = ["yaml"] }
pulldown-cmark = { version = "0.13", default-features = false }
# The TUI's terminal comes through ratatui's re-export (`ratatui::crossterm`, crossterm 0.29),
# so the two never disagree on a version (D92).
ratatui = { version = "0.30.2", default-features = false, features = ["crossterm"] }
regex = "1.13"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
sha1_smol = "1.0"
sha2 = "0.11"
similar = "3.2"
thiserror = "2.0"
toml = "1.2"
unicode-width = "0.2.3"

[workspace.lints.rust]
unsafe_code = "deny"
missing_docs = "warn"

[workspace.lints.clippy]
all = { level = "warn", priority = -1 }
unwrap_used = "warn"
expect_used = "warn"
undocumented_unsafe_blocks = "deny"
```

File `docs/architecture.md` (exact diff; save the block as `$env:TEMP\p11-t5-docs-architecture-md.patch`, outside the repository, then apply it):

```diff
diff --git a/docs/architecture.md b/docs/architecture.md
index e5b4787..f0c865f 100644
--- a/docs/architecture.md
+++ b/docs/architecture.md
@@ -378,6 +378,15 @@ above and the Destructive-on-purpose list), so it only classes names planrun doe
 Without a usable file every DevReady call is unknown. The dry run, `run`, `resume` and the TUI
 name the source; the journal's `run` record keeps it.
 
+Rens' DevReady repo file classes a repository's own scripts (D101): `repo_file::for_plan` finds
+`~/.devready/repos/<name>.json` from the origin's key (no pwsh; `DEVREADY_REPOS_DIR` replaces the
+folder), and `DefaultClassifier::with_repo` carries its `classes`. An entry applies only to the
+exact command: `pwsh`/`powershell -NoProfile -File <relative path> <literal args>` just before
+the Destructive-on-purpose list, and a command that would otherwise be unknown after DevReady's
+file. A script that changes location, a block whose session is not at the root, and bash
+scripts get no repo classes. The dry run marks each step an entry lowered (`repo file`); the
+journal keeps the source and the entries.
+
 | Class | Examples |
 |---|---|
 | Read | `git status`, `diff`, `log`, `show`, `branch` (listing), `rev-parse`; `rg`; `Get-Content`, `Get-ChildItem`, `Select-String`, `Test-Path`, `Sort-Object`, `ConvertFrom-Json`, `Set-Location`; bash `cat`, `ls`, `head`, `grep`, `echo`, `test`; `replace … -DryRun`; DevReady functions whose effects are `read`, and any with its preview switch |
```

File `docs/decisions.md` (exact diff; save the block as `$env:TEMP\p11-t5-docs-decisions-md.patch`, outside the repository, then apply it):

```diff
diff --git a/docs/decisions.md b/docs/decisions.md
index ed16066..0fcf07c 100644
--- a/docs/decisions.md
+++ b/docs/decisions.md
@@ -877,8 +877,8 @@ per format. The tables are Rust constants in `crates/planrun-exec/src/policy/hea
 - The local plans' scripts are classified by an ignored test in planrun-cli
   (`local_classes`), whose output stays in the terminal (D16).
 
-Amended by D72 (sed; xtask and repository scripts stay Destructive) and D100 (DevReady
-classes from the installed module).
+Amended by D72 (sed; xtask and repository scripts stay Destructive), D100 (DevReady
+classes from the installed module) and D101 (repo-file classes for exact repo-script commands).
 
 ## D69 `--auto`, and what P4 decides for P5
 
@@ -950,7 +950,8 @@ Amends D68.
   can do anything, deploys and releases included. Under `--auto modify` either would run
   unasked. D13 holds: a command whose effect the tables do not know is Destructive. In the six
   local plans these two account for 49 of the Destructive reasons; the question goes to the P6
-  handover with the dogfooding data.
+  handover with the dogfooding data. Amended by D101: Rens' repo file may class an exact
+  `pwsh -NoProfile -File <relative path>` line of one repository.
 
 ## D73 Interrupts and timeouts
 
@@ -1611,3 +1612,59 @@ so a DevReady release needs no step in planrun.
   script block.
 - Behaviour change against the 1.19.1 table: `depsclean -DryRun`, `dprune -DryRun`,
   `gprune -DryRun`, `jqpath` and `sha256` are Read.
+
+Amended by D101: Rens' repo file classes the exact `pwsh -NoProfile -File` form of a named head,
+and unknown commands after this file.
+
+## D101 Repo-file classes for exact repo-script commands
+
+Amends D68 (nested shells), D72 (repository scripts stay Destructive) and D100 (the built-in
+tables come first). Design: DevReady's `docs/superpowers/specs/2026-12-05-repo-classes-design.md`;
+the file's contract: DevReady's `docs/design/repo.md`. In the 19 journals of DevReady, the
+marketplace and planrun (2026-11-26 to 2026-12-04), all 160 typed-yes actions were Destructive,
+206 times for `pwsh` and 88 for `powershell`: a repository's own suites and generator.
+
+- **The file.** Rens' DevReady repo file, `~/.devready/repos/<name>.json`, local and never part
+  of a clone. Its optional `classes` maps an exact command (an *entry*) to `read`, `build`,
+  `modify` or `destructive`. A loosening is Rens' explicit choice for one repository.
+- **Two slots, nothing else** (`heads::pwsh`). An entry in the pwsh form, `pwsh`/`powershell
+  -NoProfile -File <relative path> [literal args]`, is checked just before the
+  `PWSH_DESTRUCTIVE` arm; an entry in the command form, only where the verdict would be
+  `unknown command`, after DevReady's file. Every other named head keeps its class: no entry
+  reaches git, cargo, `Remove-Item`, `Import-Module`, `Invoke-Expression`, a DevReady function the
+  effects file lists, or any other command the tables name. Such an entry is inert: it loads,
+  never matches, and the dry run, `run`, `resume` and the TUI note it.
+- **Exact match.** Every word literal (no variable, subexpression or splat), as many words; a
+  word is a parameter when it is bare and starts with `-`, and the kinds agree word by word;
+  parameters compare ignoring case and in full (no prefix, no `:value`); the pwsh form's path
+  with `\` and `/` as one; every other value exactly (`'03-*'` and `03-*` are one value). A path-
+  qualified head never gets here (D68). Bash scripts never use repo classes.
+- **Location.** An entry's path is relative to the root, so the repo classes are off for a
+  script that holds `Set-Location`, `Push-Location`, `Pop-Location` or an alias of them
+  (reason `repo classes off: the script changes location`), and for a block whose session's
+  working directory is not the root (the runner checks the last sentinel's directory; reason
+  `repo classes off: the session is not at the repository root`). The dry run assumes the root,
+  as it assumes scripts change no files.
+- **Finding the file** (`repo_file`), each time a plan with a pwsh script is looked at, without
+  pwsh: the key from `git config --get remote.origin.url` normalised as DevReady's repo.md says,
+  or `path:` and the main work tree's root (`rev-parse --git-common-dir`); the name from the key
+  (`path:` keys: `path_` and 16 hex of the SHA-256, so planrun-exec takes the workspace's `sha2`,
+  D9); the folder `DEVREADY_REPOS_DIR`, else `~/.devready/repos`. What planrun reads is strict
+  (`schema` 1, `key` equal to the computed key, every entry valid by the grammar, no entry twice
+  ignoring case); other fields are DevReady's and are ignored. Any error: no repo classes, and
+  the reason is the source line's `none (…)`. No file: behaviour as before.
+- **One key, two implementations.** DevReady owns `docs/design/repo-vectors.json` (URLs to keys,
+  keys to names, valid and invalid entries); planrun vendors it as
+  `tests/fixtures/devready-repo-vectors.json` with its SHA-256 in `repo_file_tests.rs`, runs
+  every vector, and compares the copy with the sibling clone (`PLANRUN_DEVREADY_CLONE`, else
+  `../DevReady`). Without the clone or its file the test writes a `SKIPPED:` line straight to
+  stderr, past libtest's capture, so it never passes silently.
+- **Visible.** The dry run, `run` and `resume` print `Repo classes: <key> from <path> (<n>
+  entries)` or `Repo classes: none (<why>)` after the DevReady line, and a note per inert entry;
+  the dry run marks a step an entry lowered, `would ask (Build; repo file)`. The TUI shows the
+  key in DRY RUN and the run's console, and ACTION names the entries. The journal's `run` record
+  keeps the source (`repo`, absent before P11 and for plans without a pwsh script); an
+  `action-start` keeps the entries that lowered its class; a resume whose source differs says
+  `Repo classes changed since the run started`.
+- **Tests never read Rens' files:** `Fixture::env` sets `DEVREADY_REPOS_DIR` to a folder of the
+  fixture's own, missing until a test writes it.
```

File `docs/roadmap.md` (full contents):

`````markdown
# Roadmap

Each phase gets its own plan in `docs/plans/` (conventions: [plans/README.md](plans/README.md)),
reviewed by Rens before it is executed. A phase is done when its acceptance list holds and
`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` are green.

The order puts the riskiest assumption first: that real plans can be parsed strictly, with full
accounting of every block.

## P0 — Starter package (done)

Workspace of four crates; the IR in `planrun-model` with its tests; the parse and exec extension
points as traits; the CLI argument surface; `formats/assay.toml`; the synthetic and invalid
corpus; the greeter fixture; these docs.

## P1 — Parse the assay format strictly (done)

The deliverable: `planrun check` and `planrun show` on assay plans, with precise diagnostics.

Suggested tasks (the plan may split or merge them):

1. **Source and document.** `source::load` (UTF-8, ≤ 64 MiB, BOM, CRLF/CR → LF, SHA-256 of the
   original bytes; adds `sha2`, D9). The document builder over pulldown-cmark's offset iterator:
   every `Block` variant, spans, list depth, `TextRef::Owned` for fences inside list items, and
   the `unclosed-fence` error. Unit tests on small strings, including a ```` ```` ```` fence that
   contains ```` ``` ```` fences, a fence inside a list item, CRLF input, and an empty fence body.
2. **Specs, registry, format selection, outline.** `Registry::add_spec` (deserialize, compile
   every regex, build recognizers through factories, reject unknown kinds and duplicate ids),
   `with_builtins` embedding `formats/assay.toml`, the generic `SpecFormat` (`detect`, `outline`:
   tasks after `tasks_after`, task ids and ordinals, phase, intro step, manifest, step ranges,
   `tasks_end_level`), selection with threshold and ties (`no-format`, `ambiguous-format`).
3. **Recognition.** The cursor loop with `No`/`Yes`/`Amend`/`Malformed` and the fallback; the
   kinds the assay spec uses: `file-block`, `ceremony`, `delete`, `generated`, `script`,
   `expected-block`, `expected-prose`. Patch parsing for `ApplyPatch` (target path from
   `diff --git`/`---`/`+++` agrees with the lead: `patch-path`; the `index` line → pre/post).
4. **Checks.** The rules `task-order` (with `duplicate-task-id`), `step-order`, `manifest`
   (`manifest-undeclared`, `manifest-untouched`, `manifest-write-mode`), `patch-shape`,
   `blob-chain`, `commit` (`commit-twice`, `commit-not-last`); the coverage report. The
   invalid-corpus test (`tests/corpus/invalid/README.md`), which also pins the codes of the
   outline and the recognizers (`bad-path`, `unknown-file-op`, `missing-block`, `patch-path`, …).
5. **CLI.** `planrun check` (diagnostics via `annotate-snippets`, coverage table, exit 0 / 1 on
   errors / 2 on usage) and `planrun show` (plan, task, task/step). An `insta` snapshot of the IR
   of `assay-style.md` and of `planrun check` output. The `#[ignore]`d local-corpus test.

Acceptance:

- `planrun check tests/corpus/synthetic/assay-style.md` exits 0; every block of every task is an
  action except the `**Goal:**` lines and prose (Notes); the absorbed ceremonies are listed as
  absorbed.
- Every `tests/corpus/invalid/*.md` yields exactly its pinned error code.
- The two local assay plans (`2026-11-05-s5-1-p1-routes-seam.md`,
  `2026-11-11-s5-1-p3c1-builder-core.md`) parse with zero errors. Expect to widen the `generated`
  pattern for "`Cargo.lock` changes: it is regenerated by cargo in the next step", and to see
  the P3c-1 plan's prose-heavy preamble as Notes.
- Every diagnostic shows file:line:col and the source line.

## P2 — The other three formats (done)

The decisions are D26–D40. Split in two plans on one schema (D40):

- **P2a (done).** The P1 outline fixes and `task-after-end` (D37); the spec schema (`required`,
  a marker that captures `change`, `siblings`, `ChangeKind::Generated`, `[checks]`,
  `[[step_marks]]`, `script` `leads`/`first_block`/intent `lead`); the kinds `run-line`,
  `before-after`, `manual-prose`; path resolution from the manifest (D32);
  `formats/superpowers.toml` and `before-after.toml` with IR snapshots of their synthetic plans.
  The superpowers and before-after local plans parse with zero errors. Plan:
  `docs/plans/2026-11-24-p2a-hand-written-formats.md`.
- **P2b (done).** First, pattern manifest entries: a range or glob item is one entry whose
  target is a `PathPattern` (D41, D42). Then the schema for hand-written DevReady plans: inline
  Files clauses (D43), a change per path (D44), Bare file names (D45), kept step labels (D46),
  `Expected:` with a list (D47), comment expectations that a sentence extends (D35, D48),
  numbered edit series (D49). Then `formats/devready.toml` with the `**Commit:**` Manual (D33),
  detection that outscores superpowers on both devready plans, the IR snapshot of its synthetic
  plan, and the Apply invariant in plan-grammar §5. All six local plans parse with zero errors.
  Plan: `docs/plans/2026-11-25-p2b-devready-format.md`.

Each plan lists the imperative Notes that remain in the real plans (D36). `expected-failure-step`
became step marks (D30); `preview-apply` became script intents by lead (D29).

## P3 — Workspace, git and dry-run (done)

`RepoPath` resolution with the symlink check; the per-task file cache; step transactions (D23);
line-ending policy (D10); pre-images in the git object database; the `git` wrapper (`apply
--check`/`apply` on stdin, `hash-object --path`, `status --porcelain`, `cat-file`); blob-id checks;
task preflight; `planrun run --dry-run` against a virtual tree. Integration tests on a temporary
copy of `tests/fixtures/greeter`: the dry run of `assay-style.md` passes; a fixture with
`src/lib.rs` edited fails preflight with the blob mismatch; a Create onto an existing file fails
before anything is written.

The decisions are D50–D59. Plan: `docs/plans/2026-11-25-p3-workspace-dry-run.md`. First the P2b
review items (series stems D59, `run-from`, negated failures, `write-mode-unknown` D58) and the
`RepoPath` hardening (D51); then the git wrapper, the workspace and its one writer, line endings
(D54), the virtual tree (D52), step transactions as prepare and commit (D53), preflight with
scope (D50) and the dry run (D55). The per-task file cache is the virtual tree: a task's paths are
read once, on first use.

## P4 — Shells, expectations, policy (done)

Persistent pwsh and bash sessions (D24) with the sentinel protocol: variables persist across
blocks, a `throw` ends the block and not the session, output streams. The expectation matcher
(summary-line subsequence with `…`, exit expectations, prose → confirmation, D11). The command
classifier (D13). Expected failures skipped by default (D12). Tests for each, with pwsh and bash
when present (skipped with a message when not).

The decisions are D60–D70. Plan: `docs/plans/2026-11-25-p4-shells-expectations-policy.md`. First
the decisions and the `unsafe` lints (D64); then the sessions (the protocol D60, how a block
ends D61, the environment D62, which shells D63, the process tree D64); the matcher (D66); the
classifier (D68) and the policy decisions (D67, D69); the classes in the dry run. The candidate
(a script working directory from a run lead) is deferred (D70). The P4 review items P5 must fix
first are in `docs/handovers/2026-11-25-p4-to-p5.md`.

## P5 — Runner, journal, resume, interactive CLI (done)

The runner state machine; the commit gate (D22); the JSONL journal (D18); resume with `DoneState`
(D14); `run`, `resume`, `status`; the line-prompt UI (D15) with view/diff/shell/skip/quit. End to
end: `planrun run tests/corpus/synthetic/assay-style.md --auto read,build,modify` on a fixture copy
produces the same two commits (same trees) as the fixture's history; killing the process mid-task
and resuming completes it without repeating a write.

The decisions are D71–D82. Plan: `docs/plans/2026-11-25-p5-runner-journal-resume.md`. First the
P4 review items for sessions (D71) and sed (D72); then the transaction hardening and the step's
state on disk (D78), the journal and the lock (D76, D77), the runner with the commit gate and the
checks around a commit (D73–D75, D79–D81), resume (D77), and the CLI with line prompts (D74).
The fixture has no history of its own: the acceptance test builds the two expected trees, and
drives the binary through the test-only `e2e` feature (D82), uninterrupted, killed at a
question, and ended at three seams. The synthetic plan writes `docs/modules.txt` with LF only,
and the greeter ignores `Cargo.lock`.

## P6 — Dogfood and polish

planrun runs its own later phase plans. Candidates, each its own decision: a ratatui UI, a
sidecar IR from planbuild.py, a non-interactive batch mode for CI. `.planrun/formats/` discovery
became P7.

- **P6a — release and update (done).** The CI gate on Windows and Linux, the release workflow on
  a `v*.*.*` tag, `scripts/install.ps1` and `install.sh` (a release, or `--from-source`), and
  `planrun update [--check]` (D83). Plan: `docs/plans/2026-11-26-p6a-release-update.md`; the
  first plan planrun executes on itself. Open items: `docs/handovers/2026-11-26-p5-to-p6.md`.
- **P6b — the TUI's prerequisites.** The TUI's design (`docs/tui-design.md`) and its decisions
  (D84–D92), then what it needs from planrun-exec (its §9): a journal with any number of
  observers, `shell::end_now`, typed effects in the dry-run report, the matcher's alignment,
  `QuestionKind`, and the read-only resume preview. The CLI's behaviour and the journal format do
  not change. Plan: `docs/plans/2026-11-26-p6b-tui-prerequisites.md`.
- **P6c — the TUI.** The `planrun-tui` crate and `planrun tui`: theme and glyphs, the shell, the
  background work, Plans, the plan view (Inspect, then Run through its `Ui` and a journal
  observer), the dock with every `QuestionKind`, History, the resume preview and the command
  palette (`docs/tui-design.md` §11). Its acceptance drives the TUI against the greeter fixture
  in-process, with the real runner (D93). Plan: `docs/plans/2026-11-27-p6c-tui.md`.

## P7 — Discovery

One `Discovery` in planrun-exec (D96) finds what the repository and the user's config directory
hold: format specs in `<user>/formats/` and `.planrun/formats/`, layered over the built-ins with
the source shown (D95); the plan globs of `.planrun/config.toml` or the defaults; and the plan
files they match, with one `git ls-files`. Plans can be named on the command line (D97),
`planrun list` lists them, and `planrun tui` without a directory shows them. Design:
`docs/superpowers/specs/2026-11-28-discovery-design.md`; plan:
`docs/plans/2026-11-28-p7-discovery.md`.

## P8 — Polish: less wall-of-text

The design canvas's proposal P-B (D98): regions as surfaces with gut gaps instead of hairlines,
the navigator's hierarchy and fewer tags, the console grouped by task with glyphs and `t` for
its times, the dry run grouped by what needs you, view tabs in the header and one footer row.
First the split of `run`, `inspect` and `dock` into state and drawing, with no visible change.
Design: `docs/superpowers/specs/2026-11-28-p8-less-wall-of-text-design.md`; plan:
`docs/plans/2026-11-28-p8-less-wall-of-text.md`.

## P9 — Polish: colour modes and layout

The rest of docs/tui-design.md §11, after P8: the 256-colour fallback with `NO_COLOR` and the
`COLORTERM`/`WT_SESSION` detection first (D89, D94; it touches every style, and the tokens' 256
indices are pinned already), then the compact layout below 100 × 30, adjustable proportions
(`<`/`>`, `+`/`-`) and local time in History (a time-zone crate needs a D9 line).

## P10 — DevReady classes from the installed module

planrun reads `devready-effects.json` from the DevReady module pwsh would load (first on
`PSModulePath`), probed once per process with a 10 s timeout, instead of its built-in DevReady
table (D100, amends D68). Tests pin a synthetic file through `PLANRUN_DEVREADY_EFFECTS`.
Design: `docs/superpowers/specs/2026-11-30-devready-effects-design.md`.

## P11 — Repo-file classes

planrun classes a repository's exact suite, generator and kit lines from Rens' DevReady repo
file (`~/.devready/repos/<name>.json`, `classes`), in two slots: the exact `pwsh -NoProfile -File
<relative path>` form before the Destructive-on-purpose list, and unknown commands after
DevReady's file (D101, amends D68, D72, D100). The key is DevReady's, kept in step by its vendored
vectors. Design: DevReady's `docs/superpowers/specs/2026-12-05-repo-classes-design.md`; plan:
`docs/plans/2026-12-05-p11-repo-classes.md`.

## Backlog

- **A mismatch without its reason (bug, first).** A script exited 0 with the expected output,
  yet planrun reported a mismatch, and the journal records `outcome: failed`, `status:
  Exited(0)` without saying which expectation missed. Reproduction: DevReady commit `78e624c`,
  `docs/superpowers/plans/2026-11-30-effects-contract.md`, Task 3 Step 5; journal
  `DevReady/.git/planrun/2026-11-30-effects-contract.jsonl`. Its prose `Expected:` line held
  backticked fragments (`Updated: module/DevReady/devready-effects.json`, `v1.19.1, 58 curated
  functions, 59 with effects, ...`, `Claude plugin files are up to date.`, `"schema": 1`,
  `71 passed`) and a literal `...` (three dots, not `…`). Suspects: the literal dots and the
  backticked fragments matched against the output. Fix both the cause and the journal: a failed
  expectation records which one missed and why.
- **Retry re-runs a non-idempotent script.** Retrying a failed step re-runs the whole script; a
  script that ends in `git commit` then fails with nothing to commit. Partly an authoring fix:
  plans keep `git commit` in its own step, separate from verification, so retrying a verify step
  never re-commits (this lowers the priority). The runner question stays for any
  non-idempotent script: options include a warning before retrying a script that commits, or
  offering "mark done" next to retry.
`````

**Step 2 — verify**

Targeted: the version and the decision:

```powershell
Select-String -Path Cargo.toml -Pattern '^version = "0\.3\.0"$'; Select-String -Path docs/decisions.md -Pattern '^## D101 '
```

Expected (exit code 0; summary lines):

```text
Cargo.toml:8:version = "0.3.0"
…decisions.md:1619:## D101 Repo-file classes for exact repo-script commands
```

Gate:

```powershell
$env:PLANRUN_REQUIRE_SHELLS = '1'; cargo fmt --check; if ($LASTEXITCODE -eq 0) { cargo clippy --all-targets -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo clippy -p planrun-cli --all-targets --features e2e -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo test }; if ($LASTEXITCODE -eq 0) { cargo test -p planrun-cli --features e2e --test run }; $gate = $LASTEXITCODE; "gate exit code: $gate"
```

Expected (exit code 0; summary lines):

```text
gate exit code: 0
```

**Step 3 — commit**

Only the task's paths are staged, only when the gate's exit code above was 0, and only when every staged file is the verified one. `git status --porcelain` prints nothing after it:

```powershell
if ($gate -ne 0) { "the gate failed (exit code $gate): fix the task before committing"; exit 1 }
git add -A -- CLAUDE.md Cargo.lock Cargo.toml docs/architecture.md docs/decisions.md docs/roadmap.md
$verified = [ordered]@{
    'CLAUDE.md' = '937b2c00d7198bd2136c0c8449ed617981658272'
    'Cargo.lock' = '23137b23e278c90dea4c1951d6051b5563611903'
    'Cargo.toml' = '3c1ce46558be5470ce34caee7d43944e2d1e6f75'
    'docs/architecture.md' = 'f0c865fb01828e81188ad8811b6c9ad5e919b41f'
    'docs/decisions.md' = '0fcf07c7c9a7facf4561f791fd19e12c4a57a2ef'
    'docs/roadmap.md' = '1d9c29bad4febafc645582f11cfab9984034b981'
}
$differ = @($verified.Keys | Where-Object { (git rev-parse ":$_") -ne $verified[$_] })
if ($differ.Count -ne 0) { "staged files differ from the verified tree: $($differ -join ', ')"; exit 1 }
git commit -q -m "P11-T5: D101, the architecture and the roadmap; planrun 0.3.0"
if ($LASTEXITCODE -ne 0) { exit 1 }
"committed P11-T5"
git status --porcelain
```

Expected (exit code 0; summary lines):

```text
committed P11-T5
```

## After P11-T5

By hand, not run by planrun. The DevReady plan for this slice needs planrun 0.3.0 installed: its dry runs show the repo classes.

1. Merge `feature/repo-classes` into `main` the usual way, and push `main`.
2. Tag and push the release: `git tag v0.3.0`, `git push origin v0.3.0`. CI builds the release (`.github/workflows/release.yml`).
3. `planrun update`, then `planrun --version` prints `planrun 0.3.0`.
4. Without a repo file nothing changes: `planrun run <any plan> --dry-run` prints `Repo classes: none (no repo file)`.
