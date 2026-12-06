//! A parsed plan as owned values without spans or text references: what two parses of the same
//! plan share, so a round trip can compare them (D105).

use planrun_model::{
    ActionKind, ChangeKind, ExitExpect, GeneratedMarker, LineRange, ManualReason, ObjectId,
    PathOrigin, Plan, Script, ScriptIntent, Shell, WriteMode,
};

/// A plan, compared by value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalPlan {
    /// The format id.
    pub format: String,
    /// The title.
    pub title: Option<String>,
    /// The phase.
    pub phase: Option<String>,
    /// The marked paragraphs before the tasks.
    pub preamble: Vec<String>,
    /// The text after the tasks, without trailing whitespace.
    pub after: Option<String>,
    /// The marker, without its `sha256` (which covers the text, not the plan).
    pub marker: Option<GeneratedMarker>,
    /// The tasks.
    pub tasks: Vec<NormalTask>,
}

/// A task, compared by value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalTask {
    /// The id as written.
    pub id: String,
    /// The title.
    pub title: String,
    /// The Files entries.
    pub files: Vec<NormalEntry>,
    /// The steps.
    pub steps: Vec<NormalStep>,
}

/// A Files entry: path, change, lines, origin and blob.
pub type NormalEntry = (
    String,
    ChangeKind,
    Option<LineRange>,
    PathOrigin,
    Option<ObjectId>,
);

/// An expectation: exit, lines, prose and comments.
pub type NormalExpect = (ExitExpect, Option<String>, Option<String>, Option<String>);

/// A step, compared by value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalStep {
    /// Its number; `None` for the intro.
    pub number: Option<u32>,
    /// Its title.
    pub title: Option<String>,
    /// Its actions: the recognizer that made each, its path origin, and what it does.
    pub actions: Vec<(String, PathOrigin, NormalAction)>,
}

/// An action, compared by value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NormalAction {
    /// `WriteFile`.
    Write(String, String, WriteMode),
    /// `ApplyPatch`: path, patch, pre, post.
    Patch(String, String, Option<String>, Option<String>),
    /// `ReplaceExact`.
    Replace(String, String, String),
    /// `Delete`.
    Delete(String, bool),
    /// `Generated`.
    Generated(String),
    /// `RunScript`.
    Run(NormalScript),
    /// `Commit`.
    Commit(NormalScript),
    /// `Note`.
    Note(String),
    /// `Manual`.
    Manual(ManualReason, String),
}

/// A script, compared by value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalScript {
    /// The shell.
    pub shell: Shell,
    /// The body.
    pub body: String,
    /// The intent.
    pub intent: ScriptIntent,
    /// The expectation.
    pub expect: Option<NormalExpect>,
}

/// `plan` as owned values.
pub fn normalize(plan: &Plan) -> NormalPlan {
    let text = |t: &planrun_model::TextRef| plan.text(t).to_owned();
    let marker = plan.meta.generated.clone().map(|mut m| {
        m.sha256 = "".into();
        m
    });
    NormalPlan {
        format: plan.format.0.to_string(),
        title: plan.meta.title.as_ref().map(text),
        phase: plan.meta.phase.as_deref().map(str::to_owned),
        preamble: plan.meta.preamble.iter().map(text).collect(),
        after: plan
            .meta
            .after_tasks
            .map(|s| plan.source.slice(s).trim_end().to_owned()),
        marker,
        tasks: plan
            .tasks
            .iter()
            .map(|t| NormalTask {
                id: t.id.raw.to_string(),
                title: text(&t.title),
                files: t
                    .manifest
                    .entries
                    .iter()
                    .map(|e| {
                        (
                            e.path.to_string(),
                            e.change,
                            e.lines,
                            e.origin,
                            e.blob.clone(),
                        )
                    })
                    .collect(),
                steps: t
                    .steps
                    .iter()
                    .map(|s| NormalStep {
                        number: s.number,
                        title: s.title.as_ref().map(text),
                        actions: s
                            .actions
                            .iter()
                            .map(|a| (a.origin.0.to_string(), a.path_origin, action(plan, &a.kind)))
                            .collect(),
                    })
                    .collect(),
            })
            .collect(),
    }
}

fn action(plan: &Plan, kind: &ActionKind) -> NormalAction {
    let text = |t: &planrun_model::TextRef| plan.text(t).to_owned();
    match kind {
        ActionKind::WriteFile { path, body, mode } => {
            NormalAction::Write(path.to_string(), text(body), *mode)
        }
        ActionKind::ApplyPatch {
            path,
            patch,
            pre,
            post,
        } => NormalAction::Patch(
            path.to_string(),
            text(patch),
            pre.map(|p| p.to_string()),
            post.map(|p| p.to_string()),
        ),
        ActionKind::ReplaceExact {
            path,
            before,
            after,
        } => NormalAction::Replace(path.to_string(), text(before), text(after)),
        ActionKind::Delete { path, via_git } => NormalAction::Delete(path.to_string(), *via_git),
        ActionKind::Generated { path } => NormalAction::Generated(path.to_string()),
        ActionKind::RunScript(s) => NormalAction::Run(script(plan, s)),
        ActionKind::Commit(s) => NormalAction::Commit(script(plan, s)),
        ActionKind::Note { text: t } => NormalAction::Note(text(t).trim_end().to_owned()),
        ActionKind::Manual { reason, text: t } => {
            NormalAction::Manual(reason.clone(), text(t).trim_end().to_owned())
        }
    }
}

fn script(plan: &Plan, script: &Script) -> NormalScript {
    let text = |t: &planrun_model::TextRef| plan.text(t).to_owned();
    NormalScript {
        shell: script.shell,
        body: text(&script.body),
        intent: script.intent,
        expect: script.expect.as_ref().map(|e| {
            (
                e.exit,
                e.lines.as_ref().map(text),
                e.prose.as_ref().map(text),
                e.comments.as_ref().map(text),
            )
        }),
    }
}
