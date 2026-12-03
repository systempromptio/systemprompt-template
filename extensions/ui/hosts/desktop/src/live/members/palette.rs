//! The Messages destination's entries in the command palette, from the
//! intent table the views export; offered while the page is open.

use systemprompt_ui_views::business::{MessagesIntent, messages_bindings_in};
use systemprompt_ui_views::components::palette::PaletteEntry;
use systemprompt_ui_views::frame::work::DestinationView;
use systemprompt_ui_views::transcript::{Reach, RowRef};

use super::super::{LiveApp, work};
use super::messages;

const BOUND: &str = "Messages:";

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

#[must_use]
pub fn palette_entries(app: &LiveApp) -> Vec<PaletteEntry> {
    if !work::shows(app, DestinationView::Messages) {
        return Vec::new();
    }
    let group = DestinationView::Messages.name_in(app.locale);
    messages_bindings_in(app.locale)
        .iter()
        .enumerate()
        .filter_map(|(at, binding)| match binding.reach {
            Reach::Palette(label) if bound(app, at).is_some() => {
                Some(PaletteEntry::new(format!("{BOUND}{at}"), label, group))
            },
            _ => None,
        })
        .collect()
}

// Why: a chosen Messages entry, run as its control runs it; false when the
// entry is not Messages'.
pub fn run_palette(app: &mut LiveApp, id: &str) -> bool {
    let Some(at) = id.strip_prefix(BOUND).and_then(|at| at.parse().ok()) else {
        return false;
    };
    if let Some(chosen) = bound(app, at) {
        messages::intent(app, chosen);
    }
    true
}
