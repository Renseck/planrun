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
