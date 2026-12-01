//! The navigation on the plain ground: new chat and home, the sessions
//! grouped by day (runs and past conversations together) as avatar rows
//! with a running or waiting mark, the admitted destinations as icon rows
//! with their counts, and the account line with the live sync state. The
//! same list is the drawer at Compact and the sidebar at Regular. A
//! session filter does not exist yet, so there is no search field (N13).

use chrono::{DateTime, Utc};
use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::feedback::Tone as Status;
use systemprompt_ui_components::glyphs as sp_glyphs;
use systemprompt_ui_components::grouped::{self, GroupedRow, glyphs};
use systemprompt_ui_components::scroll::ScrollArea;
use systemprompt_ui_components::theme::rune::{El, Haptic, Icon, col, el, icon};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;

use super::Ctx;
use crate::bind::session_title;
use crate::clock::absolute;
use crate::model::{ChatLine, SessionRow, Tone, UNTITLED_SESSION};
use crate::route::{Destination, Screen};
use crate::state::PhoneState;

const fn label(destination: Destination) -> &'static str {
    match destination {
        Destination::Approvals => "Approvals",
        Destination::Inbox => "Inbox",
        Destination::Runs => "Runs",
        Destination::Schedules => "Schedules",
        Destination::Documents => "Documents",
        Destination::Preferences => "Settings",
    }
}

#[must_use]
pub fn glyph(destination: Destination) -> &'static Icon {
    match destination {
        Destination::Approvals => &sp_glyphs::SHIELD_CHECK,
        Destination::Inbox => &sp_glyphs::INBOX,
        Destination::Runs => &glyphs::PLAY,
        Destination::Schedules => &sp_glyphs::REFRESH,
        Destination::Documents => &kit_glyphs::FILE_TEXT,
        Destination::Preferences => &sp_glyphs::GEAR,
    }
}

#[must_use]
pub fn count(s: &PhoneState, destination: Destination) -> usize {
    match destination {
        Destination::Approvals => s.approvals.pending.len(),
        Destination::Inbox => s.inbox.unread as usize,
        Destination::Runs
        | Destination::Schedules
        | Destination::Documents
        | Destination::Preferences => 0,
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

/// Runs and past conversations, newest first. Every phone chat is a
/// `Remote` session, so it is listed by both; it is shown once, as the
/// conversation, which opens its transcript.
#[must_use]
pub fn sessions(s: &PhoneState) -> Vec<SessionRow> {
    let chats = |id: &str| s.sessions.iter().any(|chat| chat.id == id);
    let runs = s
        .runs
        .rows
        .iter()
        .filter(|run| !chats(&run.id))
        .map(|run| SessionRow {
            id: run.id.clone(),
            title: session_title(&run.title, &run.agent),
            mode: format!("{} run by {}", run.mode, run.agent),
            tone: run.tone,
            run: true,
            updated_at: run.updated_at,
        });
    let mut all: Vec<SessionRow> = runs.chain(s.sessions.iter().cloned()).collect();
    for row in &mut all {
        if let Some(first) = first_line(s, row) {
            row.title = first;
        }
    }
    all.sort_by_key(|row| std::cmp::Reverse(row.updated_at));
    all
}

/// The first line I sent in the open conversation, for its row while the
/// instance's record names no title of its own.
fn first_line(s: &PhoneState, row: &SessionRow) -> Option<String> {
    if row.title != UNTITLED_SESSION || s.chat.session.as_deref() != Some(row.id.as_str()) {
        return None;
    }
    s.chat.lines.iter().find_map(|line| match line {
        ChatLine::Me { text, .. } => text
            .lines()
            .map(str::trim)
            .find(|words| !words.is_empty())
            .map(str::to_owned),
        _ => None,
    })
}

#[must_use]
pub fn glyph_box(c: &Ctx<'_>, glyph: &'static Icon) -> El {
    let side = Avatar::default_side(c.t);
    el().size(side, side)
        .center()
        .child(icon(glyph, c.t.icons.lg).color(c.t.phone.text_secondary))
}

pub fn session_mark(c: &Ctx<'_>, tone: Tone, pulse: bool) -> Option<El> {
    let t = c.t;
    match tone {
        Tone::Active => Some(grouped::mark(t, "state", "Running", t.phone.signal, pulse)),
        Tone::Waiting => Some(grouped::mark(
            t,
            "state",
            "Waiting for you",
            Status::Warning.colors(t).solid,
            false,
        )),
        Tone::Bad => Some(grouped::mark(
            t,
            "state",
            "Failed",
            Status::Danger.colors(t).solid,
            false,
        )),
        Tone::Neutral | Tone::Good => None,
    }
}

#[must_use]
pub fn is_current(s: &PhoneState, row: &SessionRow) -> bool {
    match s.routes.top() {
        Screen::Run(id) => row.run && *id == row.id,
        Screen::Chat => !row.run && s.chat.session.as_deref() == Some(row.id.as_str()),
        _ => false,
    }
}

/// One session as an avatar row; `detailed` adds its mode and agent under
/// the title (Home's recent list).
pub fn session_row(
    c: &Ctx<'_>,
    s: &PhoneState,
    (prefix, detailed): (&str, bool),
    row: SessionRow,
    pulse: bool,
) -> El {
    let words = format!(
        "{}, {}, updated {}",
        row.title,
        row.mode,
        absolute(row.updated_at)
    );
    let mut item = GroupedRow::new(format!("{prefix}-{}", row.id), row.title.clone())
        .leading(Avatar::new(row.id.clone(), row.title.clone()).build(c.t))
        .selected(is_current(s, &row))
        .label(words);
    if detailed {
        item = item.subtitle(row.mode.clone());
    }
    if let Some(mark) = session_mark(c, row.tone, pulse) {
        item = item.trailing(mark);
    }
    item.on_press(move |s: &mut PhoneState| s.open_session(&row))
        .build(c.t)
}

fn top_rows(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let mut out = Vec::new();
    if s.admitted.chat {
        out.push(
            GroupedRow::new("new-chat", "New chat")
                .leading(glyph_box(c, &glyphs::COMPOSE))
                .on_press(PhoneState::new_chat)
                .build(c.t),
        );
    }
    out.push(
        GroupedRow::new("nav-home", "Home")
            .leading(glyph_box(c, &glyphs::HOME))
            .selected(*s.routes.top() == Screen::Home)
            .on_press(PhoneState::go_home)
            .build(c.t),
    );
    out
}

fn destination_row(c: &Ctx<'_>, s: &PhoneState, destination: Destination) -> El {
    let waiting = count(s, destination);
    let mut words = label(destination).to_owned();
    let mut item = GroupedRow::new(destination.key(), label(destination))
        .leading(glyph_box(c, glyph(destination)))
        .selected(*s.routes.root() == destination.screen());
    if waiting > 0 {
        item = item.meta(waiting.to_string());
        words = format!("{words}, {waiting} waiting");
    }
    item.label(words)
        .on_press_tx(move |s: &mut PhoneState, tx| {
            tx.haptic(Haptic::Selection);
            s.go(destination);
        })
        .build(c.t)
}

pub fn nav(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let t = c.t;
    let sp = &t.layout.space;
    let mut list = ScrollArea::new("sessions").label("Sessions");
    let mut current = "";
    let mut pulsed = false;
    for row in sessions(s) {
        let group = day(c.now, row.updated_at);
        if group != current {
            current = group;
            list = list.child(
                grouped::section_label(t, format!("day-{}", group.to_lowercase()), group)
                    .pt(sp.md)
                    .pb(sp.xxs),
            );
        }
        let pulse = row.tone == Tone::Active && !pulsed;
        pulsed |= pulse;
        list = list.child(session_row(c, s, ("session", false), row, pulse));
    }
    let destinations = s
        .admitted
        .destinations()
        .into_iter()
        .map(|destination| destination_row(c, s, destination));
    vec![
        col()
            .key("nav-list")
            .w_full()
            .h_full()
            .fill(t.phone.canvas)
            .children(top_rows(c, s))
            .child(
                col()
                    .key("sessions-box")
                    .w_full()
                    .grow(1.0)
                    .min_h(sp.none)
                    .child(list.build(t)),
            )
            .children(destinations)
            .child(
                el().key("account-rule")
                    .w_full()
                    .h(t.layout.hairline)
                    .fill(t.phone.row_divider),
            )
            .child(super::account::account(c, s)),
    ]
}
