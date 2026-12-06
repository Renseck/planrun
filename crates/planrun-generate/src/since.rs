//! `--since <plan>` (D105): the leading tasks whose fingerprints equal the previous plan's take
//! their recorded summary lines and blob ids from it, and the run starts at the first changed
//! task, in a new session (resume's contract, D77). No cache: the previous plan is the input.

use std::collections::HashMap;
use std::path::Path;

use planrun_model::{ActionKind, GeneratedMarker, Plan};
use planrun_parse::{ParseOptions, Registry, parse_plan_with};

use crate::GenerateError;

/// A previous plan, read back.
#[derive(Debug, Clone)]
pub struct Previous {
    /// The plan.
    pub plan: Plan,
    /// Its marker.
    pub marker: GeneratedMarker,
}

/// Reads the previous plan: it must be a verified generated plan from the same base.
pub fn read(registry: &Registry, path: &Path, base: &str) -> Result<Previous, GenerateError> {
    let bytes =
        std::fs::read(path).map_err(|e| GenerateError::Io(format!("{}: {e}", path.display())))?;
    let name = path.display().to_string();
    let parsed =
        parse_plan_with(registry, &name, &bytes, None, ParseOptions::default()).map_err(|d| {
            GenerateError::Refused(format!(
                "--since {name}: it does not parse: {}",
                d.error_codes().join(", ")
            ))
        })?;
    let marker = parsed.plan.meta.generated.clone().ok_or_else(|| {
        GenerateError::Refused(format!(
            "--since {name}: not a plan `planrun generate` wrote"
        ))
    })?;
    if marker.base.as_str() != base {
        return Err(GenerateError::Refused(format!(
            "--since {name}: it starts at {}, this range at {base}",
            marker.base
        )));
    }
    Ok(Previous {
        plan: parsed.plan,
        marker,
    })
}

/// How many leading tasks are reused: same id, same fingerprint, in order.
pub fn reusable(previous: &Previous, ids: &[String], fingerprints: &[String]) -> usize {
    ids.iter()
        .zip(fingerprints)
        .zip(previous.plan.tasks.iter().zip(&previous.marker.tasks))
        .take_while(|((id, fp), (task, old))| *task.id.raw == **id && ***old == **fp)
        .count()
}

/// The previous plan's recorded summary lines, by (task id, step, action).
pub fn lines(previous: &Previous) -> HashMap<(String, usize, usize), String> {
    let plan = &previous.plan;
    let mut found = HashMap::new();
    for task in &plan.tasks {
        for (si, step) in task.steps.iter().enumerate() {
            for (ai, action) in step.actions.iter().enumerate() {
                let (ActionKind::RunScript(script) | ActionKind::Commit(script)) = &action.kind
                else {
                    continue;
                };
                let text = script
                    .expect
                    .as_ref()
                    .and_then(|e| e.lines.as_ref())
                    .map(|l| plan.text(l).to_owned())
                    .unwrap_or_default();
                found.insert((task.id.raw.to_string(), si, ai), text);
            }
        }
    }
    found
}
