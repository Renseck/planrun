//! The scratch area (decision D107): one folder per plan, outside every repository, holding the
//! clone Claude implements a slice in, the prose file, and `planrun generate`'s run. planrun
//! writes here only through [`create`] and `generate` (D106), and removes only folders that hold
//! a `scratch.toml`.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::git::{Env, Git, GitError};
use crate::journal::{self, End, Record};

/// The file that marks a folder as a scratch and says where it came from.
pub const INFO: &str = "scratch.toml";
/// The prose file `planrun generate` reads (D105).
pub const PROSE: &str = "prose.toml";
/// The clone, inside the folder.
pub const CLONE: &str = "clone";
/// `planrun generate`'s runs, inside the folder beside the clone (D113).
pub const RUNS: &str = "r";
/// The folder of failing scripts' output beside the clone (D118).
pub const KEPT: &str = "kept";
/// `planrun generate`'s ledger of passed tasks, beside the clone (D122).
pub const LEDGER: &str = "ledger.json";

/// Why a scratch could not be made, read or removed.
#[derive(Debug, thiserror::Error)]
pub enum ScratchError {
    /// No scratch area: neither `PLANRUN_SCRATCH_DIR` nor the platform's data directory is set.
    #[error("no scratch area: set PLANRUN_SCRATCH_DIR, or LOCALAPPDATA (Windows) / HOME")]
    NoArea,
    /// The plan stem cannot name a folder.
    #[error("`{0}` is not a plan stem (letters, digits, `.`, `_` and `-` only)")]
    BadStem(String),
    /// The folder exists already.
    #[error("{0} exists already")]
    Exists(PathBuf),
    /// No `scratch.toml` in the folder.
    #[error("{0} is not a scratch: it has no scratch.toml")]
    NotScratch(PathBuf),
    /// No scratch of the area has the plan stem (D121).
    #[error(
        "no scratch for `{0}`; make it in the origin repository with `planrun scratch new {0}`"
    )]
    NoScratch(String),
    /// The command runs in the clone of another plan's scratch (D121).
    #[error("this is the scratch clone of `{plan}`, not of `{stem}`")]
    WrongStem {
        /// The clone's own plan stem.
        plan: String,
        /// The stem asked for.
        stem: String,
    },
    /// Several scratches have the plan stem, for different origins (D121).
    #[error("{} scratches have the plan `{stem}`: {}; run in the origin repository of the one \
             you mean", .dirs.len(), .dirs.join(", "))]
    Ambiguous {
        /// The stem asked for.
        stem: String,
        /// Each scratch's folder and origin, `<folder> (origin <path>)`.
        dirs: Vec<String>,
    },
    /// A file operation failed.
    #[error("{path}: {source}")]
    Io {
        /// The path.
        path: PathBuf,
        /// The error.
        #[source]
        source: std::io::Error,
    },
    /// `scratch.toml` does not read.
    #[error("{path}: {message}")]
    Info {
        /// The file.
        path: PathBuf,
        /// What is wrong.
        message: String,
    },
    /// A git call failed.
    #[error(transparent)]
    Git(#[from] GitError),
}

fn io(path: &Path) -> impl FnOnce(std::io::Error) -> ScratchError + '_ {
    move |source| ScratchError::Io {
        path: path.to_path_buf(),
        source,
    }
}

/// What `scratch.toml` records.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Info {
    /// Always 1.
    pub schema: u32,
    /// The origin repository's work-tree root.
    pub origin: String,
    /// Its `remote.origin.url`, copied into the clone so the repo-file key matches (D101).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin_url: Option<String>,
    /// The base commit, full id.
    pub base: String,
    /// The plan stem.
    pub plan: String,
    /// Seconds since the Unix epoch.
    pub created: u64,
}

/// One scratch folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scratch {
    /// The folder.
    pub dir: PathBuf,
    /// Its `scratch.toml`.
    pub info: Info,
}

impl Scratch {
    /// The clone.
    pub fn clone_dir(&self) -> PathBuf {
        self.dir.join(CLONE)
    }

    /// The prose file.
    pub fn prose(&self) -> PathBuf {
        self.dir.join(PROSE)
    }

    /// The folder of `planrun generate`'s run for the plan `stem` (D113): `r/<8 hex>` beside the
    /// clone, the first four bytes of the stem's SHA-256, so the run's worktree path stays short.
    pub fn run_dir(&self, stem: &str) -> PathBuf {
        self.dir.join(RUNS).join(run_key(stem))
    }

    /// The folder where `planrun generate` keeps a failing script's full output (D118):
    /// `kept/` beside the clone. It outlives the run folder; `scratch prune` removes it with the
    /// scratch.
    pub fn kept_dir(&self) -> PathBuf {
        self.dir.join(KEPT)
    }

    /// `planrun generate`'s ledger (D122): `ledger.json` beside the clone, the tasks that passed
    /// in its runs. `scratch prune` removes it with the scratch.
    pub fn ledger(&self) -> PathBuf {
        self.dir.join(LEDGER)
    }
}

fn run_key(stem: &str) -> String {
    Sha256::digest(stem.as_bytes())
        .iter()
        .take(4)
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The scratch area: `PLANRUN_SCRATCH_DIR` when set; else `%LOCALAPPDATA%\planrun\scratch` on
/// Windows, and `$XDG_DATA_HOME/planrun/scratch` or `$HOME/.local/share/planrun/scratch`
/// elsewhere.
pub fn area() -> Option<PathBuf> {
    area_from(|name| std::env::var_os(name), cfg!(windows))
}

/// [`area`] over the variables `var` gives.
pub fn area_from(var: impl Fn(&str) -> Option<OsString>, windows: bool) -> Option<PathBuf> {
    let set = |name: &str| var(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    if let Some(dir) = set("PLANRUN_SCRATCH_DIR") {
        return Some(dir);
    }
    let data = if windows {
        set("LOCALAPPDATA")
    } else {
        set("XDG_DATA_HOME").or_else(|| set("HOME").map(|h| h.join(".local").join("share")))
    };
    data.map(|d| d.join("planrun").join("scratch"))
}

fn valid_stem(stem: &str) -> bool {
    !stem.is_empty()
        && !stem.starts_with('.')
        && stem
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// Makes the scratch for plan `stem` of the repository at `origin` (its work-tree root): a clone
/// at `base` (any revision of `origin`) with `core.autocrlf=false` and `core.longpaths=true`
/// (D113), on a branch
/// `scratch/<stem>`, its `remote.origin.url` the origin's own, and `scratch.toml`. Nothing is
/// written into `origin`.
pub fn create(
    area: &Path,
    origin: &Path,
    stem: &str,
    base: &str,
    env: Env<'_>,
) -> Result<Scratch, ScratchError> {
    if !valid_stem(stem) {
        return Err(ScratchError::BadStem(stem.to_owned()));
    }
    let repo = origin
        .file_name()
        .map_or_else(|| "repo".to_owned(), |n| n.to_string_lossy().into_owned());
    let dir = area.join(format!("{repo}-{stem}"));
    if dir.exists() {
        return Err(ScratchError::Exists(dir));
    }
    let git = Git::new(origin, env.to_vec());
    let base = git.rev_parse(&[&format!("{base}^{{commit}}")])?;
    let origin_url = git
        .run(&["config", "--get", "remote.origin.url"], None, &[])
        .ok()
        .map(|out| String::from_utf8_lossy(&out).trim().to_owned())
        .filter(|url| !url.is_empty());
    std::fs::create_dir_all(&dir).map_err(io(&dir))?;
    let clone = dir.join(CLONE);
    let origin_text = origin.to_string_lossy().into_owned();
    let clone_text = clone.to_string_lossy().into_owned();
    Git::new(&dir, env.to_vec()).run(
        &[
            "clone",
            "-q",
            "--no-checkout",
            "-c",
            "core.autocrlf=false",
            "-c",
            "core.longpaths=true",
            &origin_text,
            &clone_text,
        ],
        None,
        &[],
    )?;
    let inside = Git::new(&clone, env.to_vec());
    inside.run(
        &["checkout", "-q", "-B", &format!("scratch/{stem}"), &base],
        None,
        &[],
    )?;
    if let Some(url) = &origin_url {
        inside.run(&["config", "remote.origin.url", url], None, &[])?;
    }
    let info = Info {
        schema: 1,
        origin: origin_text,
        origin_url,
        base,
        plan: stem.to_owned(),
        created: now(),
    };
    let path = dir.join(INFO);
    let text = toml::to_string(&info).map_err(|e| ScratchError::Info {
        path: path.clone(),
        message: e.to_string(),
    })?;
    std::fs::write(&path, text).map_err(io(&path))?;
    Ok(Scratch { dir, info })
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// The scratch in `dir`.
pub fn open(dir: &Path) -> Result<Scratch, ScratchError> {
    let path = dir.join(INFO);
    if !path.is_file() {
        return Err(ScratchError::NotScratch(dir.to_path_buf()));
    }
    let text = std::fs::read_to_string(&path).map_err(io(&path))?;
    let info: Info = toml::from_str(&text).map_err(|e| ScratchError::Info {
        path: path.clone(),
        message: e.to_string(),
    })?;
    if info.schema != 1 {
        return Err(ScratchError::Info {
            path,
            message: format!("schema {} is not 1", info.schema),
        });
    }
    Ok(Scratch {
        dir: dir.to_path_buf(),
        info,
    })
}

/// The scratch for plan `stem` of the repository whose folder is named `repo`.
pub fn find(area: &Path, repo: &str, stem: &str) -> Result<Scratch, ScratchError> {
    open(&area.join(format!("{repo}-{stem}")))
}

/// The scratch for plan `stem`, wherever the command runs (D121). `toplevel` is the work-tree
/// root of the current folder, `None` outside a repository. In order: the scratch whose clone
/// `toplevel` is (refused when its plan is another); the origin's, `<area>/<folder>-<stem>`;
/// else the one scratch of the area whose `scratch.toml` names `stem` (refused when there are
/// several).
pub fn resolve(area: &Path, toplevel: Option<&Path>, stem: &str) -> Result<Scratch, ScratchError> {
    if let Some(top) = toplevel {
        if let Some(scratch) = clone_of(area, top) {
            if scratch.info.plan != stem {
                return Err(ScratchError::WrongStem {
                    plan: scratch.info.plan,
                    stem: stem.to_owned(),
                });
            }
            return Ok(scratch);
        }
        let repo = top
            .file_name()
            .map_or_else(|| "repo".to_owned(), |n| n.to_string_lossy().into_owned());
        if let Ok(scratch) = find(area, &repo, stem) {
            return Ok(scratch);
        }
    }
    let mut found = Vec::new();
    if let Ok(entries) = std::fs::read_dir(area) {
        for entry in entries.flatten() {
            if let Ok(scratch) = open(&entry.path())
                && scratch.info.plan == stem
            {
                found.push(scratch);
            }
        }
    }
    found.sort_by(|a, b| a.dir.cmp(&b.dir));
    if found.len() > 1 {
        return Err(ScratchError::Ambiguous {
            stem: stem.to_owned(),
            dirs: found
                .iter()
                .map(|s| format!("{} (origin {})", s.dir.display(), s.info.origin))
                .collect(),
        });
    }
    found
        .pop()
        .ok_or_else(|| ScratchError::NoScratch(stem.to_owned()))
}

/// The scratch whose clone is `top`: a folder named `clone` in a scratch folder of `area`.
fn clone_of(area: &Path, top: &Path) -> Option<Scratch> {
    if top.file_name()? != CLONE {
        return None;
    }
    let dir = top.parent()?;
    let parent = std::fs::canonicalize(dir.parent()?).ok()?;
    if parent != std::fs::canonicalize(area).ok()? {
        return None;
    }
    open(dir).ok()
}

/// How far a scratch got.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Made, never generated from.
    New,
    /// `planrun generate` ran in it.
    Generated,
    /// The origin's journal for its plan holds a completed run: nothing is left to prove.
    Executed,
}

impl State {
    /// As `list` prints it.
    pub fn name(self) -> &'static str {
        match self {
            State::New => "new",
            State::Generated => "generated",
            State::Executed => "executed",
        }
    }
}

/// A scratch as `list` and `prune` see it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    /// The scratch.
    pub scratch: Scratch,
    /// Its state.
    pub state: State,
    /// Its size on disk in bytes, build caches included.
    pub bytes: u64,
}

/// Every scratch of `area`, by folder name; folders without `scratch.toml` are not scratches
/// and are left out.
pub fn list(area: &Path, env: Env<'_>) -> Result<Vec<Listed>, ScratchError> {
    let mut found = Vec::new();
    let Ok(entries) = std::fs::read_dir(area) else {
        return Ok(found);
    };
    for entry in entries {
        let dir = entry.map_err(io(area))?.path();
        let Ok(scratch) = open(&dir) else {
            continue;
        };
        let state = state(&scratch, env);
        let bytes = size(&dir);
        found.push(Listed {
            scratch,
            state,
            bytes,
        });
    }
    found.sort_by(|a, b| a.scratch.dir.cmp(&b.scratch.dir));
    Ok(found)
}

/// Whether `scratch` is of plan `stem` and was made from `origin` (D125). The paths compare as
/// given, then canonicalized.
pub fn of_plan(scratch: &Scratch, origin: &Path, stem: &str) -> bool {
    if scratch.info.plan != stem {
        return false;
    }
    let made_from = Path::new(&scratch.info.origin);
    if made_from == origin {
        return true;
    }
    match (made_from.canonicalize(), origin.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// The executed scratches of plan `stem` made from `origin`, by folder name: what the TUI
/// offers to prune after a completed run (D125). Other scratches are neither read for their
/// state nor sized.
pub fn executed_of(
    area: &Path,
    origin: &Path,
    stem: &str,
    env: Env<'_>,
) -> Result<Vec<Listed>, ScratchError> {
    let mut found = Vec::new();
    let Ok(entries) = std::fs::read_dir(area) else {
        return Ok(found);
    };
    for entry in entries {
        let dir = entry.map_err(io(area))?.path();
        let Ok(scratch) = open(&dir) else {
            continue;
        };
        if !of_plan(&scratch, origin, stem) || state(&scratch, env) != State::Executed {
            continue;
        }
        found.push(Listed {
            scratch,
            state: State::Executed,
            bytes: size(&dir),
        });
    }
    found.sort_by(|a, b| a.scratch.dir.cmp(&b.scratch.dir));
    Ok(found)
}

/// A size as `planrun scratch list` prints it: `1433.6 MB`.
pub fn megabytes(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / 1_048_576.0)
}

fn state(scratch: &Scratch, env: Env<'_>) -> State {
    if executed(scratch, env) {
        return State::Executed;
    }
    // Before D113 the run lived in the clone's git folder.
    let before = scratch
        .clone_dir()
        .join(".git")
        .join("planrun")
        .join("generate");
    if scratch.dir.join(RUNS).exists() || before.exists() {
        State::Generated
    } else {
        State::New
    }
}

/// The origin's journal for the plan stem ends in a completed run.
fn executed(scratch: &Scratch, env: Env<'_>) -> bool {
    let origin = Path::new(&scratch.info.origin);
    let Ok(git_dir) = Git::new(origin, env.to_vec()).git_dir() else {
        return false;
    };
    let Ok(lines) = journal::read(&journal::path_for(&git_dir, &scratch.info.plan)) else {
        return false;
    };
    lines.iter().rev().find_map(|l| match &l.record {
        Record::RunEnd { end, .. } => Some(*end == End::Completed),
        Record::Run { .. } => Some(false),
        _ => None,
    }) == Some(true)
}

fn size(dir: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    entries
        .flatten()
        .map(|e| match e.file_type() {
            Ok(t) if t.is_dir() => size(&e.path()),
            Ok(t) if t.is_file() => e.metadata().map_or(0, |m| m.len()),
            _ => 0,
        })
        .sum()
}

/// What `prune` selects. Nothing is selected without a filter.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Selection {
    /// Only this plan stem.
    pub plan: Option<String>,
    /// Only executed scratches.
    pub executed: bool,
    /// Only scratches made more than this many days ago.
    pub older_than_days: Option<u64>,
}

impl Selection {
    /// Whether a filter is set.
    pub fn any(&self) -> bool {
        self.plan.is_some() || self.executed || self.older_than_days.is_some()
    }

    /// Whether `listed` is selected (every filter that is set holds).
    pub fn selects(&self, listed: &Listed) -> bool {
        if !self.any() {
            return false;
        }
        let plan = self
            .plan
            .as_ref()
            .is_none_or(|p| *p == listed.scratch.info.plan);
        let executed = !self.executed || listed.state == State::Executed;
        let old = self
            .older_than_days
            .is_none_or(|d| now().saturating_sub(listed.scratch.info.created) > d * 86_400);
        plan && executed && old
    }
}

/// Removes a scratch folder, read-only files (git's objects) included. Refuses a folder without
/// `scratch.toml`.
pub fn remove(scratch: &Scratch) -> Result<(), ScratchError> {
    if !scratch.dir.join(INFO).is_file() {
        return Err(ScratchError::NotScratch(scratch.dir.clone()));
    }
    writable(&scratch.dir);
    std::fs::remove_dir_all(&scratch.dir).map_err(io(&scratch.dir))
}

/// Clears the read-only flag under `dir`, so `remove_dir_all` can delete git's object files on
/// Windows.
fn writable(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        match entry.file_type() {
            Ok(t) if t.is_dir() => writable(&path),
            Ok(t) if t.is_file() => {
                if let Ok(meta) = entry.metadata() {
                    let mut perms = meta.permissions();
                    if perms.readonly() {
                        #[allow(clippy::permissions_set_readonly_false)]
                        perms.set_readonly(false);
                        let _ = std::fs::set_permissions(&path, perms);
                    }
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Variables, Windows, and the area expected.
    type Case<'a> = (&'a [(&'a str, &'a str)], bool, Option<&'a str>);

    #[test]
    #[rustfmt::skip]
    fn the_area_follows_the_variables() {
        let cases: &[Case<'_>] = &[
            (&[("PLANRUN_SCRATCH_DIR", "/s"), ("LOCALAPPDATA", "/l")], true,  Some("/s")),
            (&[("LOCALAPPDATA", "/l")],                                true,  Some("/l/planrun/scratch")),
            (&[("XDG_DATA_HOME", "/x"), ("HOME", "/h")],               false, Some("/x/planrun/scratch")),
            (&[("XDG_DATA_HOME", ""), ("HOME", "/h")],                 false, Some("/h/.local/share/planrun/scratch")),
            (&[],                                                      false, None),
        ];
        for (vars, windows, want) in cases {
            let got = area_from(
                |n| vars.iter().find(|(k, _)| *k == n).map(|(_, v)| OsString::from(v)),
                *windows,
            );
            assert_eq!(got, want.map(PathBuf::from), "{vars:?}");
        }
    }

    #[test]
    fn a_stem_names_one_folder() {
        assert!(valid_stem("2026-12-05-p12-generate"));
        for bad in ["", ".x", "a/b", "a\\b", "a b", ".."] {
            assert!(!valid_stem(bad), "{bad}");
        }
    }

    fn scratch_in(dir: &str, stem: &str) -> Scratch {
        Scratch {
            dir: PathBuf::from(dir),
            info: Info {
                schema: 1,
                origin: "/r".to_owned(),
                origin_url: None,
                base: "0".repeat(40),
                plan: stem.to_owned(),
                created: 1,
            },
        }
    }

    #[test]
    fn the_run_sits_beside_the_clone_under_a_short_key() {
        let s = scratch_in(
            "/area/planrun-2026-12-06-p14-release",
            "2026-12-06-p14-release",
        );
        let run = s.run_dir("2026-12-06-p14-release");
        assert_eq!(run.parent(), Some(s.dir.join(RUNS).as_path()));
        let key = run
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        assert_eq!(key.len(), 8, "{key}");
        assert!(key.chars().all(|c| c.is_ascii_hexdigit()), "{key}");
        assert_eq!(
            run,
            s.run_dir("2026-12-06-p14-release"),
            "the key is stable"
        );
        assert_ne!(run, s.run_dir("2026-12-06-p15-other"));
    }

    #[test]
    fn two_scratches_with_one_stem_get_two_run_dirs() {
        let stem = "2026-12-06-p14-release";
        let a = scratch_in("/area/planrun-2026-12-06-p14-release", stem);
        let b = scratch_in("/area/DevReady-2026-12-06-p14-release", stem);
        assert_ne!(a.run_dir(stem), b.run_dir(stem));
    }

    /// An area under the OS temp directory with a scratch folder per (folder, plan, origin).
    fn area_with(name: &str, scratches: &[(&str, &str, &str)]) -> PathBuf {
        let area =
            std::env::temp_dir().join(format!("planrun-resolve-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&area);
        for (folder, plan, origin) in scratches {
            let dir = area.join(folder);
            std::fs::create_dir_all(dir.join(CLONE).join("src")).unwrap_or_else(|e| panic!("{e}"));
            let info = Info {
                schema: 1,
                origin: (*origin).to_owned(),
                origin_url: None,
                base: "0".repeat(40),
                plan: (*plan).to_owned(),
                created: 1,
            };
            let text = toml::to_string(&info).unwrap_or_else(|e| panic!("{e}"));
            std::fs::write(dir.join(INFO), text).unwrap_or_else(|e| panic!("{e}"));
        }
        area
    }

    fn plan_of(found: Result<Scratch, ScratchError>) -> String {
        found
            .map(|s| s.dir.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_else(|e| panic!("{e}"))
            .unwrap_or_default()
    }

    #[test]
    fn a_scratch_resolves_from_the_origin_the_clone_and_elsewhere() {
        let area = area_with(
            "one",
            &[
                ("ordo-p1", "p1", "/src/ordo"),
                ("ordo-p2", "p2", "/src/ordo"),
            ],
        );
        let origin = PathBuf::from("/src/ordo");
        assert_eq!(plan_of(resolve(&area, Some(&origin), "p1")), "ordo-p1");
        let clone = area.join("ordo-p1").join(CLONE);
        assert_eq!(plan_of(resolve(&area, Some(&clone), "p1")), "ordo-p1");
        assert_eq!(plan_of(resolve(&area, None, "p2")), "ordo-p2");
        let renamed = PathBuf::from("/src/ordo-renamed");
        assert_eq!(plan_of(resolve(&area, Some(&renamed), "p2")), "ordo-p2");
        let _ = std::fs::remove_dir_all(&area);
    }

    #[rustfmt::skip]
    #[test]
    fn a_scratch_is_of_a_plan_by_stem_and_origin() {
        let area = area_with("of-plan", &[("ordo-p1", "p1", "/src/ordo")]);
        let scratch = open(&area.join("ordo-p1")).unwrap_or_else(|e| panic!("{e}"));
        let rows: [(&str, &str, bool); 3] = [
            ("/src/ordo",  "p1", true),
            ("/src/other", "p1", false),
            ("/src/ordo",  "p2", false),
        ];
        for (origin, stem, want) in rows {
            assert_eq!(of_plan(&scratch, Path::new(origin), stem), want, "{origin} {stem}");
        }
        let _ = std::fs::remove_dir_all(&area);
    }

    #[test]
    fn only_executed_scratches_of_the_plan_are_offered() {
        let area = area_with(
            "executed-of",
            &[
                ("ordo-p1", "p1", "/src/ordo"),
                ("ordo-p2", "p2", "/src/ordo"),
            ],
        );
        let found =
            executed_of(&area, Path::new("/src/ordo"), "p1", &[]).unwrap_or_else(|e| panic!("{e}"));
        assert!(found.is_empty(), "never generated, never run: {found:?}");
        let missing = area.join("missing");
        let none = executed_of(&missing, Path::new("/src/ordo"), "p1", &[]);
        assert!(none.is_ok_and(|v| v.is_empty()));
        let _ = std::fs::remove_dir_all(&area);
    }

    #[test]
    fn sizes_read_in_megabytes() {
        assert_eq!(megabytes(0), "0.0 MB");
        assert_eq!(megabytes(1_503_238_553), "1433.6 MB");
    }

    #[test]
    fn the_clone_of_another_plan_is_refused() {
        let area = area_with(
            "wrong",
            &[
                ("ordo-p1", "p1", "/src/ordo"),
                ("ordo-p2", "p2", "/src/ordo"),
            ],
        );
        let clone = area.join("ordo-p1").join(CLONE);
        let err = resolve(&area, Some(&clone), "p2")
            .err()
            .unwrap_or_else(|| panic!("it resolved"));
        assert!(matches!(err, ScratchError::WrongStem { .. }), "{err}");
        assert!(err.to_string().contains("`p1`, not of `p2`"), "{err}");
        let _ = std::fs::remove_dir_all(&area);
    }

    #[test]
    fn two_origins_with_one_stem_are_refused_from_elsewhere() {
        let area = area_with("two", &[("a-p1", "p1", "/src/a"), ("b-p1", "p1", "/src/b")]);
        let err = resolve(&area, None, "p1")
            .err()
            .unwrap_or_else(|| panic!("it resolved"));
        let text = err.to_string();
        assert!(
            text.starts_with("2 scratches have the plan `p1`: "),
            "{text}"
        );
        assert!(
            text.contains("(origin /src/a)") && text.contains("(origin /src/b)"),
            "{text}"
        );
        // From one of the origins, it is that origin's.
        assert_eq!(
            plan_of(resolve(&area, Some(Path::new("/src/b")), "p1")),
            "b-p1"
        );
        let _ = std::fs::remove_dir_all(&area);
    }

    #[test]
    fn no_scratch_says_where_to_make_it() {
        let area = area_with("none", &[]);
        let err = resolve(&area, None, "p9")
            .err()
            .unwrap_or_else(|| panic!("it resolved"));
        assert_eq!(
            err.to_string(),
            "no scratch for `p9`; make it in the origin repository with `planrun scratch new p9`"
        );
        let _ = std::fs::remove_dir_all(&area);
    }

    #[test]
    fn scratch_toml_is_strict() {
        let info = Info {
            schema: 1,
            origin: "/r".to_owned(),
            origin_url: None,
            base: "0".repeat(40),
            plan: "p".to_owned(),
            created: 1,
        };
        let text = toml::to_string(&info).unwrap_or_else(|e| panic!("{e}"));
        let back: Info = toml::from_str(&text).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(back, info);
        assert!(toml::from_str::<Info>(&format!("{text}extra = 1\n")).is_err());
    }
}
