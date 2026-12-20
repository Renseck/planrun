//! Commits and prose to the draft plan (D105): task order, the quality floor, file blocks by the
//! full-contents threshold, derived changes with their `Import-Module DevReady`, the verify and
//! commit steps. Nothing runs here.

use std::sync::OnceLock;

use planrun_exec::git::Git;
use planrun_exec::policy::DevReadyEffects;
use planrun_model::{ChangeKind, GeneratedMarker, ObjectId, PathPattern, RepoPath};
use planrun_parse::write::{Block, WriteEntry, WriteExpect, WritePlan, WriteStep, WriteTask};
use regex::Regex;

use crate::encode;
use crate::history::{self, Commit, Status};
use crate::prose::{Prose, ProseTask};
use crate::{ContentRefusal, GenerateError};

/// A modified file of up to this many lines is written as full contents (planbuild's
/// `FULL_LIMIT`, D105); an added file always is.
pub const FULL_LIMIT: usize = 220;

/// A file larger than this is not written into a plan.
pub const MAX_BYTES: usize = 1 << 20;

/// What the build needs.
pub struct Inputs<'a> {
    /// git in the scratch clone.
    pub git: &'a Git,
    /// The base commit, full id.
    pub base: &'a str,
    /// The head commit, full id.
    pub head: &'a str,
    /// The prose file.
    pub prose: &'a Prose,
    /// The prose file's SHA-256.
    pub prose_hash: &'a str,
    /// DevReady's classes, to see a DevReady call in a derived command.
    pub effects: &'a DevReadyEffects,
}

/// The draft and what the run needs to know about each task.
#[derive(Debug, Clone)]
pub struct Built {
    /// The draft: no summary lines, no blob ids, marker `verified=no`.
    pub plan: WritePlan,
    /// Per task, in plan order.
    pub tasks: Vec<BuiltTask>,
}

/// One task as built.
#[derive(Debug, Clone)]
pub struct BuiltTask {
    /// Its id.
    pub id: String,
    /// Its commit; `None` for a `commit = false` task.
    pub commit: Option<Commit>,
    /// The commands the run skips: their index and why.
    pub skips: Vec<(usize, String)>,
    /// The paths derived commands produce.
    pub derived: Vec<String>,
    /// How many Manual paragraphs `pre` holds.
    pub manual: usize,
}

fn regex(slot: &'static OnceLock<Option<Regex>>, pattern: &str) -> Option<&'static Regex> {
    slot.get_or_init(|| Regex::new(pattern).ok()).as_ref()
}

fn is_manual(text: &str) -> bool {
    static RE: OnceLock<Option<Regex>> = OnceLock::new();
    regex(&RE, r"(?i)\bby hand\b|\bRens runs\b|\bmanual step\b").is_some_and(|r| r.is_match(text))
}

fn sets_gate(command: &str) -> bool {
    static RE: OnceLock<Option<Regex>> = OnceLock::new();
    regex(&RE, r"\$gate\s*=\s*\$LASTEXITCODE").is_some_and(|r| r.is_match(command))
}

fn task_id(id: &str) -> Option<(String, u32)> {
    static RE: OnceLock<Option<Regex>> = OnceLock::new();
    let caps = regex(&RE, r"^(?P<phase>[A-Z]\d+[a-z]?(?:-\d+)?)-T(?P<ord>\d+)$")?.captures(id)?;
    Some((caps["phase"].to_owned(), caps["ord"].parse().ok()?))
}

fn refused(message: impl Into<String>) -> GenerateError {
    GenerateError::Refused(message.into())
}

/// Paragraphs of Markdown, split on blank lines.
fn paragraphs(text: &str) -> Vec<String> {
    text.replace("\r\n", "\n")
        .split("\n\n")
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Builds the draft.
pub fn build(inputs: &Inputs<'_>) -> Result<Built, GenerateError> {
    let prose = inputs.prose;
    if prose.goal.trim().is_empty() || prose.intro.trim().is_empty() {
        return Err(refused(
            "the prose file's `goal` and `intro` must not be empty",
        ));
    }
    let commits = history::commits(inputs.git, inputs.base, inputs.head)?;
    let order = order(&commits, prose)?;
    let mut tasks = Vec::new();
    let mut built = Vec::new();
    let mut refusals = Vec::new();
    for (id, commit) in order {
        let entry = prose
            .tasks
            .get(&id)
            .ok_or_else(|| refused(format!("{id} has no entry in the prose file")))?;
        let (task, info) = build_task(inputs, &id, commit, entry, &mut refusals)?;
        tasks.push(task);
        built.push(info);
    }
    if !refusals.is_empty() {
        return Err(GenerateError::Content(refusals));
    }
    let marker = GeneratedMarker {
        format: "assay".into(),
        planrun: env!("CARGO_PKG_VERSION").into(),
        base: object(inputs.base)?,
        head: object(inputs.head)?,
        prose: inputs.prose_hash.into(),
        tasks: vec!["000000000000".into(); tasks.len()],
        verified: false,
        reused: 0,
        sha256: "".into(),
    };
    Ok(Built {
        plan: WritePlan {
            marker: Some(marker),
            intro: intro(prose),
            tasks,
            outro: prose.outro.as_ref().map(|o| format!("{}\n", o.trim_end())),
        },
        tasks: built,
    })
}

fn object(id: &str) -> Result<ObjectId, GenerateError> {
    ObjectId::parse(id).map_err(|e| GenerateError::Range(e.to_string()))
}

/// The plan's Markdown before `## Tasks`.
pub fn intro(prose: &Prose) -> String {
    let mut text = format!(
        "# {}\n\n**Goal:** {}\n\n{}\n",
        prose.title.trim(),
        prose.goal.trim(),
        prose.intro.trim()
    );
    if !prose.decisions.is_empty() {
        text.push_str("\n## Stated decisions made while building\n\n");
        for (n, d) in prose.decisions.iter().enumerate() {
            text.push_str(&format!("{}. {}\n", n + 1, d.trim()));
        }
    }
    text
}

/// Every task, commit tasks and `commit = false` ones, by ordinal (D105, review B3).
fn order(
    commits: &[Commit],
    prose: &Prose,
) -> Result<Vec<(String, Option<Commit>)>, GenerateError> {
    let mut tasks: Vec<(u32, String, String, Option<Commit>)> = Vec::new();
    let mut last = 0;
    for c in commits {
        if c.ordinal <= last {
            return Err(refused(format!(
                "{}: task ordinals must rise in commit order ({} comes after T{last})",
                c.id, c.task
            )));
        }
        last = c.ordinal;
        tasks.push((c.ordinal, c.phase.clone(), c.task.clone(), Some(c.clone())));
    }
    for (id, entry) in &prose.tasks {
        let has_commit = commits.iter().any(|c| c.task == *id);
        if entry.commit && !has_commit {
            return Err(refused(format!(
                "the prose file describes {id}, which no commit of the range is"
            )));
        }
        if !entry.commit && has_commit {
            return Err(refused(format!(
                "{id} has a commit but says `commit = false`"
            )));
        }
        if entry.commit {
            continue;
        }
        let (phase, ordinal) =
            task_id(id).ok_or_else(|| refused(format!("`{id}` is not a task id")))?;
        tasks.push((ordinal, phase, id.clone(), None));
    }
    tasks.sort_by_key(|t| t.0);
    if let Some(w) = tasks.windows(2).find(|w| w[0].0 == w[1].0) {
        return Err(refused(format!(
            "{} and {} share an ordinal",
            w[0].2, w[1].2
        )));
    }
    if let Some(t) = tasks.iter().find(|t| t.1 != tasks[0].1) {
        return Err(refused(format!(
            "{} is of another phase than {}: one plan, one phase",
            t.2, tasks[0].2
        )));
    }
    Ok(tasks.into_iter().map(|(_, _, id, c)| (id, c)).collect())
}

fn build_task(
    inputs: &Inputs<'_>,
    id: &str,
    commit: Option<Commit>,
    entry: &ProseTask,
    refusals: &mut Vec<ContentRefusal>,
) -> Result<(WriteTask, BuiltTask), GenerateError> {
    if entry.goal.trim().is_empty() {
        return Err(refused(format!("{id}: the goal is empty")));
    }
    let verify_none = entry
        .verify
        .as_deref()
        .and_then(|v| v.strip_prefix("none:"))
        .is_some_and(|reason| !reason.trim().is_empty());
    if entry.commands.is_empty() && !verify_none {
        return Err(refused(format!(
            "{id}: no verify command; say `verify = \"none: <reason>\"` when it has none"
        )));
    }
    if let Some((_, last)) = entry.commands.last()
        && commit.is_some()
        && !sets_gate(last)
    {
        return Err(refused(format!(
            "{id}: the last command must set `$gate = $LASTEXITCODE`"
        )));
    }
    if let Some(s) = entry
        .skip
        .iter()
        .find(|s| s.command >= entry.commands.len())
    {
        return Err(refused(format!(
            "{id}: skip names command {}, which is not there",
            s.command
        )));
    }
    if let Some(s) = entry.skip.iter().find(|s| is_manual(&s.reason)) {
        return Err(refused(format!(
            "{id}: the reason for skipping command {} reads as a manual step (\"by hand\"); \
             it goes into the verification note, which holds none: reword it",
            s.command
        )));
    }
    let mut intro = vec![Block::Note(format!("**Goal:** {}", entry.goal.trim()))];
    for note in entry.notes.as_deref().map(paragraphs).unwrap_or_default() {
        if is_manual(&note) {
            return Err(refused(format!(
                "{id}: a note reads as a manual step (\"by hand\"): put it in `pre`"
            )));
        }
        intro.push(Block::Note(note));
    }
    let pre = entry.pre.as_deref().map(paragraphs).unwrap_or_default();
    if let Some(p) = pre.iter().find(|p| !is_manual(p)) {
        return Err(refused(format!(
            "{id}: a `pre` paragraph must say \"by hand\" or \"manual step\": {p}"
        )));
    }
    let manual = pre.len();
    intro.extend(pre.into_iter().map(Block::Manual));
    let title = match (&commit, &entry.title) {
        (Some(c), _) => c.title.clone(),
        (None, Some(t)) => t.clone(),
        (None, None) => {
            return Err(refused(format!(
                "{id}: a task without a commit needs a title"
            )));
        }
    };
    let (files, derived, mut steps) = match &commit {
        Some(c) => files(inputs, c, entry, refusals)?,
        None => (Vec::new(), Vec::new(), Vec::new()),
    };
    if !entry.commands.is_empty() {
        let mut blocks = Vec::new();
        for (label, command) in &entry.commands {
            blocks.push(Block::Note(format!(
                "{}:",
                label.trim().trim_end_matches(':')
            )));
            blocks.push(script(command));
        }
        steps.push(WriteStep {
            title: "verify".to_owned(),
            blocks,
        });
    }
    if let Some(c) = &commit {
        steps.push(commit_step(id, c, !entry.commands.is_empty()));
    }
    let task = WriteTask {
        id: id.to_owned(),
        title,
        files,
        intro,
        steps,
    };
    let info = BuiltTask {
        id: id.to_owned(),
        commit,
        skips: entry
            .skip
            .iter()
            .map(|s| (s.command, s.reason.clone()))
            .collect(),
        derived,
        manual,
    };
    Ok((task, info))
}

fn script(command: &str) -> Block {
    let body = command.replace("\r\n", "\n");
    let body = format!("{}\n", body.trim_end_matches('\n'));
    Block::Script {
        body,
        expect: WriteExpect::Lines {
            exit: 0,
            lines: String::new(),
        },
    }
}

type Files = (Vec<WriteEntry>, Vec<String>, Vec<WriteStep>);

/// The Files list, the derived paths, and the steps that write the files and run the derived
/// commands. A file plan text cannot carry goes into `refusals` instead of a block (D120).
fn files(
    inputs: &Inputs<'_>,
    commit: &Commit,
    entry: &ProseTask,
    refusals: &mut Vec<ContentRefusal>,
) -> Result<Files, GenerateError> {
    let id = &commit.task;
    let globs = entry
        .derived
        .iter()
        .flat_map(|d| d.paths.iter())
        .map(|g| {
            PathPattern::discovery_glob(g).map_err(|e| refused(format!("{id}: derived paths: {e}")))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let is_derived =
        |path: &str| RepoPath::new(path).is_ok_and(|p| globs.iter().any(|g| g.matches(&p)));
    if let Some(g) = globs.iter().find(|g| {
        !commit
            .changes
            .iter()
            .any(|c| RepoPath::new(&c.path).is_ok_and(|p| g.matches(&p)))
    }) {
        return Err(refused(format!(
            "{id}: the derived paths `{}` match no path the commit changes",
            g.as_str()
        )));
    }
    let mut entries = Vec::new();
    let mut derived = Vec::new();
    let mut blocks = Vec::new();
    let mut encoded = Vec::new();
    for change in &commit.changes {
        let path = &change.path;
        let produced = is_derived(path) && change.status != Status::Deleted;
        let bytes = if produced || change.status == Status::Deleted {
            None
        } else {
            Some(history::blob(inputs.git, &commit.id, path)?)
        };
        let own = bytes
            .as_deref()
            .filter(|b| b.len() <= MAX_BYTES && unwritable(b).is_some())
            .map(|b| encode::derived(path, b));
        let kind = match (change.status, produced || own.is_some()) {
            (_, true) => ChangeKind::Generated,
            (Status::Added, _) => ChangeKind::Create,
            (Status::Modified, _) => ChangeKind::Modify,
            (Status::Deleted, _) => ChangeKind::Delete,
        };
        entries.push(WriteEntry {
            change: kind,
            path: path.clone(),
            blob: None,
        });
        if produced {
            derived.push(path.clone());
            continue;
        }
        if let Some(own) = own {
            derived.push(path.clone());
            encoded.push(own);
            continue;
        }
        match file_block(inputs.git, commit, entry, change.status, path, bytes)? {
            Ok(block) => blocks.push(block),
            Err(why) => refusals.push(ContentRefusal {
                task: commit.task.clone(),
                path: path.clone(),
                why,
            }),
        }
    }
    let mut steps = Vec::new();
    if !blocks.is_empty() {
        steps.push(WriteStep {
            title: "write the files".to_owned(),
            blocks,
        });
    }
    if !entry.derived.is_empty() || !encoded.is_empty() {
        let mut blocks = Vec::new();
        for d in &entry.derived {
            blocks.push(Block::Note("Derived change:".to_owned()));
            blocks.push(script(&with_import(&d.run, inputs.effects)));
        }
        for d in encoded {
            blocks.push(Block::Note(d.note));
            blocks.push(script(&d.script));
        }
        steps.push(WriteStep {
            title: "derived changes".to_owned(),
            blocks,
        });
    }
    Ok((entries, derived, steps))
}

/// Whether `c` is a character plan text cannot carry: a C0 control other than TAB and LF, DEL,
/// or a C1 control (D120). The parser turns CR into LF; the others would reach the terminal
/// that shows the plan.
pub fn is_control(c: char) -> bool {
    c.is_control() && c != '\t' && c != '\n'
}

/// A control character's name in a refusal or a marker: `CR`, `ESC`, `NUL`, else `U+XXXX`.
pub fn control_name(c: char) -> String {
    match c {
        '\r' => "CR".to_owned(),
        '\u{1b}' => "ESC".to_owned(),
        '\0' => "NUL".to_owned(),
        _ => format!("U+{:04X}", u32::from(c)),
    }
}

/// Why `bytes` cannot be written as plan text, or `None` (D120): more than 1 MiB, not UTF-8,
/// or control characters, named in the order they first occur.
pub fn unwritable(bytes: &[u8]) -> Option<String> {
    if bytes.len() > MAX_BYTES {
        return Some(
            "larger than 1 MiB: make it a derived change (a prose `derived` entry)".to_owned(),
        );
    }
    let Ok(text) = std::str::from_utf8(bytes) else {
        return Some("not UTF-8 text (binary): make it a derived change".to_owned());
    };
    let mut found: Vec<char> = Vec::new();
    for c in text.chars().filter(|c| is_control(*c)) {
        if !found.contains(&c) {
            found.push(c);
        }
    }
    if found.is_empty() {
        return None;
    }
    let names: Vec<String> = found.into_iter().map(control_name).collect();
    Some(format!(
        "control characters ({}), which plan text cannot carry: make it a derived change",
        names.join(", ")
    ))
}

/// The block that writes `path` (its blob `bytes`, `None` for a deleted file), or why plan
/// text cannot carry it (D120); planrun derives a file with control characters or that is not
/// UTF-8 before this (D123), so the reason left is the size.
fn file_block(
    git: &Git,
    commit: &Commit,
    entry: &ProseTask,
    status: Status,
    path: &str,
    bytes: Option<Vec<u8>>,
) -> Result<Result<Block, String>, GenerateError> {
    let Some(bytes) = bytes.filter(|_| status != Status::Deleted) else {
        return Ok(Ok(Block::Delete {
            path: path.to_owned(),
        }));
    };
    if let Some(why) = unwritable(&bytes) {
        return Ok(Err(why));
    }
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let diff = history::diff(git, commit, path)?;
    let lines = text.lines().count();
    let full = status == Status::Added
        || entry.full.iter().any(|p| p == path)
        || (lines <= FULL_LIMIT && !entry.diff.iter().any(|p| p == path));
    if full && !history::has_mode(&diff) && (text.is_empty() || text.ends_with('\n')) {
        return Ok(Ok(Block::Write {
            path: path.to_owned(),
            body: text,
        }));
    }
    Ok(Ok(Block::Patch {
        path: path.to_owned(),
        patch: diff,
    }))
}

/// `run` with `Import-Module DevReady` first when it calls a function DevReady's effects file
/// lists and does not import the module itself (D102, review B1).
pub fn with_import(run: &str, effects: &DevReadyEffects) -> String {
    let run = run.replace("\r\n", "\n");
    let calls = run
        .split(|c: char| c.is_whitespace() || ";|(){}".contains(c))
        .any(|w| !w.is_empty() && effects.lists(&w.to_lowercase()));
    let imports = run
        .lines()
        .next()
        .is_some_and(|l| l.trim().eq_ignore_ascii_case("Import-Module DevReady"));
    if calls && !imports {
        format!("Import-Module DevReady\n{run}")
    } else {
        run
    }
}

fn quote(path: &str) -> String {
    format!("'{}'", path.replace('\'', "''"))
}

fn commit_step(id: &str, commit: &Commit, gated: bool) -> WriteStep {
    let paths: Vec<String> = commit.changes.iter().map(|c| quote(&c.path)).collect();
    let message = quote(&format!("{id}: {}", commit.title));
    let add = format!("git add -- {}", paths.join(" "));
    let body = if gated {
        format!(
            "if ($gate -eq 0) {{\n  {add}\n  git commit -q -m {message}\n  \"committed {id}\"\n}} \
             else {{ \"the gate failed (exit code $gate): fix the task before committing\" }}\n"
        )
    } else {
        format!("{add}\ngit commit -q -m {message}\n\"committed {id}\"\n")
    };
    let mut blocks = Vec::new();
    if gated {
        blocks.push(Block::Note(
            "Only the task's paths are staged, only when the gate's exit code above was 0:"
                .to_owned(),
        ));
    }
    blocks.push(Block::Script {
        body,
        expect: WriteExpect::Lines {
            exit: 0,
            lines: String::new(),
        },
    });
    WriteStep {
        title: "commit".to_owned(),
        blocks,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_with_tab_and_lf_is_written() {
        assert_eq!(unwritable(b"a\tb\nc\n"), None);
        assert_eq!(unwritable("caf\u{e9} \u{2014}\n".as_bytes()), None);
    }

    #[test]
    fn control_characters_are_named_in_order() {
        let why = unwritable(b"a\x1b[0m\r\n\x1b\x07\r\n").unwrap_or_default();
        assert!(
            why.starts_with("control characters (ESC, CR, U+0007), "),
            "{why}"
        );
    }

    #[test]
    fn del_nul_and_c1_controls_count() {
        for (bytes, name) in [
            (&b"\x7f"[..], "U+007F"),
            (&b"\x00"[..], "NUL"),
            ("\u{85}".as_bytes(), "U+0085"),
            (&b"\x0c"[..], "U+000C"),
        ] {
            let why = unwritable(bytes).unwrap_or_default();
            assert!(why.contains(&format!("({name})")), "{name}: {why}");
        }
    }

    #[test]
    fn binary_and_large_files_are_refused() {
        assert!(unwritable(&[0xff, 0xfe]).is_some_and(|w| w.starts_with("not UTF-8")));
        let big = vec![b'a'; MAX_BYTES + 1];
        assert!(unwritable(&big).is_some_and(|w| w.starts_with("larger than 1 MiB")));
    }
}
