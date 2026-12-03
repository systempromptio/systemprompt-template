//! What a tool call's row calls itself: for a built-in tool its name then the
//! title it gave, for an MCP tool the title its server declared alone, with
//! the server beside it as secondary text.

use systemprompt_screens::transcript::ToolKind;

use super::rows::ToolRow;

pub(super) struct Label {
    pub main: String,
    pub server: Option<String>,
}

pub(super) fn of(call: &ToolRow) -> Label {
    let summary = &call.summary;
    if summary.kind != ToolKind::External {
        // a title the tool gave is shown only when the subject does not say it
        let main = match (&summary.title, &summary.subject) {
            (Some(title), Some(subject)) if title != subject => {
                format!("{} {title}", summary.name)
            },
            (Some(title), None) => format!("{} {title}", summary.name),
            _ => summary.name.clone(),
        };
        return Label { main, server: None };
    }
    let main = summary.title.clone().unwrap_or_else(|| humanised(call));
    Label {
        main,
        server: call.server.clone(),
    }
}

// Why: before a title exists the model-facing id is all there is; it reads as
// words, without the `server_` the engine put before the tool's own name.
fn humanised(call: &ToolRow) -> String {
    let name = &call.summary.name;
    let bare = call.tool.as_deref().or_else(|| {
        let prefix = format!("{}_", call.server.as_deref()?);
        name.strip_prefix(&prefix)
    });
    let words = bare.unwrap_or(name).replace(['_', '-'], " ");
    let mut chars = words.trim().chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}
