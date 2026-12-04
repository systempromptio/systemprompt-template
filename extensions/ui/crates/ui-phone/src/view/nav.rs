//! The navigation on the plain ground, top to bottom: New chat, the session
//! search, the sessions grouped by day (runs and past conversations together)
//! as avatar rows with a running or waiting mark in the one part that
//! scrolls, the admitted destinations as a two-column group of tiles with
//! their counts, and the account line with Settings. It keeps the system's
//! top and bottom insets clear, and is the drawer at Compact and the sidebar
//! at Regular.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::glyphs as sp_glyphs;
use systemprompt_ui_components::grouped::{self, GroupedRow, glyphs};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::scroll::ScrollArea;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{El, Haptic, Icon, Tx, col, el, icon, row};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;

use systemprompt_ui_views::conversation::session_list as session_rows;

use super::Ctx;
use super::chat::{is_current, send};
use super::words::ShellWords as W;
use crate::route::{Destination, Screen};
use crate::state::PhoneState;

pub(super) const SEARCH_KEY: &str = "session-search";
pub(super) const SECTIONS_KEY: &str = "nav-sections";
// Why: two tiles share a line of the group.
const TILE_SHARE: f32 = 0.5;

#[must_use]
pub(super) fn label(destination: Destination, locale: Locale) -> &'static str {
    let words = match destination {
        Destination::Approvals => W::Approvals,
        Destination::Inbox => W::Inbox,
        Destination::Runs => W::Runs,
        Destination::Schedules => W::Schedules,
        Destination::Governance => W::Governance,
        Destination::Brain => return super::brain::TITLE,
        Destination::Documents => W::Documents,
        Destination::Preferences => W::Settings,
    };
    words.text(locale)
}

#[must_use]
pub(super) fn glyph(destination: Destination) -> &'static Icon {
    match destination {
        Destination::Approvals => &sp_glyphs::SHIELD_CHECK,
        Destination::Inbox => &sp_glyphs::INBOX,
        Destination::Runs => &glyphs::PLAY,
        Destination::Schedules => &sp_glyphs::CLOCK,
        Destination::Governance => &sp_glyphs::SCALES,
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
        .soft()
        .input_key(SEARCH_KEY)
        .view(c.t, &s.conversation.search, |s: &mut PhoneState| {
            &mut s.conversation.search
        });
    col()
        .key("session-search-box")
        .w_full()
        .px(sp.md)
        .py(sp.xs)
        .child(super::touch(field, c).items_center().justify_center())
}

// Why: the Conversation section's list as the shared view draws it: the
// sessions a search keeps by day, what an empty list says, and the way to
// older and archived ones where the phone serves them.
fn session_list(c: &Ctx<'_>, s: &PhoneState) -> El {
    let rows = session_rows(
        c.t,
        &s.conversation,
        (c.size, send),
        |row| is_current(s, row),
        c.reduced,
    );
    ScrollArea::new("sessions")
        .label(W::Sessions.text(s.locale))
        .children(rows)
        .build(c.t)
}

fn tile_glyph(c: &Ctx<'_>, glyph: &'static Icon) -> El {
    icon(glyph, c.t.icons.md).color(c.t.phone.text_secondary)
}

fn destination_tile(c: &Ctx<'_>, s: &PhoneState, destination: Destination) -> El {
    let waiting = count(s, destination);
    let named = label(destination, s.locale);
    let mut words = named.to_owned();
    let mut item = GroupedRow::new(destination.key(), named)
        .dense()
        .leading(tile_glyph(c, glyph(destination)))
        .selected(*s.routes.root() == destination.screen());
    if waiting > 0 {
        item = item.meta(waiting.to_string());
        let count = waiting.to_string();
        words = W::LabelWaiting.say(s.locale, &[("label", named), ("count", &count)]);
    }
    item.label(words)
        .on_press_tx(move |s: &mut PhoneState, tx| {
            tx.haptic(Haptic::Selection);
            s.go(destination);
        })
        .build(c.t)
}

fn remote_tile(c: &Ctx<'_>, s: &PhoneState) -> El {
    GroupedRow::new("nav-remote", W::Remote.text(s.locale))
        .label(super::remote::remote_nav_label(s.locale))
        .dense()
        .leading(tile_glyph(c, &sp_glyphs::MONITOR))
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

// Why: the destinations stay one press away under any number of sessions,
// in the least height that keeps each a touch target: two to a line.
fn sections(c: &Ctx<'_>, s: &PhoneState) -> El {
    let sp = &c.t.layout.space;
    // Why: Settings sits on the account line at the foot, not among them.
    let mut tiles: Vec<El> = s
        .admitted
        .destinations()
        .into_iter()
        .filter(|destination| *destination != Destination::Preferences)
        .map(|destination| destination_tile(c, s, destination))
        .collect();
    tiles.push(remote_tile(c, s));
    let mut group = col().key(SECTIONS_KEY).w_full().px(sp.xs).pb(sp.xs).child(
        grouped::section_label(c.t, "sections-heading", W::Sections.text(s.locale))
            .px(sp.sm)
            .pt(sp.sm)
            .pb(sp.xxs),
    );
    let mut tiles = tiles.into_iter();
    let mut line = 0;
    while let Some(first) = tiles.next() {
        let half = |tile: El| el().w_frac(TILE_SHARE).child(tile);
        let pair = row().key(format!("sections-line-{line}")).w_full();
        // Why: an odd one out keeps the whole line, so its name is not cut.
        group = group.child(match tiles.next() {
            Some(second) => pair.child(half(first)).child(half(second)),
            None => pair.child(first),
        });
        line += 1;
    }
    group
}

pub(super) fn nav(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let t = c.t;
    let sp = &t.layout.space;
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
            .child(sections(c, s))
            .child(rule(c, "account-rule"))
            .child(super::account::account(c, s)),
    ]
}
