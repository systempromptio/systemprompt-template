//! The header's page layers as the live window fills them. The centre
//! layer is Settings' sections while Settings is the route at Regular and
//! Wide; Compact keeps them in the page. The pane layer, while the working
//! pane is open, is a tab for each destination the instance admits (the
//! inbox carrying its unread count) and Details for the open session, the
//! current subject's tab selected, led by Back and Forward and trailed by
//! "Ask about this" and Close. A tab's press comes back as a key that
//! [`select`] resolves through the paths the settings nav and the sidebar's
//! destinations already take.

use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::Icon;
use systemprompt_ui_views::components::theme::rune_kit::{glyphs, shell};
use systemprompt_ui_views::frame::work::{
    DestinationView, PANE_DESTINATIONS, WorkIntent, WorkSubject, ask_control, back_control,
    close_control, forward_control,
};
use systemprompt_ui_views::frame::{
    HeaderLayers, LayerTab, PANE_DETAILS, PANE_LAYER, SETTINGS_LAYER, SizeClass,
};
use systemprompt_ui_views::settings::{SettingsIntent, SettingsSection, layer_tabs};

use super::LiveApp;
use super::destinations::{brain, drive, governance, notifications, unread_count};
use super::settings::{OFFERS, apply};
use super::work::{self, destination_of, id_of, open_destination, strings, view_of};

fn admits(app: &LiveApp, view: DestinationView) -> bool {
    match view {
        DestinationView::Inbox => notifications::admitted(app),
        DestinationView::Drive => drive::admitted(app),
        DestinationView::Brain => brain::admitted(app),
        DestinationView::Governance => governance::admitted(app),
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
    }
}

#[must_use]
pub fn centre(app: &LiveApp, _t: &Tokens, size: SizeClass) -> Option<HeaderLayers> {
    if size.is_compact() || !app.settings_open() {
        return None;
    }
    Some(HeaderLayers {
        tabs: layer_tabs(app.settings.section, &OFFERS, size),
        lead: Vec::new(),
        trail: Vec::new(),
    })
}

fn pane_tabs(app: &LiveApp) -> Vec<LayerTab> {
    let current = app.work.pane.current();
    let shown = current.and_then(destination_of);
    let details = matches!(current, Some(WorkSubject::SessionDetails { .. }));
    let unread = unread_count(app);
    let mut tabs: Vec<LayerTab> = admitted_views(app)
        .into_iter()
        .map(|view| {
            let badge = (view == DestinationView::Inbox && unread > 0).then_some(unread);
            LayerTab::new(format!("{PANE_LAYER}{}", id_of(view)), view.name())
                .glyph(glyph(view))
                .selected(shown == Some(view))
                .badge(badge)
        })
        .collect();
    if details || app.current().is_some() {
        tabs.push(
            LayerTab::new(PANE_DETAILS, strings::DETAILS)
                .glyph(&shell::INSPECTOR)
                .selected(details),
        );
    }
    tabs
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
        tabs: pane_tabs(app),
        lead: vec![
            back_control(t, held, size, send),
            forward_control(t, held, size, send),
        ],
        trail,
    })
}

// Why: a Settings tab is the settings nav's own press; a pane tab is the
// sidebar's destination press, and Details the session's details.
pub fn select(app: &mut LiveApp, key: &str) {
    if let Some(id) = key.strip_prefix(SETTINGS_LAYER) {
        if let Some(section) = SettingsSection::ALL.into_iter().find(|s| s.id() == id) {
            apply(app, SettingsIntent::OpenSection(section));
        }
        return;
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
        open_destination(app, view);
    }
}
