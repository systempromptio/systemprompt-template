//! Home is a new chat.
//!
//! The greeting under the brand mark leads the page, then what needs you (only
//! destinations with something waiting), the recent sessions and what to ask
//! first, and the composer always docked at the foot, whose first send starts a
//! conversation and pushes it. Where chat is not offered, or no agent is
//! listed, the composer stays and says why.
//!
//! On its first showing the mark arrives from the launch page, the greeting
//! and the card enter, and the recent rows follow one after another.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::motion;
use systemprompt_ui_components::scroll::ScrollArea;
use systemprompt_ui_components::surface::brand_mark;
use systemprompt_ui_components::theme::rune::{El, Haptic, col};
use systemprompt_ui_components::typography::page_title;
use systemprompt_ui_views::conversation::{RowLook, session_row, suggestions};

use super::Ctx;
use super::chat::{composer, send};
use super::nav::{glyph, glyph_box};
use super::words::ShellWords as W;
use crate::model::Suggestion;
use crate::route::{Destination, Screen};
use crate::state::PhoneState;

// Why: How many recent sessions home lists; the drawer holds the rest.
const RECENT: usize = 3;
pub(super) const GREETING_KEY: &str = "greeting";
pub(super) const RECENTS_HEADING_KEY: &str = "recents-heading";

// Why: the inbox and the approvals queue count from their sections once
// those have read, so the card moves with a mark or a decision made here;
// before that, and for every other destination, home's own summary counts.
fn waiting_count(s: &PhoneState, suggestion: &Suggestion) -> usize {
    match suggestion.destination {
        Destination::Approvals if s.approvals.queue.is_some() => s.waiting_approvals(),
        Destination::Inbox if s.notifications.feed.is_some() => s.unread_notices(),
        _ => usize::try_from(suggestion.count).unwrap_or(usize::MAX),
    }
}

fn needs_you(c: &Ctx<'_>, s: &PhoneState) -> Option<El> {
    let rows: Vec<El> = s
        .home
        .suggestions
        .iter()
        .map(|suggestion| (suggestion, waiting_count(s, suggestion)))
        .filter(|(_, count)| *count > 0)
        .map(|(suggestion, count)| {
            let destination = suggestion.destination;
            let waiting = W::Waiting.say(s.locale, &[("count", &count.to_string())]);
            GroupedRow::new(
                format!("suggest-{}", destination.key()),
                suggestion.label.clone(),
            )
            .leading(glyph_box(c, glyph(destination)))
            .meta(count.to_string())
            .chevron()
            .label(format!("{}, {waiting}", suggestion.label))
            .on_press_tx(move |s: &mut PhoneState, tx| {
                tx.haptic(Haptic::Selection);
                s.go(destination);
            })
            .build(c.t)
        })
        .collect();
    if rows.is_empty() {
        return None;
    }
    let card = GroupedCard::new(
        "needs-you",
        grouped::inset(c.t, Some(Avatar::default_side(c.t))),
    )
    .rows(rows)
    .fill(c.t.phone.raised)
    .build(c.t);
    Some(motion::entrance(
        c.t,
        col()
            .key("needs-you-box")
            .w_full()
            .child(motion::still(card)),
    ))
}

// Why: the recent rows enter one after another on home's first showing.
// While home is the page on top, a row's title is one end of the flight to
// the header of the session it opens; under a pushed page it is not, so the
// flight has one source.
fn recents(c: &Ctx<'_>, s: &PhoneState) -> Option<El> {
    let t = c.t;
    let on_top = *s.routes.top() == Screen::Home;
    let listed = s.conversation.sessions.rows.iter().flatten();
    let rows: Vec<El> = listed
        .take(RECENT)
        .enumerate()
        .map(|(index, row)| {
            let look = RowLook {
                prefix: "recent",
                selected: false,
                pulse: false,
                flight: on_top,
            };
            let item = session_row(t, s.locale, row, look, send);
            let slot = col()
                .key(format!("slot-{index}"))
                .w_full()
                .child(motion::still(item));
            motion::staggered(t, slot, index)
        })
        .collect();
    if rows.is_empty() {
        return None;
    }
    Some(
        col()
            .key("recent")
            .w_full()
            .child(
                grouped::section_label(t, RECENTS_HEADING_KEY, W::Recent.text(s.locale))
                    .pt(t.layout.space.xs)
                    .pb(t.layout.space.xxs),
            )
            .children(rows),
    )
}

// Why: the empty conversation: the brand mark, which arrives from the
// launch page, over the greeting. Alone on the page it stands in the
// middle with room around it; over the lists it is their heading.
fn hero(c: &Ctx<'_>, s: &PhoneState, alone: bool) -> El {
    let t = c.t;
    let sp = &t.layout.space;
    let greeting = if s.home.greeting.is_empty() {
        W::Hello.text(s.locale).to_owned()
    } else {
        s.home.greeting.clone()
    };
    let mark = motion::connected_mark(t, brand_mark(t, "home-mark", t.icons.lg * 2.0), "home");
    let words = page_title(t, c.size, greeting.clone())
        .key(GREETING_KEY)
        .role("heading")
        .level(2)
        .label(greeting)
        .wrap();
    col()
        .key("home-hero")
        .w_full()
        .items_center()
        .gap(sp.md)
        .py(if alone { sp.xl } else { sp.md })
        .child(mark)
        .child(motion::entrance(
            t,
            col()
                .key("greeting-box")
                .items_center()
                .child(motion::still(words)),
        ))
}

pub(super) fn home(c: &Ctx<'_>, s: &PhoneState) -> El {
    let t = c.t;
    let sp = &t.layout.space;
    let inset = if c.size.is_compact() { sp.md } else { sp.xl };
    let listed: Vec<El> = needs_you(c, s).into_iter().chain(recents(c, s)).collect();
    // Why: what to ask first, under the greeting, where chat can start.
    let ideas = suggestions(t, &s.conversation, c.size, send).filter(|_| s.admitted.chat);
    let content = if listed.is_empty() {
        col()
            .key("home-body")
            .w_full()
            .h_full()
            .px(inset)
            .justify_center()
            .child(hero(c, s, true))
            .children(ideas)
    } else {
        let body = col()
            .key("home-body")
            .w_full()
            .px(inset)
            .pt(sp.sm)
            .pb(sp.lg)
            .gap(sp.md)
            .child(hero(c, s, false))
            .children(listed)
            .children(ideas);
        super::scrolled_under(
            ScrollArea::new("home-scroll")
                .label(W::NewChat.text(s.locale))
                .child(body)
                .build(t),
            s,
        )
    };
    col()
        .key("home")
        .w_full()
        .h_full()
        .fill(t.phone.canvas)
        .child(
            col()
                .key("home-box")
                .w_full()
                .grow(1.0)
                .min_h(sp.none)
                .child(content),
        )
        .child(composer(c, s, true))
}
