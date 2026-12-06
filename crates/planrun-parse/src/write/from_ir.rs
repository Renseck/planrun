//! A parsed plan back to a [`WritePlan`]: the forms the assay writer knows, or `Unwritable`.

use planrun_model::{
    ActionKind, ChangeKind, ExitExpect, GeneratedMarker, ManifestPath, ManualReason, Plan, Script,
    Shell, Step, Task,
};

use super::{Block, WriteEntry, WriteExpect, WritePlan, WriteStep, WriteTask};

/// What the assay writer cannot write back, and where.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("cannot write {at} back as assay: {what}")]
pub struct Unwritable {
    /// The task or step.
    pub at: String,
    /// What it holds.
    pub what: String,
}

fn unwritable(at: &str, what: impl Into<String>) -> Unwritable {
    Unwritable {
        at: at.to_owned(),
        what: what.into(),
    }
}

/// The plan as the writer's input, with `marker` as its marker. The intro and outro are the plan's
/// own text: everything before `## Tasks` (after a marker line), and the text after the tasks.
pub fn from_ir(plan: &Plan, marker: Option<&GeneratedMarker>) -> Result<WritePlan, Unwritable> {
    let text = plan.source.text();
    let skip = if text.starts_with(crate::marker::PREFIX) {
        text.find('\n').map_or(text.len(), |i| i + 1)
    } else {
        0
    };
    let first = plan
        .tasks
        .first()
        .map_or(text.len(), |t| t.span.start as usize);
    let heading = text[..first]
        .rfind("## Tasks\n")
        .ok_or_else(|| unwritable("the plan", "no `## Tasks` heading before the first task"))?;
    let intro = format!("{}\n", text[skip.min(heading)..heading].trim_end());
    let outro = plan
        .meta
        .after_tasks
        .map(|span| format!("{}\n", plan.source.slice(span).trim_end()));
    let tasks = plan
        .tasks
        .iter()
        .map(|t| task(plan, t))
        .collect::<Result<_, _>>()?;
    Ok(WritePlan {
        marker: marker.cloned(),
        intro,
        tasks,
        outro,
    })
}

fn task(plan: &Plan, task: &Task) -> Result<WriteTask, Unwritable> {
    let id = task.id.raw.to_string();
    let files = task
        .manifest
        .entries
        .iter()
        .map(|e| {
            let ManifestPath::File(path) = &e.path else {
                return Err(unwritable(&id, "a pattern entry in the Files list"));
            };
            if e.lines.is_some()
                || !matches!(
                    e.change,
                    ChangeKind::Create
                        | ChangeKind::Modify
                        | ChangeKind::Delete
                        | ChangeKind::Generated
                )
            {
                return Err(unwritable(&id, format!("the Files entry `{path}`")));
            }
            Ok(WriteEntry {
                change: e.change,
                path: path.to_string(),
                blob: e.blob.clone(),
            })
        })
        .collect::<Result<_, _>>()?;
    let mut intro = Vec::new();
    let mut steps = Vec::new();
    for step in &task.steps {
        let Some(n) = step.number else {
            intro = blocks(plan, &id, step)?;
            continue;
        };
        if usize::try_from(n).ok() != Some(steps.len() + 1) {
            return Err(unwritable(
                &id,
                format!("step {n} is not numbered in order from 1"),
            ));
        }
        let at = format!("{id} step {n}");
        let title = step
            .title
            .as_ref()
            .map(|t| plan.text(t).to_owned())
            .ok_or_else(|| unwritable(&at, "a step without a title"))?;
        steps.push(WriteStep {
            title,
            blocks: blocks(plan, &at, step)?,
        });
    }
    Ok(WriteTask {
        id: id.clone(),
        title: plan.text(&task.title).to_owned(),
        files,
        intro,
        steps,
    })
}

fn blocks(plan: &Plan, at: &str, step: &Step) -> Result<Vec<Block>, Unwritable> {
    step.actions
        .iter()
        .map(|a| {
            Ok(match &a.kind {
                ActionKind::Note { text } => Block::Note(plan.text(text).to_owned()),
                ActionKind::Manual {
                    reason: ManualReason::Marked,
                    text,
                } => Block::Manual(plan.text(text).to_owned()),
                ActionKind::WriteFile { path, body, .. } => Block::Write {
                    path: path.to_string(),
                    body: plan.text(body).to_owned(),
                },
                ActionKind::ApplyPatch { path, patch, .. } => Block::Patch {
                    path: path.to_string(),
                    patch: plan.text(patch).to_owned(),
                },
                ActionKind::Delete { path, .. } => Block::Delete {
                    path: path.to_string(),
                },
                ActionKind::Generated { path } => Block::Generated {
                    path: path.to_string(),
                    regenerated: match &*a.origin.0 {
                        "generated#notice" => false,
                        "generated#regenerated" => true,
                        other => return Err(unwritable(at, format!("a `{other}` notice"))),
                    },
                },
                ActionKind::RunScript(script) | ActionKind::Commit(script) => {
                    self::script(plan, at, script)?
                }
                other => return Err(unwritable(at, format!("{other:?}"))),
            })
        })
        .collect()
}

fn script(plan: &Plan, at: &str, script: &Script) -> Result<Block, Unwritable> {
    if script.shell != Shell::Pwsh {
        return Err(unwritable(at, "a script that is not PowerShell"));
    }
    let expect = match &script.expect {
        None => WriteExpect::None,
        Some(e) if e.comments.is_some() => {
            return Err(unwritable(at, "comment expectations"));
        }
        Some(e) => match (&e.lines, &e.prose, e.exit) {
            (Some(lines), None, ExitExpect::Success) => WriteExpect::Lines {
                exit: 0,
                lines: plan.text(lines).to_owned(),
            },
            (Some(lines), None, ExitExpect::Code(code)) => WriteExpect::Lines {
                exit: code,
                lines: plan.text(lines).to_owned(),
            },
            (None, Some(prose), _) => WriteExpect::Prose(plan.text(prose).to_owned()),
            (None, None, _) => WriteExpect::None,
            _ => return Err(unwritable(at, "an expectation the assay form cannot hold")),
        },
    };
    Ok(Block::Script {
        body: plan.text(&script.body).to_owned(),
        expect,
    })
}
