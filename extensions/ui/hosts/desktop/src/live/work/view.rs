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

use chrono::{Local, Utc};
use systemprompt_ui_views::artifact::{ArtifactHost, FormDraft, artifact};
use systemprompt_ui_views::brain::{BrainHost, brain_page, fact_detail};
use systemprompt_ui_views::components::empty_state::EmptyState;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, Key, KeyEvent, TextEdit, col};
use systemprompt_ui_views::drive::{
    DriveHost, DrivePage, ReplyBox, drive_page, drive_preview_replying, proposals,
};
use systemprompt_ui_views::frame::work::{
    DestinationView, Fit, WorkSubject, fit, subject_chip, work_pane_offering,
};
use systemprompt_ui_views::frame::{SizeClass, details_panel_with};
use systemprompt_ui_views::governance::detail;
use systemprompt_ui_views::notifications::{inbox, opening};

use super::super::destinations::{brain, drive, governance, notifications};
use super::super::{LiveApp, intents as live_intents};
use super::{forms, intents, strings};

const fn drive_read(app: &LiveApp) -> &DrivePage {
    &app.drive.page
}

const fn drive_search(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.drive.search
}

const fn reply_text(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.drive.threads.reply
}

const fn brain_search(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.brain.search
}

const DRIVE_HOST: DriveHost<LiveApp> = DriveHost {
    read: drive_read,
    search: drive_search,
    send: drive::intent,
};
const BRAIN_HOST: BrainHost<LiveApp> = BrainHost {
    search: brain_search,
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

fn drive_list(app: &LiveApp, t: &'static Tokens, size: SizeClass) -> El {
    drive_page(t, &app.drive.page, &app.drive.search, DRIVE_HOST, size)
}

fn brain_body(app: &LiveApp, t: &'static Tokens, size: SizeClass, fact: bool) -> El {
    let mut model = app.brain.model(brain::admitted(app), Utc::now());
    model.locale = app.locale;
    if let Some(open) = model.open.as_mut() {
        open.locale = app.locale;
    }
    model.open.as_ref().filter(|_| fact).map_or_else(
        || brain_page(t, &model, &app.brain.search, BRAIN_HOST, size),
        |open| fact_detail(t, open, size, brain::intent),
    )
}

fn governance_body(app: &LiveApp, t: &'static Tokens, size: SizeClass) -> El {
    let mut model = app.governance.model(
        governance::admission(app),
        governance::line(app),
        Utc::now(),
    );
    // Why: a group is named by its session's title, as the sidebar names it.
    for d in &mut model.decisions {
        d.group = d
            .group
            .as_deref()
            .and_then(|id| systemprompt_engine::store::SessionId::parse(id).ok())
            .and_then(|id| app.sessions.get(&id).map(|s| s.title.clone()));
    }
    detail(t, &model, size, governance::intent)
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
    let mut model = app
        .notices
        .model(&app.sessions, Utc::now(), Local::now().date_naive());
    model.locale = app.locale;
    model.notices.retain(|n| n.id.0 == id);
    model.more = false;
    let opened = app.notices.opening.as_ref().is_some_and(|row| row.0 == id);
    let state = model.opening.take().filter(|_| opened);
    col()
        .key("work-notice")
        .w_full()
        .gap(t.layout.space.sm)
        .child(inbox(t, &model, size, notifications::intent))
        .children(state.map(|state| opening(t, &state, size, notifications::intent)))
}

fn notices_body(app: &LiveApp, t: &'static Tokens, size: SizeClass) -> El {
    let mut model = app
        .notices
        .model(&app.sessions, Utc::now(), Local::now().date_naive());
    model.locale = app.locale;
    model.opening.as_ref().map_or_else(
        || inbox(t, &model, size, notifications::intent),
        |state| opening(t, state, size, notifications::intent),
    )
}

// Why: the preview, with the changes waiting on the document over it.
fn document_body(app: &LiveApp, t: &'static Tokens, id: &str, size: SizeClass) -> El {
    let reply = ReplyBox {
        text: &app.drive.threads.reply,
        edit: reply_text,
    };
    let preview = app.drive.page.preview.as_ref().map_or_else(
        || nothing(t, "work-document-loading", strings::DOCUMENT_LOADING),
        |p| drive_preview_replying(t, p, reply, size, drive::intent),
    );
    let cards = app
        .work
        .proposals
        .get(id)
        .map_or(&[][..], |held| held.cards.as_slice());
    if cards.is_empty() {
        return preview;
    }
    col()
        .key("work-document")
        .w_full()
        .gap(t.layout.space.sm)
        .child(proposals(t, id, cards, (size, app.locale), drive::intent))
        .child(preview)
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

// Why: the body for the subject the pane shows; an empty pane draws its own
// line, so no subject draws nothing.
#[must_use]
pub fn pane_body(t: &'static Tokens, app: &LiveApp, size: SizeClass, layer: &mut Vec<El>) -> El {
    let Some(subject) = app.work.pane.current() else {
        return col();
    };
    match subject {
        WorkSubject::Destination(DestinationView::Drive) => drive_list(app, t, size),
        WorkSubject::Destination(DestinationView::Brain) => brain_body(app, t, size, false),
        WorkSubject::Fact { .. } => brain_body(app, t, size, true),
        WorkSubject::Destination(DestinationView::Governance) => governance_body(app, t, size),
        WorkSubject::Decision { id, .. } => decision_body(app, t, id, size),
        WorkSubject::Destination(DestinationView::Inbox) => notices_body(app, t, size),
        WorkSubject::Notice { id, .. } => notice_body(app, t, id, size),
        WorkSubject::Document { id, .. } => document_body(app, t, id, size),
        WorkSubject::Artifact { id, .. } => artifact_body(app, t, id, size, layer),
        WorkSubject::Change { .. } => super::super::edits::view::page(app, t, size)
            .unwrap_or_else(|| nothing(t, "work-change-none", strings::NO_CHANGE)),
        WorkSubject::SessionDetails { .. } => details_body(app, t, size),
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
