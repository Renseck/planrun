//! `planrun generate` (decision D105): run in the origin repository; the scratch named by
//! `--scratch` holds the commits and the prose file.

use std::path::PathBuf;

use planrun_exec::git::Git;
use planrun_exec::scratch;
use planrun_generate::run::{self, Request};
use planrun_generate::verdict::Verdict;

use crate::{OK, PLAN_ERRORS, USAGE};

/// The flags of `planrun generate`.
#[derive(Debug, Clone)]
pub struct Args {
    /// `<base>..<head>`, revisions of the scratch clone.
    pub range: String,
    /// The plan stem the scratch was made for.
    pub scratch: String,
    /// Where the plan goes.
    pub output: PathBuf,
    /// The previous plan (`--since`).
    pub since: Option<PathBuf>,
    /// `--resume`.
    pub resume: bool,
    /// `--no-replay`.
    pub no_replay: bool,
    /// `--keep-run`.
    pub keep_run: bool,
    /// `--json`.
    pub json: bool,
}

/// Runs `planrun generate`.
pub fn generate(args: &Args, out: &mut String) -> u8 {
    let Some((base, head)) = args
        .range
        .split_once("..")
        .filter(|(b, h)| !b.is_empty() && !h.is_empty() && !h.starts_with('.'))
    else {
        out.push_str("planrun: the range is `<base>..<head>`\n");
        return USAGE;
    };
    let scratch = match find(&args.scratch, out) {
        Ok(scratch) => scratch,
        Err(code) => return code,
    };
    let request = Request {
        scratch,
        base: base.to_owned(),
        head: head.to_owned(),
        output: args.output.clone(),
        since: args.since.clone(),
        resume: args.resume,
        replay: !args.no_replay,
        keep_run: args.keep_run,
        env: Vec::new(),
    };
    let generated = run::generate(&request, &mut |line| eprintln!("{line}"));
    let (verdict, code) = match generated.result {
        Ok(verdict) => (verdict, OK),
        Err(e) => {
            let mut verdict = Verdict::failed(e.code(), e.to_string());
            verdict.kept = generated
                .kept
                .iter()
                .map(|p| p.display().to_string())
                .collect();
            (verdict, PLAN_ERRORS)
        }
    };
    if args.json {
        out.push_str(&verdict.json());
        out.push('\n');
        return code;
    }
    match (&verdict.error, &verdict.plan) {
        (Some(e), _) => {
            out.push_str(&format!("planrun: error[{}]: {}\n", e.code, e.message));
            for path in &verdict.kept {
                out.push_str(&format!("planrun: kept {path}\n"));
            }
        }
        (None, Some(plan)) => out.push_str(&format!(
            "planrun: {plan}: {} tasks, {}\n",
            verdict.tasks.len(),
            if verdict.verified {
                "verified by one run"
            } else {
                "a draft, not run"
            }
        )),
        (None, None) => {}
    }
    code
}

/// The scratch of plan `stem` for the current directory's repository.
fn find(stem: &str, out: &mut String) -> Result<scratch::Scratch, u8> {
    let Some(area) = scratch::area() else {
        out.push_str(&format!("planrun: {}\n", scratch::ScratchError::NoArea));
        return Err(USAGE);
    };
    let here = std::env::current_dir().map_err(|e| {
        out.push_str(&format!("planrun: the current directory: {e}\n"));
        USAGE
    })?;
    let origin = Git::toplevel(&here, &[]).map_err(|e| {
        out.push_str(&format!("planrun: not in a git repository: {e}\n"));
        USAGE
    })?;
    let repo = origin
        .file_name()
        .map_or_else(|| "repo".to_owned(), |n| n.to_string_lossy().into_owned());
    scratch::find(&area, &repo, stem).map_err(|e| {
        out.push_str(&format!(
            "planrun: {e}; make it with `planrun scratch new {stem}`\n"
        ));
        USAGE
    })
}
