//! The example's data: the models, a permission request, and the mode list
//! the scenes open their pickers and docks on.

use systemprompt_screens::run::{ModelSpec, Protocol};
use systemprompt_screens::store::JsonMap;
use systemprompt_screens::tools::PermissionRequest;
use systemprompt_ui_views::pickers::{PickerItem, PickerList, model_items};

pub(crate) fn models() -> Vec<ModelSpec> {
    let spec = |id: &str, name: &str, protocol, context, output| ModelSpec {
        effort: Vec::new(),
        provider: None,
        id: id.to_owned(),
        name: name.to_owned(),
        protocol,
        context_window: context,
        max_output: output,
        supports: systemprompt_screens::run::Supports::default(),
        cost: None,
    };
    vec![
        spec(
            "claude-sonnet",
            "Claude Sonnet",
            Protocol::Messages,
            200_000,
            64_000,
        ),
        spec(
            "claude-opus",
            "Claude Opus",
            Protocol::Messages,
            200_000,
            32_000,
        ),
        spec(
            "claude-haiku",
            "Claude Haiku",
            Protocol::Messages,
            200_000,
            8_000,
        ),
        spec(
            "gpt-large",
            "GPT Large",
            Protocol::ChatCompletions,
            400_000,
            128_000,
        ),
        spec(
            "local-qwen",
            "Local Qwen",
            Protocol::ChatCompletions,
            32_000,
            4_000,
        ),
    ]
}

pub(crate) fn request(title: &str, pattern: &str, always: &[&str]) -> PermissionRequest {
    PermissionRequest {
        permission: "read".to_owned(),
        patterns: vec![pattern.to_owned()],
        always: always.iter().map(|a| (*a).to_owned()).collect(),
        title: title.to_owned(),
        metadata: JsonMap::new().into(),
    }
}

pub(crate) fn ready_models() -> PickerList {
    PickerList::Ready(model_items(
        &models(),
        Some("claude-sonnet"),
        &["claude-opus".to_owned()],
    ))
}

pub(crate) fn modes() -> PickerList {
    PickerList::Ready(vec![
        PickerItem::new("build", "Build", "Modes")
            .hint("Edits files and runs commands, asking first")
            .current(true),
        PickerItem::new("plan", "Plan", "Modes").hint("Reads and proposes; changes nothing"),
        PickerItem::new("ask", "Ask", "Modes").hint("Answers questions about the project"),
    ])
}
