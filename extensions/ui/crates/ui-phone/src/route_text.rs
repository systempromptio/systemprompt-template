//! A route written as text, as a notification or a link names it, read into
//! the screens it opens.

use systemprompt_identifiers::{CallId, ContextId, ScheduledJobId};

use crate::route::Screen;

// Why: the screens a route text names (a notification's or a link's): the
// destination, and the page over it. The forms are the Android app's
// (`approvals/request/<id>`, `runs/run/<id>`, `documents/document/<id>`,
// `inbox/notification/<id>`), and `<destination>/<id>` as well. An empty
// part or an unknown destination names nothing.
#[must_use]
pub fn parse_route(text: &str) -> Option<(Screen, Option<Screen>)> {
    let text = text.trim();
    let (destination, page) = match text.split_once('/') {
        Some((destination, page)) => (destination, Some(page)),
        None => (text, None),
    };
    // Why: home is the new chat, so `chat` names the agent picker over it.
    if destination == "chat" {
        return page.is_none().then_some((Screen::Home, Some(Screen::Chat)));
    }
    let root = match destination {
        "home" => Screen::Home,
        "approvals" => Screen::Approvals,
        "inbox" => Screen::Inbox,
        "runs" => Screen::Runs,
        "schedules" => Screen::Schedules,
        "governance" => Screen::Governance,
        "brain" => Screen::Brain,
        "documents" => Screen::Documents,
        "preferences" | "settings" => Screen::Preferences,
        "remote" => Screen::Remote,
        _ => return None,
    };
    let Some(page) = page else {
        return Some((root, None));
    };
    let id = page.rsplit_once('/').map_or(page, |(_, id)| id);
    if id.is_empty() {
        return None;
    }
    let top = match root {
        Screen::Approvals => Some(Screen::Approval(CallId::new(id))),
        Screen::Runs => Some(Screen::Run(ContextId::try_new(id).ok()?)),
        Screen::Schedules => Some(Screen::Schedule(ScheduledJobId::new(id))),
        Screen::Documents => Some(Screen::Document(id.to_owned())),
        Screen::Inbox => Some(Screen::Notice(id.to_owned())),
        Screen::Governance => Some(Screen::Decision(id.to_owned())),
        Screen::Brain => Some(Screen::Fact(id.to_owned())),
        _ => return None,
    };
    Some((root, top))
}
