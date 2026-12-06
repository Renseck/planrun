//! `planrun claude ...` (D109): the Claude Code hooks of planrun's plugin (kit runtime B).
//!
//! `claude hook` never goes through clap: `main` hands its raw arguments here first. A newer
//! plugin may pass an older binary a flag it has never seen, and clap would reject it with exit
//! code 2, which Claude Code takes as a block of the tool call (kit runtime-b.md, "Never a
//! blocking exit"). Whatever the arguments, the hook exits 0.

use std::ffi::OsString;
use std::io::{IsTerminal, Read};
use std::process::ExitCode;
use std::time::Instant;

use planrun_claude::Config;

use crate::OK;

/// The hook path's arguments: the hook name, its argument, and what is left over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HookArgs {
    /// `session-start`, `pre-edit`, …; empty when the command line names none.
    pub name: String,
    /// The word right after the name, unless it starts with `-`.
    pub arg: Option<String>,
    /// Every other argument, in order: logged once per session as `unknown-args`.
    pub ignored: Vec<String>,
}

/// `Some` when the command line, skipping arguments that start with `-`, begins with
/// `claude hook`. `args` excludes the program name.
pub fn hook_args(args: &[OsString]) -> Option<HookArgs> {
    let words: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let mut plain = words
        .iter()
        .enumerate()
        .filter(|(_, w)| !w.starts_with('-'));
    let (claude, _) = plain.next().filter(|(_, w)| *w == "claude")?;
    let (hook, _) = plain.next().filter(|(_, w)| *w == "hook")?;
    let name = plain.next();
    let arg = name
        .and_then(|(i, _)| words.get(i + 1).map(|w| (i + 1, w)))
        .filter(|(_, w)| !w.starts_with('-'));
    let used = [
        Some(claude),
        Some(hook),
        name.map(|(i, _)| i),
        arg.map(|(i, _)| i),
    ];
    let ignored = words
        .iter()
        .enumerate()
        .filter(|(i, _)| !used.contains(&Some(*i)))
        .map(|(_, w)| w.clone())
        .collect();
    Some(HookArgs {
        name: name.map(|(_, w)| w.clone()).unwrap_or_default(),
        arg: arg.map(|(_, w)| w.clone()),
        ignored,
    })
}

/// Runs one hook and exits 0, whatever happens.
pub fn hook(args: &HookArgs, started: Instant) -> ExitCode {
    let mut stdin = Vec::new();
    if !std::io::stdin().is_terminal() {
        let _ = std::io::stdin().read_to_end(&mut stdin);
    }
    let config = match Config::from_env(started) {
        Ok(config) => config,
        Err(e) => {
            eprintln!("planrun hook: {e}");
            return ExitCode::SUCCESS;
        }
    };
    let ran = planrun_claude::run(
        &config,
        &args.name,
        args.arg.as_deref(),
        &args.ignored,
        &stdin,
    );
    print!("{}", ran.stdout);
    eprint!("{}", ran.stderr);
    ExitCode::SUCCESS
}

/// `planrun claude context`: the SessionStart lines, whatever the capability file says.
pub fn context(started: Instant, out: &mut String) -> u8 {
    match Config::from_env(started) {
        Ok(config) => {
            for line in planrun_claude::session_lines(&config) {
                out.push_str(&line);
                out.push('\n');
            }
            OK
        }
        Err(e) => {
            out.push_str(&format!("planrun: {e}\n"));
            crate::USAGE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Option<HookArgs> {
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        hook_args(&args)
    }

    #[test]
    fn the_hook_path_takes_any_arguments() {
        let plain = parse(&["claude", "hook", "command-rules", "scratch-clone"]);
        assert_eq!(
            plain,
            Some(HookArgs {
                name: "command-rules".to_owned(),
                arg: Some("scratch-clone".to_owned()),
                ignored: vec![],
            })
        );
        let future = parse(&["claude", "hook", "pre-edit", "--future-flag", "x", "y"]);
        assert_eq!(
            future,
            Some(HookArgs {
                name: "pre-edit".to_owned(),
                arg: None,
                ignored: vec!["--future-flag".to_owned(), "x".to_owned(), "y".to_owned()],
            })
        );
        let global = parse(&["--future-global", "claude", "hook", "pre-edit"]);
        assert_eq!(
            global.map(|h| (h.name, h.ignored)),
            Some(("pre-edit".to_owned(), vec!["--future-global".to_owned()]))
        );
        let bare = parse(&["claude", "hook"]);
        assert_eq!(bare.map(|h| h.name), Some(String::new()));
    }

    #[test]
    fn other_command_lines_go_to_clap() {
        assert_eq!(parse(&["check", "claude", "hook"]), None);
        assert_eq!(parse(&["claude", "context"]), None);
        assert_eq!(parse(&["--help"]), None);
        assert_eq!(parse(&[]), None);
    }

    #[test]
    fn the_capability_file_has_one_name() {
        assert_eq!(planrun_claude::CAPABILITY_FILE, crate::capabilities::FILE);
    }
}
