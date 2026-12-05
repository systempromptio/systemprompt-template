//! What a person can do from a kept artifact: run a tool or ask the agent.

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Action {
    pub id: String,
    pub label: String,
    pub run: ActionRun,
    #[serde(default)]
    pub confirm: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ActionRun {
    Tool {
        server: String,
        tool: String,
        #[serde(default)]
        input: Value,
    },
    Prompt {
        text: String,
    },
}
