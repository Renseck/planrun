//! A failing script's full output, kept beside the scratch's clone where it outlives the run
//! folder (D118): `<scratch>/kept/<yyyyMMdd-HHmmss>-<task id>-s<step>-a<action>.log`, UTC, a
//! header and every output line, at most [`MAX_BYTES`] of output per file and [`MAX_FILES`]
//! files per scratch.

use std::path::{Path, PathBuf};

use planrun_exec::shell::{OutLine, Stream};

/// The most output bytes one file keeps: past it, the first [`HEAD_BYTES`], an elision line,
/// and the last bytes, cut at line boundaries.
pub const MAX_BYTES: usize = 1024 * 1024;
/// The bytes kept from the start of output longer than [`MAX_BYTES`].
pub const HEAD_BYTES: usize = 64 * 1024;
/// The most files a scratch's `kept/` holds; a new file past it removes the oldest by name.
pub const MAX_FILES: usize = 20;

/// What the header says about the script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    /// The first header line: planrun's version, the range, the scratch and the run.
    pub run: String,
    /// The task's id.
    pub task: String,
    /// The step, from 1.
    pub step: usize,
    /// The action in its step, from 1.
    pub action: usize,
    /// The command's first line.
    pub command: String,
    /// How it ended (`Exited(1)`), or what stopped the run.
    pub status: String,
    /// Why it failed: the mismatch question's lines (D116), or the question that stopped it.
    pub why: Vec<String>,
}

/// The file's name: `<yyyyMMdd-HHmmss>-<task id>-s<step>-a<action>.log`, the time in UTC.
pub fn file_name(ms: u64, failure: &Failure) -> String {
    format!(
        "{}-{}-s{}-a{}.log",
        stamp(ms),
        failure.task,
        failure.step,
        failure.action
    )
}

/// `yyyyMMdd-HHmmss` in UTC (std has no time zone; D94).
fn stamp(ms: u64) -> String {
    let secs = ms / 1000;
    let (y, m, d) = civil(secs / 86_400);
    format!(
        "{y:04}{m:02}{d:02}-{:02}{:02}{:02}",
        (secs / 3600) % 24,
        (secs / 60) % 60,
        secs % 60
    )
}

/// `yyyy-MM-ddTHH:mm:ssZ` in UTC, for milliseconds since the epoch.
pub fn utc(ms: u64) -> String {
    let secs = ms / 1000;
    let (y, m, d) = civil(secs / 86_400);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        (secs / 3600) % 24,
        (secs / 60) % 60,
        secs % 60
    )
}

/// Days since the epoch as a UTC date: Howard Hinnant's days-to-civil.
fn civil(days: u64) -> (i64, i64, i64) {
    let z = i64::try_from(days).unwrap_or(0) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2), month, day)
}

/// The file's text, LF: the header, `---`, then every output line, stderr lines prefixed `! `,
/// cut by [`cut`].
pub fn text(failure: &Failure, lines: &[OutLine]) -> String {
    let mut out = format!(
        "{}\ntask {}, step {}, action {}: {}\nstatus: {}\n",
        failure.run, failure.task, failure.step, failure.action, failure.command, failure.status
    );
    for why in &failure.why {
        out.push_str(&format!("why: {why}\n"));
    }
    out.push_str("---\n");
    let body: Vec<String> = lines
        .iter()
        .map(|l| {
            let text = l.text.trim_end_matches('\r');
            match l.stream {
                Stream::Stderr => format!("! {text}"),
                Stream::Stdout => text.to_owned(),
            }
        })
        .collect();
    out.push_str(&cut(&body));
    out
}

/// The lines, one per line; past [`MAX_BYTES`], the first lines within [`HEAD_BYTES`], a line
/// `… <n> lines left out …`, and the last lines within the rest. The tail is where a test
/// summary is.
pub fn cut(lines: &[String]) -> String {
    let size = |l: &String| l.len() + 1;
    let join = |ls: &[String]| ls.iter().map(|l| format!("{l}\n")).collect::<String>();
    if lines.iter().map(size).sum::<usize>() <= MAX_BYTES {
        return join(lines);
    }
    let mut head = 0;
    let mut used = 0;
    while head < lines.len() && used + size(&lines[head]) <= HEAD_BYTES {
        used += size(&lines[head]);
        head += 1;
    }
    let mut tail = lines.len();
    let mut used = 0;
    while tail > head && used + size(&lines[tail - 1]) <= MAX_BYTES - HEAD_BYTES {
        used += size(&lines[tail - 1]);
        tail -= 1;
    }
    format!(
        "{}… {} lines left out …\n{}",
        join(&lines[..head]),
        tail - head,
        join(&lines[tail..])
    )
}

/// Writes `text` as `dir/name`, first removing the oldest files by name so `dir` holds at most
/// [`MAX_FILES`] with the new one. Returns the new file's path.
pub fn write(dir: &Path, name: &str, text: &str) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let mut old: Vec<PathBuf> = std::fs::read_dir(dir)?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .collect();
    old.sort();
    let excess = (old.len() + 1).saturating_sub(MAX_FILES);
    for path in old.iter().take(excess) {
        std::fs::remove_file(path)?;
    }
    let path = dir.join(name);
    std::fs::write(&path, text)?;
    Ok(path)
}

#[cfg(test)]
#[path = "kept_tests.rs"]
mod tests;
