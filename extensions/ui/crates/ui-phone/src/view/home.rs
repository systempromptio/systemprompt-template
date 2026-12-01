//! Home: the page title greeting at the top, a card of what needs you
//! (only destinations with something waiting), the recent sessions as
//! avatar rows, and the composer docked at the foot, whose first send
//! starts a conversation and moves to it.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::scroll::ScrollArea;
use systemprompt_ui_components::theme::rune::{El, Haptic, col, text};

use super::Ctx;
use super::chat::composer;
use super::nav::{glyph, glyph_box, session_row, sessions};
use crate::state::PhoneState;

// Why: How many recent sessions home lists; the drawer holds the rest.
const RECENT: usize = 5;

fn needs_you(c: &Ctx<'_>, s: &PhoneState) -> Option<El> {
    let rows: Vec<El> = s
        .home
        .suggestions
        .iter()
        .filter(|suggestion| suggestion.count > 0)
        .map(|suggestion| {
            let destination = suggestion.destination;
            let count = suggestion.count;
            GroupedRow::new(
                format!("suggest-{}", destination.key()),
                suggestion.label.clone(),
            )
            .leading(glyph_box(c, glyph(destination)))
            .meta(count.to_string())
            .chevron()
            .label(format!("{}, {count} waiting", suggestion.label))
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
    Some(
        GroupedCard::new(
            "needs-you",
            grouped::inset(c.t, Some(Avatar::default_side(c.t))),
        )
        .rows(rows)
        .fill(c.t.phone.raised)
        .build(c.t),
    )
}

pub fn home(c: &Ctx<'_>, s: &PhoneState) -> El {
    let t = c.t;
    let sp = &t.layout.space;
    let greeting = if s.home.greeting.is_empty() {
        "Hello".to_owned()
    } else {
        s.home.greeting.clone()
    };
    let mut body = col()
        .key("home-body")
        .w_full()
        .px(if c.size.is_compact() { sp.md } else { sp.xl })
        .pt(sp.sm)
        .pb(sp.lg)
        .gap(sp.md)
        .child(
            text(greeting.clone())
                .key("greeting")
                .role("heading")
                .level(2)
                .label(greeting)
                .font(t.headings.heading)
                .color(t.phone.text_strong)
                .wrap(),
        );
    if let Some(card) = needs_you(c, s) {
        body = body.child(card);
    }
    let recent: Vec<El> = sessions(s)
        .into_iter()
        .take(RECENT)
        .map(|row| session_row(c, s, ("recent", true), row, false))
        .collect();
    if !recent.is_empty() {
        body = body
            .child(grouped::section_label(t, "recent-heading", "Recent").pt(sp.xs))
            .child(col().key("recent").w_full().children(recent));
    }
    let mut column = col()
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
                .child(super::scrolled_under(
                    ScrollArea::new("home-scroll")
                        .label("Home")
                        .child(body)
                        .build(t),
                    s,
                )),
        );
    if s.admitted.chat && !s.chat.agents.is_empty() {
        column = column.child(composer(c, s, true));
    } else if s.admitted.chat {
        column = column.child(
            text("No agent is available to talk to yet.")
                .key("no-agents")
                .font(t.kit.ty.ui)
                .color(t.phone.text_tertiary)
                .px(sp.md)
                .pb(c.insets.lift() + sp.md),
        );
    }
    column
}
