//! `planrun scratch new | list | prune` (decision D107).

use std::path::PathBuf;

use planrun_exec::git::Git;
use planrun_exec::scratch::{self, Listed, Selection};

use crate::{OK, PLAN_ERRORS, USAGE};

/// The scratch area, or a usage error.
fn area(out: &mut String) -> Result<PathBuf, u8> {
    scratch::area().ok_or_else(|| {
        out.push_str(&format!("planrun: {}\n", scratch::ScratchError::NoArea));
        USAGE
    })
}

/// `scratch new <plan> [--base <rev>]`: a clone of the current directory's repository.
pub fn new(plan: &str, base: &str, out: &mut String) -> u8 {
    let area = match area(out) {
        Ok(area) => area,
        Err(code) => return code,
    };
    let here = match std::env::current_dir() {
        Ok(dir) => dir,
        Err(e) => {
            out.push_str(&format!("planrun: the current directory: {e}\n"));
            return USAGE;
        }
    };
    let origin = match Git::toplevel(&here, &[]) {
        Ok(root) => root,
        Err(e) => {
            out.push_str(&format!("planrun: not in a git repository: {e}\n"));
            return USAGE;
        }
    };
    match scratch::create(&area, &origin, plan, base, &[]) {
        Ok(made) => {
            out.push_str(&format!(
                "planrun: scratch {}\n  clone       {}\n  base        {}\n  prose file  {} \
                 (write it)\n",
                made.dir.display(),
                made.clone_dir().display(),
                made.info.base,
                made.prose().display()
            ));
            OK
        }
        Err(e) => {
            out.push_str(&format!("planrun: {e}\n"));
            PLAN_ERRORS
        }
    }
}

/// `scratch list`: one line per scratch.
pub fn list(out: &mut String) -> u8 {
    let area = match area(out) {
        Ok(area) => area,
        Err(code) => return code,
    };
    let listed = match scratch::list(&area, &[]) {
        Ok(listed) => listed,
        Err(e) => {
            out.push_str(&format!("planrun: {e}\n"));
            return USAGE;
        }
    };
    if listed.is_empty() {
        out.push_str(&format!("planrun: no scratches in {}\n", area.display()));
        return OK;
    }
    for l in &listed {
        out.push_str(&line(l));
    }
    OK
}

fn line(l: &Listed) -> String {
    let base = l
        .scratch
        .info
        .base
        .get(..10)
        .unwrap_or(&l.scratch.info.base);
    format!(
        "{}  {}  {}  base {base}  {}\n",
        l.scratch.info.plan,
        l.state.name(),
        megabytes(l.bytes),
        l.scratch.info.origin
    )
}

fn megabytes(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / 1_048_576.0)
}

/// `scratch prune`: a preview of what the filters select, or with `apply` its removal.
pub fn prune(selection: &Selection, apply: bool, out: &mut String) -> u8 {
    if !selection.any() {
        out.push_str("planrun: nothing selected: give --plan, --executed or --older-than\n");
        return USAGE;
    }
    let area = match area(out) {
        Ok(area) => area,
        Err(code) => return code,
    };
    let listed = match scratch::list(&area, &[]) {
        Ok(listed) => listed,
        Err(e) => {
            out.push_str(&format!("planrun: {e}\n"));
            return USAGE;
        }
    };
    let chosen: Vec<&Listed> = listed.iter().filter(|l| selection.selects(l)).collect();
    if chosen.is_empty() {
        out.push_str("planrun: no scratch matches\n");
        return OK;
    }
    let mut code = OK;
    for l in chosen {
        let what = format!("{} ({})", l.scratch.dir.display(), megabytes(l.bytes));
        if !apply {
            out.push_str(&format!("would remove {what}\n"));
            continue;
        }
        match scratch::remove(&l.scratch) {
            Ok(()) => out.push_str(&format!("removed {what}\n")),
            Err(e) => {
                out.push_str(&format!("planrun: {e}\n"));
                code = PLAN_ERRORS;
            }
        }
    }
    if !apply {
        out.push_str("planrun: a preview; --apply removes them\n");
    }
    code
}
