//! The commits of `<base>..<head>`, one per task (D105), read from git only: blob contents come
//! from the object store, never from a working tree.

use std::sync::OnceLock;

use planrun_exec::git::Git;
use regex::Regex;

use crate::GenerateError;

/// What a commit does to one path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// `A`.
    Added,
    /// `M`.
    Modified,
    /// `D`.
    Deleted,
}

/// One path a commit changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// What happens to it.
    pub status: Status,
    /// The repository path.
    pub path: String,
}

/// One task's commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    /// Its full id.
    pub id: String,
    /// Its parent's full id.
    pub parent: String,
    /// The task id from the subject (`P12-T3`).
    pub task: String,
    /// The phase (`P12`).
    pub phase: String,
    /// The ordinal (`3`).
    pub ordinal: u32,
    /// The title after the id.
    pub title: String,
    /// The paths it changes, in git's order.
    pub changes: Vec<Change>,
}

fn subject_re() -> Option<&'static Regex> {
    static RE: OnceLock<Option<Regex>> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^(?P<id>(?P<phase>[A-Z]\d+[a-z]?(?:-\d+)?)-T(?P<ord>\d+)): (?P<title>.+)$")
            .ok()
    })
    .as_ref()
}

/// A task id, its phase and ordinal, and the title, from `<phase>-T<n>: <title>`.
pub fn parse_subject(subject: &str) -> Option<(String, String, u32, String)> {
    let caps = subject_re()?.captures(subject)?;
    Some((
        caps["id"].to_owned(),
        caps["phase"].to_owned(),
        caps["ord"].parse().ok()?,
        caps["title"].to_owned(),
    ))
}

fn text(out: &[u8]) -> String {
    String::from_utf8_lossy(out).into_owned()
}

/// The full id of revision `rev`.
pub fn resolve(git: &Git, rev: &str) -> Result<String, GenerateError> {
    Ok(git.rev_parse(&[&format!("{rev}^{{commit}}")])?)
}

/// The commits of `base..head`, oldest first. Refused: a merge, a `fixup!` or `squash!` commit,
/// a subject without a task id. `base..base` is no commit at all, which is legal.
pub fn commits(git: &Git, base: &str, head: &str) -> Result<Vec<Commit>, GenerateError> {
    let range = format!("{base}..{head}");
    let list = text(&git.run(&["rev-list", "--reverse", "--parents", &range], None, &[])?);
    let mut found = Vec::new();
    for line in list.lines().filter(|l| !l.is_empty()) {
        let ids: Vec<&str> = line.split(' ').collect();
        let [id, parent] = ids.as_slice() else {
            return Err(GenerateError::Range(format!(
                "{} is a merge or a root commit: a plan is one commit per task on one line",
                ids.first().copied().unwrap_or("?")
            )));
        };
        let subject = text(&git.run(&["log", "-1", "--format=%s", id], None, &[])?)
            .trim_end()
            .to_owned();
        if subject.starts_with("fixup!") || subject.starts_with("squash!") {
            return Err(GenerateError::Range(format!(
                "{id} is `{subject}`: autosquash first (`git rebase -i --autosquash {base}`)"
            )));
        }
        let Some((task, phase, ordinal, title)) = parse_subject(&subject) else {
            return Err(GenerateError::Range(format!(
                "{id}: `{subject}` does not start with a task id (`P12-T1: title`)"
            )));
        };
        found.push(Commit {
            id: (*id).to_owned(),
            parent: (*parent).to_owned(),
            task,
            phase,
            ordinal,
            title,
            changes: changes(git, parent, id)?,
        });
    }
    Ok(found)
}

fn changes(git: &Git, parent: &str, id: &str) -> Result<Vec<Change>, GenerateError> {
    let out = text(&git.run(
        &["diff", "--name-status", "--no-renames", "-z", parent, id],
        None,
        &[],
    )?);
    let mut words = out.split('\0').filter(|w| !w.is_empty());
    let mut found = Vec::new();
    while let (Some(status), Some(path)) = (words.next(), words.next()) {
        let status = match status {
            "A" => Status::Added,
            "M" => Status::Modified,
            "D" => Status::Deleted,
            other => {
                return Err(GenerateError::Range(format!(
                    "{id}: `{other} {path}` is a change a plan cannot carry (a type change)"
                )));
            }
        };
        found.push(Change {
            status,
            path: path.to_owned(),
        });
    }
    Ok(found)
}

/// The bytes of `path` at `commit`, exactly as stored.
pub fn blob(git: &Git, commit: &str, path: &str) -> Result<Vec<u8>, GenerateError> {
    Ok(git.run(
        &["cat-file", "blob", &format!("{commit}:{path}")],
        None,
        &[],
    )?)
}

/// The blob id of `path` at `commit`, or `None` when it is absent there.
pub fn blob_id(git: &Git, commit: &str, path: &str) -> Result<Option<String>, GenerateError> {
    let out = git.run(
        &["ls-tree", "-z", "--full-tree", commit, "--", path],
        None,
        &[],
    )?;
    let out = text(&out);
    Ok(out
        .split('\0')
        .find(|e| !e.is_empty())
        .and_then(|entry| entry.split_whitespace().nth(2))
        .map(str::to_owned))
}

/// The tree id of `commit`.
pub fn tree(git: &Git, commit: &str) -> Result<String, GenerateError> {
    Ok(git.rev_parse(&[&format!("{commit}^{{tree}}")])?)
}

/// `git diff` of `path` between the commit's parent and the commit, as a plan carries it.
pub fn diff(git: &Git, commit: &Commit, path: &str) -> Result<String, GenerateError> {
    let out = git.run(
        &[
            "diff",
            "--no-renames",
            "--no-color",
            "--no-ext-diff",
            "--no-textconv",
            &commit.parent,
            &commit.id,
            "--",
            path,
        ],
        None,
        &[],
    )?;
    Ok(text(&out))
}

/// Whether the `git diff` of `path` carries a mode (an executable bit, a symbolic link).
pub fn has_mode(diff: &str) -> bool {
    diff.lines().take(4).any(|l| {
        l.starts_with("old mode")
            || l.starts_with("new mode")
            || (l.starts_with("new file mode") && !l.ends_with("100644"))
            || (l.starts_with("deleted file mode") && !l.ends_with("100644"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_subject_names_its_task() {
        let got = parse_subject("P12-T3: the writer");
        assert_eq!(
            got,
            Some(("P12-T3".into(), "P12".into(), 3, "the writer".into()))
        );
        assert!(parse_subject("M8-T1: x").is_some());
        assert!(parse_subject("P3c-1-T2: x").is_some());
        for bad in ["Task 1: x", "P12-T3 no colon", "p12-T3: x", "P12-T3:"] {
            assert!(parse_subject(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn a_mode_line_is_seen() {
        assert!(has_mode(
            "diff --git a/x b/x\nold mode 100644\nnew mode 100755\n"
        ));
        assert!(has_mode("diff --git a/x b/x\nnew file mode 100755\n"));
        assert!(!has_mode(
            "diff --git a/x b/x\nnew file mode 100644\nindex 0..1\n"
        ));
    }
}
