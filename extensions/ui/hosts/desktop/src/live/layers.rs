//! The header's page layer as the live window fills it.
//!
//! Settings keeps its pages in its own sidebar, so the header has no centre
//! layer for it. While a section is in hand the centre layer is its switch:
//! the section's own view, or the conversation about it. The pane layer, while
//! the working pane is open, is a tab for each destination the instance admits
//! (the inbox carrying its unread count) and Details for the open session, the
//! current subject's tab selected, led by Back and Forward and trailed by "Ask
//! about this" and Close. A tab's press comes back as a key that [`select`]
//! resolves: a pane tab moves the pane to that section, and the switch swaps
//! the centre and the pane.

use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::Icon;
use systemprompt_ui_views::components::theme::rune_kit::glyphs;
use systemprompt_ui_views::frame::work::{
    DestinationView, PANE_DESTINATIONS, SectionMode, WorkIntent, WorkSubject, ask_control,
    back_control, close_control, forward_control,
};
use systemprompt_ui_views::frame::{
    HeaderLayers, LayerTab, PANE_DETAILS, PANE_LAYER, SECTION_CHAT, SECTION_NATIVE, SizeClass,
};

use super::destinations::{brain, drive, governance, notifications, unread_count};
use super::work::{self, destination_of, id_of, open_in_pane, strings, view_of};
use super::{LiveApp, Page, members};

fn admits(app: &LiveApp, view: DestinationView) -> bool {
    match view {
        DestinationView::Inbox => notifications::admitted(app),
        DestinationView::Drive => drive::admitted(app),
        DestinationView::Brain => brain::admitted(app),
        DestinationView::Governance => governance::admitted(app),
        DestinationView::Messages | DestinationView::Members => members::admitted(app),
    }
}

// Why: the destinations the pane offers, in its order; one the instance
// does not admit takes no press, so it is left out.
#[must_use]
pub fn admitted_views(app: &LiveApp) -> Vec<DestinationView> {
    PANE_DESTINATIONS
        .into_iter()
        .filter(|view| admits(app, *view))
        .collect()
}

fn glyph(view: DestinationView) -> &'static Icon {
    match view {
        DestinationView::Drive => &glyphs::FOLDER,
        DestinationView::Brain => &glyphs::SPARKLE,
        DestinationView::Governance => &kit_glyphs::SHIELD_CHECK,
        DestinationView::Inbox => &kit_glyphs::INBOX,
        DestinationView::Messages => &kit_glyphs::AGENT,
        DestinationView::Members => &kit_glyphs::PEOPLE,
    }
}

fn pane_tabs(app: &LiveApp) -> Vec<LayerTab> {
    let current = app.work.pane.current();
    let shown = current.and_then(destination_of);
    let details = matches!(current, Some(WorkSubject::SessionDetails { .. }));
    let unread = unread_count(app);
    let mut tabs: Vec<LayerTab> = admitted_views(app)
        .into_iter()
        .map(|view| {
            let badge = match view {
                DestinationView::Inbox => (unread > 0).then_some(unread),
                DestinationView::Messages => {
                    let held = usize::try_from(app.members.messages.unread).unwrap_or(usize::MAX);
                    (held > 0).then_some(held)
                },
                _ => None,
            };
            LayerTab::new(
                format!("{PANE_LAYER}{}", id_of(view)),
                view.name_in(app.locale),
            )
            .glyph(glyph(view))
            .selected(shown == Some(view))
            .badge(badge)
        })
        .collect();
    if details || app.current().is_some() {
        tabs.push(
            LayerTab::new(PANE_DETAILS, strings::DETAILS)
                .glyph(&kit_glyphs::MONITOR)
                .selected(details),
        );
    }
    tabs
}

// Why: the switch at the head of the centre while a section is in hand:
// its own view, named and marked as the sidebar names it, or the
// conversation about it.
#[must_use]
pub fn centre(app: &LiveApp) -> Option<HeaderLayers> {
    let focus = work::focus(app)?;
    let native = focus.mode == SectionMode::Native;
    Some(HeaderLayers {
        tabs: vec![
            LayerTab::new(SECTION_NATIVE, focus.view.name_in(app.locale))
                .glyph(glyph(focus.view))
                .selected(native),
            LayerTab::new(SECTION_CHAT, SectionMode::chat_name_in(app.locale))
                .glyph(&kit_glyphs::AGENT)
                .selected(!native),
        ],
        lead: Vec::new(),
        trail: Vec::new(),
    })
}

#[must_use]
pub fn pane(app: &LiveApp, t: &Tokens, size: SizeClass) -> Option<HeaderLayers> {
    if !app.work.side.open || app.settings_open() {
        return None;
    }
    let send: fn(&mut LiveApp, WorkIntent) = work::work;
    let held = &app.work.pane;
    let mut trail: Vec<_> = ask_control(t, held, send).into_iter().collect();
    trail.push(close_control(t, size, send));
    Some(HeaderLayers {
        // Why: beside a section's own view the pane holds one detail of
        // it, so the tabs that would move the pane to another section are
        // the sidebar's alone.
        tabs: if matches!(app.page, Page::Section(_)) {
            Vec::new()
        } else {
            pane_tabs(app)
        },
        lead: vec![
            back_control(t, held, size, send),
            forward_control(t, held, size, send),
        ],
        trail,
    })
}

// Why: the switch swaps the section's two faces; a pane tab moves the
// pane to its section beside whatever the centre holds; Details is the
// session's details.
pub fn select(app: &mut LiveApp, key: &str) {
    if let Some(focus) = work::focus(app) {
        let mode = match key {
            SECTION_NATIVE => Some(SectionMode::Native),
            SECTION_CHAT => Some(SectionMode::Chat),
            _ => None,
        };
        if let Some(mode) = mode {
            if mode != focus.mode {
                work::show_section(app, focus.view, mode);
            }
            return;
        }
    }
    if key == PANE_DETAILS {
        if let Some(session) = app.current().cloned() {
            work::work(
                app,
                WorkIntent::Open(WorkSubject::SessionDetails { session }),
            );
        }
        return;
    }
    if let Some(view) = key.strip_prefix(PANE_LAYER).and_then(view_of) {
        open_in_pane(app, view);
    }
}
