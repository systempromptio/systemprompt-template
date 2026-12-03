//! The Messages and Members destinations' entries in the command palette,
//! from the intent tables the views export; each is offered while its page
//! is open.

use systemprompt_ui_views::business::{
    MembersIntent, MessagesIntent, members_bindings_in, messages_bindings_in,
};
use systemprompt_ui_views::components::palette::PaletteEntry;
use systemprompt_ui_views::frame::work::DestinationView;
use systemprompt_ui_views::transcript::{Reach, RowRef};

use super::super::{LiveApp, work};
use super::{messages, people};

const BOUND: &str = "Messages:";
const MEMBER_BOUND: &str = "Members:";

// Why: an intent on one conversation takes the first listed, one on an
// attachment the first waiting; with none, the entry is not offered.
fn bound(app: &LiveApp, at: usize) -> Option<MessagesIntent> {
    let bindings = messages_bindings_in(app.locale);
    let binding = bindings.get(at)?;
    let held = &app.members.messages;
    match binding.intent(Some(RowRef(String::new())))? {
        MessagesIntent::Open(_) => {
            binding.intent(held.conversations.first().map(|c| RowRef(c.id.to_string())))
        },
        MessagesIntent::RemoveAttachment(_) => binding.intent(
            held.attachments
                .first()
                .map(|(id, _)| RowRef(id.to_string())),
        ),
        plain => Some(plain),
    }
}

// Why: an intent on one member takes the first listed; with none, the entry
// is not offered.
fn member_bound(app: &LiveApp, at: usize) -> Option<MembersIntent> {
    let bindings = members_bindings_in(app.locale);
    let binding = bindings.get(at)?;
    let first = app
        .members
        .people
        .members
        .first()
        .map(|m| RowRef(m.id.to_string()));
    match binding.intent(Some(RowRef(String::new())))? {
        MembersIntent::Message(_) | MembersIntent::ToggleSelect(_) => binding.intent(first),
        plain => Some(plain),
    }
}

#[must_use]
pub fn palette_entries(app: &LiveApp) -> Vec<PaletteEntry> {
    let mut entries = Vec::new();
    if work::shows(app, DestinationView::Messages) {
        let group = DestinationView::Messages.name_in(app.locale);
        entries.extend(
            messages_bindings_in(app.locale)
                .iter()
                .enumerate()
                .filter_map(|(at, binding)| match binding.reach {
                    Reach::Palette(label) if bound(app, at).is_some() => {
                        Some(PaletteEntry::new(format!("{BOUND}{at}"), label, group))
                    },
                    _ => None,
                }),
        );
    }
    if work::shows(app, DestinationView::Members) {
        let group = DestinationView::Members.name_in(app.locale);
        entries.extend(
            members_bindings_in(app.locale)
                .iter()
                .enumerate()
                .filter_map(|(at, binding)| match binding.reach {
                    Reach::Palette(label) if member_bound(app, at).is_some() => Some(
                        PaletteEntry::new(format!("{MEMBER_BOUND}{at}"), label, group),
                    ),
                    _ => None,
                }),
        );
    }
    entries
}

// Why: a chosen Messages or Members entry, run as its control runs it; false
// when the entry is neither's.
pub fn run_palette(app: &mut LiveApp, id: &str) -> bool {
    if let Some(at) = id.strip_prefix(BOUND).and_then(|at| at.parse().ok()) {
        if let Some(chosen) = bound(app, at) {
            messages::intent(app, chosen);
        }
        return true;
    }
    let Some(at) = id.strip_prefix(MEMBER_BOUND).and_then(|at| at.parse().ok()) else {
        return false;
    };
    if let Some(chosen) = member_bound(app, at) {
        people::intent(app, chosen);
    }
    true
}
