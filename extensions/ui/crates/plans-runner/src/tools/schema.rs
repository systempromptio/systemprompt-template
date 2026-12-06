//! What each plan tool tells the model and the input it takes.

use serde_json::{Value, json};

use super::PlanToolKind;

pub(super) const fn description(kind: PlanToolKind) -> &'static str {
    match kind {
        PlanToolKind::Create => {
            "Create a draft plan for this conversation: a title, its level (simple, medio, alto), the goal and the plan text. The person activates and runs it from the plans panel; this tool never runs it."
        },
        PlanToolKind::Update => "Replace the text of a draft plan. Only a draft can change.",
        PlanToolKind::Status => {
            "Report the plans of this conversation's folder, or one plan: its state, each phase's status and the pending decisions."
        },
        PlanToolKind::Ask => {
            "Ask the person a decision of a plan. A decision that blocks a phase holds it until the person answers. Stop working after asking."
        },
        PlanToolKind::Decide => {
            "Record a decision you took for a plan, with review true when the person should look at it."
        },
        PlanToolKind::PhaseWrite => {
            "Create or replace a phase of a draft plan: its folder name (NN-name), who carries it out (haiku, sonnet, opus, here, person), what it depends on, its check and its text."
        },
        PlanToolKind::PhaseRemove => "Remove a phase of a draft plan by its folder name.",
    }
}

// JSON: each tool's input schema, sent to the model as JSON Schema.
pub(super) fn schema(kind: PlanToolKind) -> Value {
    let plan = json!({"type": "string", "description": "The plan's folder name."});
    match kind {
        PlanToolKind::Create => json!({
            "type": "object",
            "properties": {
                "title": {"type": "string"},
                "level": {"type": "string", "enum": ["simple", "medio", "alto"]},
                "goal": {"type": "string"},
                "body": {"type": "string"}
            },
            "required": ["title", "goal"]
        }),
        PlanToolKind::Update => json!({
            "type": "object",
            "properties": {"plan": plan, "body": {"type": "string"}},
            "required": ["plan", "body"]
        }),
        PlanToolKind::Status => json!({"type": "object", "properties": {"plan": plan}}),
        PlanToolKind::Ask => json!({
            "type": "object",
            "properties": {
                "plan": plan,
                "question": {"type": "string"},
                "options": {"type": "array", "items": {"type": "string"}},
                "phase": {"type": "string"},
                "blocks": {"type": "string", "description": "The phase this decision holds until it is answered."}
            },
            "required": ["plan", "question"]
        }),
        PlanToolKind::Decide => json!({
            "type": "object",
            "properties": {
                "plan": plan,
                "question": {"type": "string"},
                "answer": {"type": "string"},
                "phase": {"type": "string"},
                "review": {"type": "boolean"}
            },
            "required": ["plan", "question", "answer"]
        }),
        PlanToolKind::PhaseWrite => json!({
            "type": "object",
            "properties": {
                "plan": plan,
                "phase": {"type": "string", "description": "The phase's folder name, NN-name."},
                "title": {"type": "string"},
                "executor": {"type": "string", "enum": ["haiku", "sonnet", "opus", "here", "person"]},
                "agent": {"type": "string"},
                "depends": {"type": "array", "items": {"type": "string"}},
                "rounds": {"type": "integer", "minimum": 1},
                "verify": {
                    "type": "object",
                    "properties": {
                        "kind": {"type": "string", "enum": ["command", "ai", "person"]},
                        "run": {"type": "string"},
                        "timeout": {"type": "integer", "minimum": 1},
                        "expect": {"type": "integer", "minimum": 0}
                    },
                    "required": ["kind"]
                },
                "body": {"type": "string"}
            },
            "required": ["plan", "phase", "executor", "body"]
        }),
        PlanToolKind::PhaseRemove => json!({
            "type": "object",
            "properties": {"plan": plan, "phase": {"type": "string"}},
            "required": ["plan", "phase"]
        }),
    }
}
