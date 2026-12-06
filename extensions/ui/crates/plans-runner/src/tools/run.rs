//! What each plan tool does. Outputs are a verdict and a few lines: they
//! enter the conversation's context. Only expected failures are errors.

use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use systemprompt_device_members::routines::plans::{
    DecisionOption, Executor, PhaseFront, PlanLevel, PlanState, Verify,
};
use systemprompt_engine::tools::{ToolError, ToolOutput};

use super::{PlanTool, PlanToolKind};
use crate::decisions::{self, Ask, Decide};
use crate::store::{self, NewPlan, Plan, PlanError, read_plan};

const AGENT: &str = "agent";

// JSON: the arguments the model sent the tool, read into its typed input.
fn input<T: DeserializeOwned>(value: Value) -> Result<T, ToolError> {
    serde_json::from_value(value).map_err(|error| ToolError::malformed("", error))
}

fn failed(cause: PlanError) -> ToolError {
    ToolError::caused(cause.to_string(), cause)
}

#[derive(Debug, Clone, Copy)]
pub struct At<'a> {
    pub cwd: &'a Path,
    pub conversation: &'a str,
}

fn folder(tool: &PlanTool, at: At<'_>) -> PathBuf {
    at.cwd.join(&tool.plans)
}

fn plan_dir(tool: &PlanTool, at: At<'_>, name: &str) -> Result<PathBuf, ToolError> {
    let plain = Path::new(name).file_name().is_some_and(|own| own == name);
    let dir = folder(tool, at).join(name);
    if !plain || !dir.join(store::PLAN_FILE).is_file() {
        return Err(ToolError::invalid(format!("no plan named {name}")));
    }
    Ok(dir)
}

fn draft(dir: &Path) -> Result<Plan, ToolError> {
    let plan = read_plan(dir).map_err(failed)?;
    if plan.state() != PlanState::Draft {
        return Err(ToolError::invalid(
            "only a draft plan can change; ask the person to revise it",
        ));
    }
    Ok(plan)
}

#[derive(Deserialize)]
struct Create {
    title: String,
    level: Option<PlanLevel>,
    goal: String,
    #[serde(default)]
    body: String,
}

#[derive(Deserialize)]
struct Named {
    plan: Option<String>,
    body: Option<String>,
    phase: Option<String>,
}

#[derive(Deserialize)]
struct AskIn {
    plan: String,
    question: String,
    #[serde(default)]
    options: Vec<String>,
    phase: Option<String>,
    blocks: Option<String>,
}

#[derive(Deserialize)]
struct DecideIn {
    plan: String,
    question: String,
    answer: String,
    phase: Option<String>,
    #[serde(default)]
    review: bool,
}

#[derive(Deserialize)]
struct PhaseIn {
    plan: String,
    phase: String,
    title: Option<String>,
    executor: Executor,
    agent: Option<String>,
    #[serde(default)]
    depends: Vec<String>,
    rounds: Option<u32>,
    verify: Option<Verify>,
    body: String,
}

fn status_line(plan: &Plan) -> String {
    let phases: Vec<String> = plan
        .phases
        .iter()
        .map(|phase| format!("{} {:?}", phase.id, phase.status()).to_lowercase())
        .collect();
    let pending = plan
        .decisions
        .iter()
        .filter(|file| {
            file.front.status
                == systemprompt_device_members::routines::plans::DecisionStatus::Pending
        })
        .count();
    let name = plan
        .dir
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    format!(
        "{name}: {:?}; phases: {}; pending decisions: {pending}",
        plan.state(),
        phases.join(", ")
    )
    .to_lowercase()
}

#[expect(
    clippy::too_many_lines,
    reason = "one match over the plan tools, read top to bottom"
)]
// JSON: the arguments the model sent the tool, read into its typed input.
pub fn run(tool: &PlanTool, value: Value, at: At<'_>) -> Result<ToolOutput, ToolError> {
    let now = crate::now();
    match tool.kind {
        PlanToolKind::Create => {
            let input: Create = input(value)?;
            let conversation = at.conversation;
            let dir = store::create_plan(
                &folder(tool, at),
                &NewPlan {
                    title: &input.title,
                    level: input.level.unwrap_or(PlanLevel::Simple),
                    conversation,
                    by: AGENT,
                    now: chrono::Utc::now(),
                    goal: &input.goal,
                    body: &input.body,
                },
            )
            .map_err(failed)?;
            let name = dir
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            Ok(ToolOutput::new(
                name.clone(),
                format!("Draft plan {name} created. The person activates it from the plans panel."),
            ))
        },
        PlanToolKind::Update => {
            let input: Named = input(value)?;
            let dir = plan_dir(tool, at, input.plan.as_deref().unwrap_or_default())?;
            draft(&dir)?;
            store::write_body(&tool.locks, &dir, input.body.as_deref().unwrap_or_default())
                .map_err(failed)?;
            Ok(ToolOutput::new("plan", "The draft's text was replaced."))
        },
        PlanToolKind::Status => {
            let input: Named = input(value)?;
            let text = if let Some(name) = input.plan {
                status_line(&read_plan(&plan_dir(tool, at, &name)?).map_err(failed)?)
            } else {
                let list = store::list(&folder(tool, at));
                let mut lines: Vec<String> = list.plans.iter().map(status_line).collect();
                lines.extend(list.errors.iter().map(ToString::to_string));
                if lines.is_empty() {
                    "No plans.".to_owned()
                } else {
                    lines.join("\n")
                }
            };
            Ok(ToolOutput::new("plans", text))
        },
        PlanToolKind::Ask => {
            let input: AskIn = input(value)?;
            let dir = plan_dir(tool, at, &input.plan)?;
            let options = input
                .options
                .into_iter()
                .map(|label| DecisionOption {
                    label,
                    detail: None,
                })
                .collect();
            let asked = decisions::ask(
                &tool.locks,
                &dir,
                &Ask {
                    question: input.question,
                    options,
                    phase: input.phase,
                    blocks: input.blocks,
                    to: None,
                },
                &now,
            )
            .map_err(failed)?;
            Ok(ToolOutput::new(
                asked.file.clone(),
                format!(
                    "Decision {} asked. Stop here; the person answers it.",
                    asked.front.id
                ),
            ))
        },
        PlanToolKind::Decide => {
            let input: DecideIn = input(value)?;
            let dir = plan_dir(tool, at, &input.plan)?;
            let decided = decisions::decide(
                &tool.locks,
                &dir,
                &Decide {
                    question: input.question,
                    answer: input.answer,
                    phase: input.phase,
                    review: input.review,
                },
                &now,
            )
            .map_err(failed)?;
            Ok(ToolOutput::new(decided.file, "Decision recorded."))
        },
        PlanToolKind::PhaseWrite => {
            let input: PhaseIn = input(value)?;
            let dir = plan_dir(tool, at, &input.plan)?;
            draft(&dir)?;
            let front = PhaseFront {
                title: input.title,
                executor: input.executor,
                agent: input.agent,
                assignee: None,
                depends: input.depends,
                risk: Vec::new(),
                rounds: input.rounds,
                red_first: None,
                verify: input.verify,
                status: None,
                session: None,
                started: None,
                ended: None,
                round: None,
                exit: None,
                files: Vec::new(),
                files_before: Vec::new(),
                files_session: None,
            };
            if let Some(reason) = crate::verify::problem(&crate::verify::check_of(&store::Phase {
                id: input.phase.clone(),
                number: String::new(),
                front: front.clone(),
                body: String::new(),
                result: None,
            })) {
                return Err(ToolError::invalid(reason.for_model()));
            }
            store::write_phase(&tool.locks, &dir, &input.phase, &front, &input.body)
                .map_err(failed)?;
            Ok(ToolOutput::new(input.phase, "Phase written."))
        },
        PlanToolKind::PhaseRemove => {
            let input: Named = input(value)?;
            let dir = plan_dir(tool, at, input.plan.as_deref().unwrap_or_default())?;
            draft(&dir)?;
            store::remove_phase(
                &tool.locks,
                &dir,
                input.phase.as_deref().unwrap_or_default(),
            )
            .map_err(failed)?;
            Ok(ToolOutput::new("phase", "Phase removed."))
        },
    }
}
