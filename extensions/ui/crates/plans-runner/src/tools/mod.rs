//! The agent's tools for the plans of its conversation (a port of `DynWork`'s
//! tools.ts).
//!
//! They create and adjust a draft and its phases, report on plans, ask the
//! person and record what the AI decided.
//!
//! They never activate or run a plan; that is the person's, through the plans
//! panel.

pub mod run;
mod schema;

use std::path::PathBuf;
use std::sync::Arc;

use async_trait::async_trait;
use serde_json::Value;
use systemprompt_engine::run::extension::{EngineExtension, ExtensionMetadata, ExtensionTool};
use systemprompt_engine::tools::{Tool, ToolContext, ToolError, ToolOutput};

use crate::store::PlanLocks;

pub const PERMISSION: &str = "plans";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanToolKind {
    Create,
    Update,
    Status,
    Ask,
    Decide,
    PhaseWrite,
    PhaseRemove,
}

impl PlanToolKind {
    pub const ALL: [Self; 7] = [
        Self::Create,
        Self::Update,
        Self::Status,
        Self::Ask,
        Self::Decide,
        Self::PhaseWrite,
        Self::PhaseRemove,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Create => "plan_create",
            Self::Update => "plan_update",
            Self::Status => "plan_status",
            Self::Ask => "plan_ask",
            Self::Decide => "plan_decide",
            Self::PhaseWrite => "plan_phase_write",
            Self::PhaseRemove => "plan_phase_remove",
        }
    }
}

#[derive(Debug, Clone)]
pub struct PlanTool {
    pub kind: PlanToolKind,
    pub plans: PathBuf,
    pub locks: Arc<PlanLocks>,
}

#[async_trait]
impl Tool for PlanTool {
    fn name(&self) -> &str {
        self.kind.name()
    }

    fn description(&self) -> String {
        schema::description(self.kind).to_owned()
    }

    // JSON: the tool's input schema, sent to the model as JSON Schema.
    fn schema(&self) -> Value {
        schema::schema(self.kind)
    }

    // JSON: the object the model wrote, checked against the schema above.
    async fn run(&self, input: Value, ctx: &ToolContext) -> Result<ToolOutput, ToolError> {
        let conversation = ctx.session_id.to_string();
        run::run(
            self,
            input,
            run::At {
                cwd: &ctx.cwd,
                conversation: &conversation,
            },
        )
    }
}

#[derive(Debug, Clone)]
pub struct PlansEngine {
    pub plans: PathBuf,
    pub locks: Arc<PlanLocks>,
}

impl EngineExtension for PlansEngine {
    fn metadata(&self) -> ExtensionMetadata {
        crate::PlansExtension::describe()
    }

    fn tools(&self) -> Vec<ExtensionTool> {
        PlanToolKind::ALL
            .iter()
            .map(|kind| {
                let tool: Arc<dyn Tool> = Arc::new(PlanTool {
                    kind: *kind,
                    plans: self.plans.clone(),
                    locks: Arc::clone(&self.locks),
                });
                ExtensionTool::gated(tool, PERMISSION)
            })
            .collect()
    }
}
