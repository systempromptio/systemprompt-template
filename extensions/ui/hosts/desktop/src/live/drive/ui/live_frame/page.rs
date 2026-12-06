//! The live page as the view reads it: its connectors with where the viewer
//! stands on each, the prompt it waits on, the status line and the frame.

use systemprompt_identifiers::{DocumentId, McpServerId};
use systemprompt_ui_views::drive::live_page::{
    LiveGrant, LivePage, LivePrompt, LiveServer, LiveStatus, LiveTool,
};

use super::super::super::super::LiveApp;
use super::flow::declared;
use super::{CALL_LIMIT, LiveConsent, grants};

#[must_use]
pub(crate) fn page(
    app: &LiveApp,
    (document, name): (&DocumentId, &str),
    publisher: String,
) -> LivePage {
    let d = &app.drive.ui.live;
    let p = d
        .permissions
        .as_ref()
        .filter(|_| d.document.as_ref() == Some(document));
    let named = |id: &McpServerId| {
        p.and_then(|p| p.servers.iter().find(|s| &s.id == id))
            .map_or_else(|| id.as_str().to_owned(), |s| s.name.clone())
    };
    let servers: Vec<LiveServer> = p
        .map(declared)
        .unwrap_or_default()
        .into_iter()
        .map(|(id, tools)| LiveServer {
            name: named(&id),
            grant: p.map_or(LiveGrant::AskFirst, |p| grants::grant(p, &id)),
            tools: tools
                .into_iter()
                .map(|name| LiveTool {
                    writes: d.writes.iter().any(|(s, t)| s == &id && t == &name),
                    name,
                })
                .collect(),
            id,
        })
        .collect();
    let prompt = if d.consent == LiveConsent::Asking {
        Some(LivePrompt::Consent {
            servers: servers.iter().map(|s| s.id.clone()).collect(),
        })
    } else {
        super::approve::waiting(d).map(|call| LivePrompt::Confirm {
            summary: super::approve::summary(call.input.as_ref()),
            server: call.server,
            tool: call.tool,
            connector: false,
        })
    };
    LivePage {
        locale: app.locale,
        document: document.clone(),
        name: name.to_owned(),
        publisher,
        servers,
        prompt,
        status: LiveStatus {
            calls_left: CALL_LIMIT.saturating_sub(d.calls),
            limit: CALL_LIMIT,
            reading: d.heading.clone(),
            withheld: d.withheld,
        },
        frame: super::super::live_frame(app.drive.ui.live_slot.view()),
    }
}
