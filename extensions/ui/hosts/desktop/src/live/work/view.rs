//! The working pane as the shell draws it:
//!
//! the body for the subject shown (a destination's list, a document's preview
//! under its proposed changes, an artifact, a change's diff, the session's
//! details, a fact, a decision or a notice), built from what the window holds
//! by the views the destinations already draw (a decision and a notice as their
//! destination's own views over that one item);
//!
//! the pane's frame around it, offering the admitted destinations while empty,
//! which Escape sends back and then closes; the subject chip over the composer;
//! and the fit of the window's width.

use chrono::Utc;
use systemprompt_ui_views::artifact::{ArtifactHost, FormDraft, artifact};
use systemprompt_ui_views::brain::{BrainHost, brain_page, fact_detail};
use systemprompt_ui_views::components::empty_state::EmptyState;
use systemprompt_ui_views::components::graph::GraphState;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, Key, KeyEvent, TextEdit, col};
use systemprompt_ui_views::frame::work::{
    DestinationView, Fit, Place, WorkSubject, fit, subject_chip, work_pane_offering,
};
use systemprompt_ui_views::frame::{SizeClass, details_panel_with};
use systemprompt_ui_views::governance::{GovernanceHost, detail, governance_centre, narrow};
use systemprompt_ui_views::notifications::{inbox, inbox_in, opening};
use systemprompt_ui_views::transcript::RowRef;

use super::super::destinations::notice_rows::inbox_model;
use super::super::destinations::{brain, governance, notifications};
use super::super::drive::ui as drive_ui;
use super::super::members::view as members_view;
use super::super::{LiveApp, intents as live_intents};
use super::{forms, intents, strings};

const fn brain_search(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.brain.search
}

const fn brain_graph(app: &mut LiveApp) -> &mut GraphState {
    &mut app.brain.graph
}

const BRAIN_HOST: BrainHost<LiveApp> = BrainHost {
    search: brain_search,
    graph: brain_graph,
    send: brain::intent,
};

// Why: the form the pane shows borrows the draft of the artifact shown.
fn draft(app: &mut LiveApp) -> &mut FormDraft {
    let id = match app.work.pane.current() {
        Some(WorkSubject::Artifact { id, .. }) => id.clone(),
        _ => String::new(),
    };
    app.work.draft_mut(&id)
}

const ARTIFACT_HOST: ArtifactHost<LiveApp> = ArtifactHost {
    draft,
    send: forms::artifact,
};

fn nothing(t: &Tokens, key: &'static str, words: &'static str) -> El {
    EmptyState::new(key, words).build(t)
}

// Why: the Brain where it is drawn: cards or the graph in the centre, the
// list in the pane, and there the open fact in place of the list.
fn brain_body(
    app: &LiveApp,
    t: &'static Tokens,
    size: SizeClass,
    (fact, place): (bool, Place),
) -> El {
    let mut model = app.brain.model(brain::admitted(app), Utc::now());
    model.locale = app.locale;
    model.place = place;
    if let Some(open) = model.open.as_mut() {
        open.locale = app.locale;
    }
    model.open.as_ref().filter(|_| fact).map_or_else(
        || brain_page(t, &model, &app.brain.search, BRAIN_HOST, size),
        |open| fact_detail(t, open, size, brain::intent),
    )
}

const fn governance_search(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.governance.section.search
}

const GOVERNANCE_HOST: GovernanceHost<LiveApp> = GovernanceHost {
    search: governance_search,
    send: governance::intent,
};

fn governance_body(app: &LiveApp, t: &'static Tokens, size: SizeClass, place: Place) -> El {
    let mut model = app.governance.model(
        governance::admission(app),
        governance::line(app),
        Utc::now(),
    );
    if place == Place::Centre {
        let own = app.current().map(|session| RowRef(session.to_string()));
        narrow(&app.governance.section, own.as_ref(), &mut model);
    }
    // Why: a group is named by its session's title, as the sidebar names it.
    for d in &mut model.decisions {
        d.group = d
            .group
            .as_deref()
            .and_then(|id| systemprompt_engine::store::SessionId::parse(id).ok())
            .and_then(|id| app.sessions.get(&id).map(|s| s.title.clone()));
    }
    match place {
        Place::Centre => governance_centre(
            t,
            &model,
            &app.governance.section.search,
            GOVERNANCE_HOST,
            size,
        ),
        Place::Pane => detail(t, &model, size, governance::intent),
    }
}

// Why: the governance detail held to one decision and the rule that took it.
fn decision_body(app: &LiveApp, t: &'static Tokens, id: &str, size: SizeClass) -> El {
    let mut model = app.governance.model(
        governance::admission(app),
        governance::line(app),
        Utc::now(),
    );
    model.decisions.retain(|d| d.id.0 == id);
    let rules: Vec<_> = model.decisions.iter().map(|d| d.rule.clone()).collect();
    model.applied.retain(|a| rules.contains(&a.rule));
    detail(t, &model, size, governance::intent)
}

// Why: the inbox held to one notice, with where opening it stands under it.
fn notice_body(app: &LiveApp, t: &'static Tokens, id: &str, size: SizeClass) -> El {
    let mut model = inbox_model(app);
    model.notices.retain(|n| n.id.0 == id);
    model.more = false;
    let opened = app
        .notifications
        .opening
        .as_ref()
        .is_some_and(|opened| opened.row.0 == id);
    let state = model.opening.take().filter(|_| opened);
    col()
        .key("work-notice")
        .w_full()
        .gap(t.layout.space.sm)
        .child(inbox(t, &model, size, notifications::intent))
        .children(state.map(|state| opening(t, &state, size, notifications::intent)))
}

// Why: in the centre the list stays while the pane shows the notice opened
// from it and where opening it stands.
fn notices_body(app: &LiveApp, t: &'static Tokens, size: SizeClass, place: Place) -> El {
    let model = inbox_model(app);
    let beside = place == Place::Centre
        && app.work.side.open
        && matches!(app.work.pane.current(), Some(WorkSubject::Notice { .. }));
    model.opening.as_ref().filter(|_| !beside).map_or_else(
        || inbox_in(t, &model, (place, size), notifications::intent),
        |state| opening(t, state, size, notifications::intent),
    )
}

fn artifact_body(
    app: &LiveApp,
    t: &'static Tokens,
    id: &str,
    size: SizeClass,
    layer: &mut Vec<El>,
) -> El {
    let Some(view) = app.work.artifacts.get(id) else {
        return nothing(t, "work-artifact-missing", strings::ARTIFACT_MISSING);
    };
    let empty = FormDraft::default();
    let held = app.work.drafts.get(id).map_or(&empty, |d| &d.draft);
    artifact(t, (view, held), layer, ARTIFACT_HOST, size)
}

fn details_body(app: &LiveApp, t: &'static Tokens, size: SizeClass) -> El {
    let changes = app.changed_files();
    app.detail_facts().map_or_else(
        || nothing(t, "work-details-none", strings::NO_SESSION),
        |facts| details_panel_with(t, &facts, changes.as_deref(), size, live_intents::frame),
    )
}

// Why: a section's own view as the centre draws it: the same page the pane
// lists, at the centre's size, filling the centre and anchored to its leading
// edge. Each page owns its heading, gutter and measure, so the host adds no
// spacers around it and no second title over it.
#[must_use]
pub fn section_body(
    t: &'static Tokens,
    app: &LiveApp,
    size: SizeClass,
    view: DestinationView,
) -> El {
    let page = match view {
        DestinationView::Drive => {
            let mut layer = Vec::new();
            let document = drive_ui::document_centre(app, t, size, &mut layer);
            let page = document.unwrap_or_else(|| drive_ui::drive_list(app, t, size, &mut layer));
            col().w_full().h_full().child(page).children(layer)
        },
        DestinationView::Brain => brain_body(app, t, size, (false, Place::Centre)),
        DestinationView::Governance => governance_body(app, t, size, Place::Centre),
        DestinationView::Inbox => notices_body(app, t, size, Place::Centre),
        DestinationView::Messages => members_view::messages_body(app, t, size, Place::Centre),
        DestinationView::Members => members_view::members_body(app, t, size, Place::Centre),
    };
    let section = col()
        .key("section-page")
        .role("region")
        .label(view.name_in(app.locale))
        .w_full()
        .h_full()
        .min_h(t.layout.space.none)
        .child(page);
    systemprompt_ui_views::components::surface::content(t, section)
}

// Why: the body for the subject the pane shows; an empty pane draws its own
// line, so no subject draws nothing.
#[must_use]
pub fn pane_body(t: &'static Tokens, app: &LiveApp, size: SizeClass, layer: &mut Vec<El>) -> El {
    let Some(subject) = app.work.pane.current() else {
        return col();
    };
    match subject {
        WorkSubject::Destination(DestinationView::Drive) => {
            drive_ui::drive_list(app, t, size, layer)
        },
        WorkSubject::Destination(DestinationView::Brain) => {
            brain_body(app, t, size, (false, Place::Pane))
        },
        WorkSubject::Fact { .. } => brain_body(app, t, size, (true, Place::Pane)),
        WorkSubject::Destination(DestinationView::Governance) => {
            governance_body(app, t, size, Place::Pane)
        },
        WorkSubject::Decision { id, .. } => decision_body(app, t, id, size),
        WorkSubject::Destination(DestinationView::Inbox) => notices_body(app, t, size, Place::Pane),
        WorkSubject::Destination(DestinationView::Messages) => {
            members_view::messages_body(app, t, size, Place::Pane)
        },
        WorkSubject::Destination(DestinationView::Members) => {
            members_view::members_body(app, t, size, Place::Pane)
        },
        WorkSubject::Notice { id, .. } => notice_body(app, t, id, size),
        WorkSubject::Document { id, .. } => drive_ui::document_body(app, t, (id, size), layer),
        WorkSubject::DocumentSide { id, .. } => drive_ui::document_side(app, t, (id, size)),
        WorkSubject::Artifact { id, .. } => artifact_body(app, t, id, size, layer),
        WorkSubject::Change { .. } => super::super::edits::view::page(app, t, size)
            .unwrap_or_else(|| nothing(t, "work-change-none", strings::NO_CHANGE)),
        WorkSubject::SessionDetails { .. } => details_body(app, t, size),
        WorkSubject::Conversation { .. } => members_view::messages_body(app, t, size, Place::Pane),
    }
}

// Why: the pane with its chrome, ready for the frame's right-hand column
// or the compact pushed page. Escape that nothing inside took goes back
// through the pane's history, then closes it.
#[must_use]
pub fn pane(t: &'static Tokens, app: &LiveApp, size: SizeClass, layer: &mut Vec<El>) -> El {
    let body = pane_body(t, app, size, layer);
    let offered = super::super::layers::admitted_views(app);
    col()
        .key("work-pane-keys")
        .w_full()
        .h_full()
        .child(work_pane_offering(
            t,
            &app.work.pane,
            body,
            &offered,
            (size, intents::work),
        ))
        .on_key(|s: &mut LiveApp, ev: &KeyEvent, _| {
            if matches!(ev.key, Key::Escape) && !s.work.pane.is_empty() {
                super::leave(s);
                return true;
            }
            false
        })
}

// Why: the line over the composer naming the bound subject; none once the
// person cleared the binding.
#[must_use]
pub fn chip(t: &Tokens, app: &LiveApp, size: SizeClass) -> Option<El> {
    if app.work.cleared {
        return None;
    }
    subject_chip(t, &app.work.pane, size, intents::work)
}

#[must_use]
pub fn fitted(app: &LiveApp, window_width: f32) -> Fit {
    fit(
        window_width,
        app.work.sidebar,
        app.work.side,
        app.work.last_opened,
    )
}
