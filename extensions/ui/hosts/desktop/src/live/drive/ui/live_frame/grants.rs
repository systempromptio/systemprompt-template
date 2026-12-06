//! Where the viewer stands on each connector a page declares (granted, ask
//! first or blocked, dynapps `prompts.js`), and forgetting a decision through
//! the instance's permissions route, so the next call asks again.

use systemprompt_identifiers::McpServerId;
use systemprompt_models::documents::live_pages::{ConsentState, LivePagePermissions};
use systemprompt_ui_views::drive::live_page::LiveGrant;

use super::super::super::super::LiveApp;
use super::flow::{ask, declared, desk};
use super::{LiveCall, LiveConsent};

fn scope(server: &McpServerId) -> String {
    format!("mcp:{}", server.as_str())
}

#[must_use]
pub(crate) fn grant(p: &LivePagePermissions, server: &McpServerId) -> LiveGrant {
    let state = p
        .states
        .get(&scope(server))
        .or_else(|| p.states.get("mcp"))
        .copied();
    match state {
        Some(ConsentState::Granted) => LiveGrant::Granted,
        Some(ConsentState::Denied) => LiveGrant::Blocked,
        _ => LiveGrant::AskFirst,
    }
}

// Why: the page's consent is read again from the answer, so a forgotten
// connector asks before its next call.
pub(crate) fn revoke(app: &mut LiveApp, index: usize) {
    let d = desk(app);
    let (Some(document), Some(p)) = (d.document.clone(), d.permissions.as_ref()) else {
        return;
    };
    let Some((server, _)) = declared(p).into_iter().nth(index) else {
        return;
    };
    d.consent = LiveConsent::Reading;
    ask(
        app,
        LiveCall::Revoke {
            document,
            scope: scope(&server),
        },
    );
}
