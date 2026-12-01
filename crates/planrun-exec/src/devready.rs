//! Where DevReady's effects file is (decision D100): the `devready-effects.json` of the DevReady
//! module the plan's pwsh calls load, found once per process.
//!
//! `PLANRUN_DEVREADY_EFFECTS` pins it (empty: none; a path: that file). Otherwise one block in
//! a pwsh session asks `Get-Module -ListAvailable DevReady | Select-Object -First 1`: pwsh
//! resolves a module name by the first `PSModulePath` folder that holds it, so that is the module
//! autoload and `Import-Module DevReady` load. Every failure is a [`DevReadyEffects::missing`]
//! that says why, so every DevReady call is then Destructive.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use planrun_model::{ActionKind, Plan, Shell};

use crate::ShellSession;
use crate::policy::DevReadyEffects;
use crate::shell::{RunStatus, Session, SessionConfig, ShellError, Stream};

/// The variable that pins the file: empty for none, else its path.
pub const VAR: &str = "PLANRUN_DEVREADY_EFFECTS";

/// How long the probe may take, the session's start included.
pub const PROBE_TIMEOUT: Duration = Duration::from_secs(10);

/// The file's name in the module folder.
pub const FILE: &str = "devready-effects.json";

/// The probe's block: the module folder of the DevReady module pwsh would load, or nothing.
pub const PROBE: &str = "$m = Get-Module -ListAvailable DevReady | Select-Object -First 1\n\
                         if ($m) { $m.ModuleBase }";

/// What the probe found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Probed {
    /// The module folder.
    Base(PathBuf),
    /// pwsh lists no DevReady module.
    NotInstalled,
    /// pwsh is not available.
    NoPwsh,
    /// The probe ran past [`PROBE_TIMEOUT`].
    TimedOut,
    /// Anything else: the session did not start, the block failed.
    Failed(String),
}

impl Probed {
    /// The probe's stdout lines: the first non-empty one is the module folder.
    pub fn from_output<'a>(lines: impl IntoIterator<Item = &'a str>) -> Probed {
        lines
            .into_iter()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .map_or(Probed::NotInstalled, |l| Probed::Base(PathBuf::from(l)))
    }
}

/// Whether `plan` has a pwsh script or commit: only then are DevReady's classes looked up and
/// shown.
pub fn has_pwsh_script(plan: &Plan) -> bool {
    plan.tasks
        .iter()
        .flat_map(|t| &t.steps)
        .flat_map(|s| &s.actions)
        .any(|a| match &a.kind {
            ActionKind::RunScript(s) | ActionKind::Commit(s) => s.shell == Shell::Pwsh,
            _ => false,
        })
}

/// The DevReady classes `plan` needs: [`installed`] when it has a pwsh script, else none (no
/// probe).
pub fn for_plan(plan: &Plan, config: &SessionConfig) -> Arc<DevReadyEffects> {
    if !has_pwsh_script(plan) {
        return Arc::new(DevReadyEffects::missing("no pwsh scripts"));
    }
    installed(config)
}

/// The DevReady classes for sessions like `config`'s, looked up on the first call of the process
/// and kept (as `shell::locate` keeps its answer, D99).
pub fn installed(config: &SessionConfig) -> Arc<DevReadyEffects> {
    static FOUND: OnceLock<Arc<DevReadyEffects>> = OnceLock::new();
    FOUND
        .get_or_init(|| {
            let var = pinned(config);
            Arc::new(locate_from(
                var,
                || probe(config),
                |p| std::fs::read_to_string(p),
            ))
        })
        .clone()
}

/// `PLANRUN_DEVREADY_EFFECTS` from the sessions' extra environment, else from planrun's own.
fn pinned(config: &SessionConfig) -> Option<OsString> {
    config
        .env
        .iter()
        .rev()
        .find(|(k, _)| k == VAR)
        .map(|(_, v)| v.clone())
        .or_else(|| std::env::var_os(VAR))
}

/// The lookup, with the variable's value, the probe and the file read given.
pub fn locate_from(
    var: Option<OsString>,
    probe: impl FnOnce() -> Probed,
    read: impl Fn(&Path) -> io::Result<String>,
) -> DevReadyEffects {
    if let Some(value) = var {
        if value.is_empty() {
            return DevReadyEffects::missing(format!("disabled by {VAR}"));
        }
        return load(Path::new(&value), &read);
    }
    let base = match probe() {
        Probed::Base(base) => base,
        Probed::NotInstalled => return DevReadyEffects::missing("DevReady not installed"),
        Probed::NoPwsh => return DevReadyEffects::missing("no pwsh"),
        Probed::TimedOut => return DevReadyEffects::missing("probe timed out"),
        Probed::Failed(why) => return DevReadyEffects::missing(format!("probe failed: {why}")),
    };
    let path = base.join(FILE);
    match read(&path) {
        Ok(text) => parse(&text, &path),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            DevReadyEffects::missing(format!("DevReady at {} has no {FILE}", base.display()))
        }
        Err(e) => DevReadyEffects::missing(format!("{}: {e}", path.display())),
    }
}

fn load(path: &Path, read: &impl Fn(&Path) -> io::Result<String>) -> DevReadyEffects {
    match read(path) {
        Ok(text) => parse(&text, path),
        Err(e) => DevReadyEffects::missing(format!("{}: {e}", path.display())),
    }
}

fn parse(text: &str, path: &Path) -> DevReadyEffects {
    DevReadyEffects::parse(text, path).unwrap_or_else(|e| {
        DevReadyEffects::missing(format!("invalid file {}: {e}", path.display()))
    })
}

/// Runs the probe in a pwsh session like `config`'s, with [`PROBE_TIMEOUT`].
pub fn probe(config: &SessionConfig) -> Probed {
    let config = SessionConfig {
        timeout: Some(PROBE_TIMEOUT),
        ..config.clone()
    };
    let mut session = match Session::start(Shell::Pwsh, &config) {
        Ok(session) => session,
        Err(e) => return not_started(e),
    };
    let run = match session.run(PROBE, &mut |_| {}) {
        Ok(run) => run,
        Err(e) => return Probed::Failed(e.to_string()),
    };
    match run.status {
        RunStatus::Exited(0) => {}
        RunStatus::TimedOut => return Probed::TimedOut,
        status => return Probed::Failed(format!("{status:?}")),
    }
    let stdout = run
        .lines
        .iter()
        .filter(|l| l.stream == Stream::Stdout)
        .map(|l| l.text.as_str());
    Probed::from_output(stdout)
}

/// What a session that did not start means for the probe. The timeout covers the prologue too,
/// so a slow start is `Start` with the status `TimedOut`.
fn not_started(e: ShellError) -> Probed {
    match e {
        ShellError::Unavailable { .. } => Probed::NoPwsh,
        ShellError::Start {
            status: RunStatus::TimedOut,
            ..
        } => Probed::TimedOut,
        e => Probed::Failed(e.to_string()),
    }
}

#[cfg(test)]
#[path = "devready_tests.rs"]
mod tests;
