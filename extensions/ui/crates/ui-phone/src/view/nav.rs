//! The navigation on the plain ground, top to bottom: New chat, the session
//! search, the sessions grouped by day (runs and past conversations together)
//! as avatar rows with a running or waiting mark, the admitted destinations
//! as icon rows with their counts, and the account line with Settings. It
//! keeps the system's top and bottom insets clear, and is the drawer at
//! Compact and the sidebar at Regular.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::glyphs as sp_glyphs;
use systemprompt_ui_components::grouped::{self, GroupedRow, glyphs};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::scroll::ScrollArea;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{El, Haptic, Icon, Tx, col, el, icon};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_components::typography::meta;

use super::Ctx;
use super::session_row::session_row;
use super::words::ShellWords as W;
use crate::model::Tone;
use crate::route::{Destination, Screen};
use crate::state::PhoneState;
use crate::state::sessions::{self, Day};

pub(super) const SEARCH_KEY: &str = "session-search";

#[must_use]
pub(super) const fn label(destination: Destination) -> &'static str {
    match destination {
        Destination::Approvals => "Approvals",
        Destination::Inbox => "Inbox",
        Destination::Runs => "Runs",
        Destination::Schedules => "Schedules",
        Destination::Governance => "Governance",
        Destination::Brain => super::brain::TITLE,
        Destination::Documents => "Documents",
        Destination::Preferences => "Settings",
    }
}

#[must_use]
pub(super) fn glyph(destination: Destination) -> &'static Icon {
    match destination {
        Destination::Approvals => &sp_glyphs::SHIELD_CHECK,
        Destination::Inbox => &sp_glyphs::INBOX,
        Destination::Runs => &glyphs::PLAY,
        Destination::Schedules => &sp_glyphs::REFRESH,
        Destination::Governance => &sp_glyphs::INSTANCE,
        Destination::Brain => &kit_glyphs::SPARKLE,
        Destination::Documents => &kit_glyphs::FILE_TEXT,
        Destination::Preferences => &sp_glyphs::GEAR,
    }
}

#[must_use]
pub(super) fn count(s: &PhoneState, destination: Destination) -> usize {
    match destination {
        Destination::Approvals => s.waiting_approvals(),
        Destination::Inbox => s.unread_notices(),
        Destination::Runs
        | Destination::Schedules
        | Destination::Governance
        | Destination::Brain
        | Destination::Documents
        | Destination::Preferences => 0,
    }
}

const fn day_words(day: Day) -> W {
    match day {
        Day::Today => W::Today,
        Day::Yesterday => W::Yesterday,
        Day::Earlier => W::Earlier,
    }
}

#[must_use]
pub(super) fn glyph_box(c: &Ctx<'_>, glyph: &'static Icon) -> El {
    let side = Avatar::default_side(c.t);
    el().size(side, side)
        .center()
        .child(icon(glyph, c.t.icons.lg).color(c.t.phone.text_secondary))
}

// Why: a press that is felt as a selection tick before it navigates.
fn ticked(act: fn(&mut PhoneState)) -> impl Fn(&mut PhoneState, &mut Tx) + 'static {
    move |s: &mut PhoneState, tx: &mut Tx| {
        tx.haptic(Haptic::Selection);
        act(s);
    }
}

// Why: New chat is always first. Where the instance does not admit chat it
// stays in its place, not pressable, with the reason under it.
fn new_chat(c: &Ctx<'_>, s: &PhoneState) -> El {
    let words = W::NewChat.text(s.locale);
    let item = GroupedRow::new("new-chat", words).leading(glyph_box(c, &glyphs::COMPOSE));
    if !s.admitted.chat {
        let reason = W::ChatNotOffered.text(s.locale);
        return item
            .subtitle(reason)
            .title_ink(c.t.phone.text_tertiary)
            .label(format!("{words}. {reason}"))
            .build(c.t)
            .disabled(true);
    }
    item.selected(*s.routes.top() == Screen::Home)
        .on_press_tx(ticked(PhoneState::new_chat))
        .build(c.t)
}

fn search(c: &Ctx<'_>, s: &PhoneState) -> El {
    let sp = &c.t.layout.space;
    let field = TextFieldProps::new("session-search-field", W::SearchSessions.text(s.locale))
        .labelless()
        .placeholder(W::Search.text(s.locale))
        .leading_icon(&kit_glyphs::SEARCH)
        .input_key(SEARCH_KEY)
        .view(c.t, &s.search, |s: &mut PhoneState| &mut s.search);
    col()
        .key("session-search-box")
        .w_full()
        .px(sp.md)
        .py(sp.xs)
        .child(super::touch(field, c).items_center().justify_center())
}

fn session_list(c: &Ctx<'_>, s: &PhoneState) -> El {
    let t = c.t;
    let sp = &t.layout.space;
    let all = sessions::listed(s);
    let none_yet = all.is_empty();
    let groups = sessions::grouped(sessions::matching(all, &s.search.text), c.now);
    let mut list = ScrollArea::new("sessions").label(W::Sessions.text(s.locale));
    if groups.is_empty() {
        let words = if none_yet {
            W::NoSessions
        } else {
            W::NoMatches
        };
        list = list.child(
            meta(t, c.size, words.text(s.locale))
                .key("sessions-empty")
                .role("status")
                .label(words.text(s.locale))
                .color(t.phone.text_tertiary)
                .px(sp.md)
                .py(sp.sm),
        );
    }
    let mut pulsed = false;
    for (day, rows) in groups {
        list = list.child(
            grouped::section_label(t, day.key(), day_words(day).text(s.locale))
                .pt(sp.md)
                .pb(sp.xxs),
        );
        for row in rows {
            let pulse = row.tone == Tone::Active && !pulsed;
            pulsed |= pulse;
            list = list.child(session_row(c, s, "session", row, pulse).build(t));
        }
    }
    list.build(t)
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

fn remote_row(c: &Ctx<'_>, s: &PhoneState) -> El {
    GroupedRow::new("nav-remote", super::remote::remote_nav_label(s.locale))
        .leading(glyph_box(c, &sp_glyphs::MONITOR))
        .selected(*s.routes.root() == Screen::Remote)
        .on_press_tx(ticked(PhoneState::open_remote))
        .build(c.t)
}

fn rule(c: &Ctx<'_>, key: &'static str) -> El {
    el().key(key)
        .w_full()
        .h(c.t.layout.hairline)
        .fill(c.t.phone.row_divider)
}

pub(super) fn nav(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let t = c.t;
    let sp = &t.layout.space;
    // Why: Settings sits on the account line at the foot, not among the rows.
    let destinations = s
        .admitted
        .destinations()
        .into_iter()
        .filter(|destination| *destination != Destination::Preferences)
        .map(|destination| destination_row(c, s, destination));
    vec![
        col()
            .key("nav-list")
            .w_full()
            .h_full()
            .pt(c.insets.top + sp.xs)
            .pb(c.insets.bottom + sp.xs)
            .fill(t.phone.canvas)
            .child(new_chat(c, s))
            .child(search(c, s))
            .child(
                col()
                    .key("sessions-box")
                    .w_full()
                    .grow(1.0)
                    .min_h(sp.none)
                    .child(session_list(c, s)),
            )
            .child(rule(c, "sessions-rule"))
            .children(destinations)
            .child(remote_row(c, s))
            .child(rule(c, "account-rule"))
            .child(super::account::account(c, s)),
    ]
}
