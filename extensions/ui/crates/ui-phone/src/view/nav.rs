//! The navigation: new chat, home, the sessions grouped by day (runs and
//! past conversations together), the admitted destinations with their
//! counts at the foot, and the account line with the live sync state. The
//! same list is the drawer at Compact and the sidebar at Regular.

use chrono::{DateTime, Utc};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::layout::SectionHeader;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::scroll::ScrollArea;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography::meta;

use super::Ctx;
use crate::clock::{absolute, relative};
use crate::model::{Connection, SessionRow};
use crate::route::Destination;
use crate::state::PhoneState;

const fn label(destination: Destination) -> &'static str {
    match destination {
        Destination::Approvals => "Approvals",
        Destination::Inbox => "Inbox",
        Destination::Runs => "Runs",
        Destination::Documents => "Documents",
        Destination::Preferences => "Settings",
    }
}

fn count(s: &PhoneState, destination: Destination) -> usize {
    match destination {
        Destination::Approvals => s.approvals.pending.len(),
        Destination::Inbox => s.inbox.unread as usize,
        Destination::Runs | Destination::Documents | Destination::Preferences => 0,
    }
}

fn day(now: DateTime<Utc>, at: DateTime<Utc>) -> &'static str {
    let days = now
        .date_naive()
        .signed_duration_since(at.date_naive())
        .num_days();
    match days {
        ..=0 => "Today",
        1 => "Yesterday",
        _ => "Earlier",
    }
}

/// Runs and past conversations, newest first.
#[must_use]
pub fn sessions(s: &PhoneState) -> Vec<SessionRow> {
    let runs = s.runs.rows.iter().map(|run| SessionRow {
        id: run.id.clone(),
        title: run.title.clone(),
        mode: run.mode.clone(),
        tone: run.tone,
        run: true,
        updated_at: run.updated_at,
    });
    let mut all: Vec<SessionRow> = runs.chain(s.sessions.iter().cloned()).collect();
    all.sort_by_key(|row| std::cmp::Reverse(row.updated_at));
    all
}

fn session_row(c: &Ctx<'_>, row: SessionRow) -> El {
    let words = format!(
        "{}, {}, updated {}",
        row.title,
        row.mode,
        absolute(row.updated_at)
    );
    let key = format!("session-{}", row.id);
    ListRow::new(key, row.title.clone())
        .subtitle(row.mode.clone())
        .meta(relative(c.now, row.updated_at))
        .on_press(move |s: &mut PhoneState| s.open_session(&row))
        .build(c.t)
        .role("button")
        .min_h(c.size.hit_target(c.t))
        .label(words)
}

fn sync_words(s: &PhoneState) -> String {
    match &s.connection {
        Connection::Online => "Synced".to_owned(),
        Connection::Reconnecting { .. } => "Reconnecting".to_owned(),
        Connection::Offline => "Offline".to_owned(),
        Connection::Stale { .. } => "Not synced".to_owned(),
    }
}

/// The navigation's children, top to bottom.
pub fn nav(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let mut out = Vec::new();
    if s.admitted.chat {
        out.push(super::touch(
            ButtonProps::new("new-chat", "New chat")
                .size(super::control(c.size))
                .kind(ButtonKind::Primary)
                .view(c.t, PhoneState::new_chat),
            c,
        ));
    }
    out.push(
        ListRow::new("nav-home", "Home")
            .on_press(PhoneState::go_home)
            .build(c.t)
            .role("button")
            .min_h(c.size.hit_target(c.t)),
    );
    let mut list = ScrollArea::new("sessions").label("Sessions");
    let mut current = "";
    for row in sessions(s) {
        let group = day(c.now, row.updated_at);
        if group != current {
            current = group;
            list = list.child(
                SectionHeader::new(format!("day-{}", group.to_lowercase()), group)
                    .level(2)
                    .build(c.t),
            );
        }
        list = list.child(session_row(c, row));
    }
    out.push(
        col()
            .key("sessions-box")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .child(list.build(c.t)),
    );
    for destination in s.admitted.destinations() {
        let waiting = count(s, destination);
        let mut item = ListRow::new(destination.key(), label(destination))
            .on_press(move |s: &mut PhoneState| s.go(destination));
        let mut words = label(destination).to_owned();
        if waiting > 0 {
            item = item.meta(waiting.to_string());
            words = format!("{words}, {waiting} waiting");
        }
        out.push(
            item.build(c.t)
                .role("button")
                .min_h(c.size.hit_target(c.t))
                .label(words),
        );
    }
    let account = format!(
        "{} · {} · {}",
        s.user.clone().unwrap_or_else(|| "Signed in".to_owned()),
        s.instance.clone().unwrap_or_default(),
        sync_words(s)
    );
    out.push(
        meta(c.t, c.size, account.clone())
            .key("account")
            .label(account)
            .wrap(),
    );
    out
}
