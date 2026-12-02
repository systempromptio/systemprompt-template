//! The account line at the foot of the navigation: who is signed in, to
//! which instance, and the live sync state as a small mark.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::feedback::Tone as Status;
use systemprompt_ui_components::grouped::{self, GroupedRow};
use systemprompt_ui_components::theme::rune::El;

use super::Ctx;
use crate::model::Connection;
use crate::state::PhoneState;

fn sync(c: &Ctx<'_>, s: &PhoneState) -> El {
    let (words, tone) = match &s.connection {
        Connection::Online => ("Synced", Status::Success),
        Connection::Reconnecting { .. } => ("Reconnecting", Status::Warning),
        Connection::Offline => ("Offline", Status::Danger),
        Connection::Stale { .. } => ("Not synced", Status::Warning),
    };
    grouped::mark(c.t, "sync", words, tone.colors(c.t).solid, false)
}

pub(super) fn account(c: &Ctx<'_>, s: &PhoneState) -> El {
    let name = s.user.clone().unwrap_or_else(|| "Signed in".to_owned());
    let sync_words = match &s.connection {
        Connection::Online => "Synced",
        Connection::Reconnecting { .. } => "Reconnecting",
        Connection::Offline => "Offline",
        Connection::Stale { .. } => "Not synced",
    };
    let words = format!(
        "{name} · {} · {sync_words}",
        s.instance.clone().unwrap_or_default()
    );
    let mut item = GroupedRow::new("account", name.clone())
        .leading(Avatar::new(name.clone(), name).build(c.t))
        .label(words)
        .trailing(sync(c, s));
    if let Some(instance) = &s.instance {
        item = item.subtitle(instance.clone());
    }
    item.build(c.t)
}
