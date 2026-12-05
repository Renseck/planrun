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
