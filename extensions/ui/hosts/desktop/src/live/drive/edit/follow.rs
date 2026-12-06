//! What runs after every handler: the session follows the open document
//! (every reader of a text document joins, in the mode their access gives
//! or in view mode when they chose Read; left when it closes), the editor's
//! edits leave as updates, and the caret is posted to the others at the
//! throttle's pace.

use std::time::Duration;

use systemprompt_identifiers::{DocumentId, UserId};
use systemprompt_models::documents::{AccessLevel, AwarenessCursor};
use systemprompt_ui_views::components::editor::{EditOp, SourceChange};
use systemprompt_ui_views::editor::collab::{CollabEvent, CollabMode};

use super::super::super::{Effect, LiveApp};
use super::apply::feed;
use super::live::{LiveEdit, Unsent};
use super::{EditEffect, chrome, menus};

// Why: the formats the live rich-text model holds; sheets, decks, HTML
// pages, PDFs and images have editors of their own or none.
const TEXT_FORMATS: [&str; 5] = ["markdown", "md", "text", "txt", "docx"];

fn format_of(app: &LiveApp, id: &DocumentId) -> Option<(String, String)> {
    let actions = &app.drive.actions;
    if let Some(open) = actions.open.as_ref().filter(|d| &d.document.id == id) {
        return Some((
            open.document.format.clone(),
            open.document.mime_type.clone(),
        ));
    }
    actions
        .items
        .iter()
        .find(|i| &i.id == id)
        .map(|i| (i.format.clone(), i.mime_type.clone()))
}

#[must_use]
pub(crate) fn is_text(app: &LiveApp, id: &DocumentId) -> bool {
    format_of(app, id).is_some_and(|(format, mime)| {
        TEXT_FORMATS.contains(&format.as_str())
            || matches!(mime.as_str(), "text/markdown" | "text/plain")
    })
}

#[must_use]
pub(crate) fn can_edit(app: &LiveApp, id: &DocumentId) -> bool {
    app.drive
        .actions
        .abilities(id)
        .level
        .is_some_and(|l| l >= AccessLevel::Edit)
}

// Why: the mode a reader joins in: edit for someone who may edit and has
// not chosen Read, comment for a commenter, view for everyone else.
#[must_use]
pub(crate) fn join_as(app: &LiveApp, id: &DocumentId) -> CollabMode {
    let chosen_read = app.drive.ui.edit.reading.as_ref() == Some(id);
    match app.drive.actions.abilities(id).level {
        Some(l) if l >= AccessLevel::Edit && !chosen_read => CollabMode::Edit,
        Some(l) if l >= AccessLevel::Comment && l < AccessLevel::Edit => CollabMode::Comment,
        _ => CollabMode::View,
    }
}

fn wanted(app: &LiveApp) -> Option<(DocumentId, CollabMode)> {
    let id = app.drive.open.as_ref().map(|o| o.id.clone())?;
    is_text(app, &id).then(|| {
        let mode = join_as(app, &id);
        (id, mode)
    })
}

// Why: awareness names a person by the id the instance stamps, which the
// account's row does not hold (its user is the email or the name); the
// Drive learns the id from a document or a folder this person owns. Under
// the row's word a person's own place came back as someone else's.
pub(super) fn me(app: &LiveApp) -> UserId {
    if let Some(id) = &app.drive.actions.me {
        return id.clone();
    }
    let user = app
        .accounts
        .active_account()
        .and_then(|a| a.user.clone())
        .unwrap_or_default();
    UserId::new(user)
}

// Why: leaving closes the live channel and tells core, which saves what
// the session holds as a revision.
pub(super) fn leave(app: &mut LiveApp) {
    let edit = &mut app.drive.ui.edit;
    if let Some(live) = edit.live.as_ref() {
        if live.sent {
            edit.leaving = Some(live.id.clone());
        }
        feed(app, CollabEvent::Leave);
    }
    app.drive.ui.edit.live = None;
}

fn begin(app: &mut LiveApp, (id, mode): (DocumentId, CollabMode)) {
    app.drive.ui.edit.generations += 1;
    let generation = app.drive.ui.edit.generations;
    let live = LiveEdit::new(id, me(app), mode, generation);
    app.drive.ui.edit.live = Some(live);
    app.drive.ui.edit.editor.locale = app.locale;
    feed(app, CollabEvent::Start);
}

pub(super) fn follow(app: &mut LiveApp) {
    let wanted = wanted(app);
    let held = app
        .drive
        .ui
        .edit
        .live
        .as_ref()
        .map(|l| (l.id.clone(), l.wanted));
    if wanted == held {
        return;
    }
    leave(app);
    if let Some(at) = wanted {
        begin(app, at);
    }
}

pub(super) fn local(app: &mut LiveApp) {
    let edit = &mut app.drive.ui.edit;
    let Some(source) = edit.live.as_mut().and_then(|l| l.source.as_mut()) else {
        return;
    };
    let ops = edit.editor.take_ops();
    if ops.is_empty() {
        return;
    }
    // Why: an edit the replica refused would leave the editor showing what
    // no one else will see; the editor goes back to what the replica holds.
    if let Err(error) = source.apply(&ops) {
        tracing::warn!(%error, "an edit did not reach the live replica; showing the replica");
        edit.editor.refresh(&*source, &SourceChange::Structure);
    }
    sent(app, ops);
}

// Why: what the replica took since the last update leaves as one, held
// with the edits that made it so a rejoin can make them again.
pub(super) fn sent(app: &mut LiveApp, ops: Vec<EditOp>) {
    let Some(live) = app.drive.ui.edit.live.as_mut() else {
        return;
    };
    let Some(source) = live.source.as_mut() else {
        return;
    };
    match source.take_update() {
        Ok(Some(update)) => {
            live.unsent.push_back(Unsent {
                update: update.clone(),
                ops,
            });
            live.sent = true;
            feed(app, CollabEvent::Local(update));
        },
        Ok(None) => {},
        Err(error) => tracing::warn!(%error, "the live replica gave no update"),
    }
}

fn post_caret(app: &mut LiveApp) {
    let edit = &app.drive.ui.edit;
    let Some(live) = edit.live.as_ref() else {
        return;
    };
    let (Some(source), Some(session)) = (live.source.as_ref(), live.session.session()) else {
        return;
    };
    let doc = edit.editor.doc();
    let (caret, anchor) = (doc.caret(), doc.anchor());
    let Some(block) = doc.blocks().get(caret.block) else {
        return;
    };
    let Some((node, head)) = source.cursor(block.key, caret.cell, caret.offset) else {
        return;
    };
    let tail = if anchor.block == caret.block && anchor.cell == caret.cell {
        source
            .cursor(block.key, caret.cell, anchor.offset)
            .map(|(_, t)| t)
    } else {
        None
    };
    let cursor = AwarenessCursor {
        block: node,
        anchor: tail.unwrap_or_else(|| head.clone()),
        head,
    };
    let effect = EditEffect::Cursor {
        id: live.id.clone(),
        session: session.clone(),
        cursor,
    };
    app.push(Effect::DriveEdit(effect));
}

// Why: a moved caret posts at once when the last post is old enough, and
// once more after the trailing wait so the last place reaches the others.
fn caret(app: &mut LiveApp) {
    let Some(live) = app.drive.ui.edit.live.as_mut() else {
        return;
    };
    let now_at = Some(app.drive.ui.edit.editor.doc().caret());
    if live.caret == now_at {
        return;
    }
    if live.session.session().is_none() && live.wanted == CollabMode::Edit {
        live.caret = now_at;
        live.caret_held = true;
        return;
    }
    if !live.session.editable() {
        return;
    }
    live.caret = now_at;
    let now = live.now();
    let (post, wake) = live.throttle.moved(now);
    let id = live.id.clone();
    let generation = live.generation;
    app.push(Effect::DriveEdit(EditEffect::Wake {
        id,
        at: wake,
        after: Duration::from_millis(wake.saturating_sub(now)),
        probe: false,
        generation,
    }));
    if post {
        post_caret(app);
    }
}

// Why: the place the caret was moved to while joining goes once the join
// is taken, read as it is now so only the latest reaches the others.
pub(super) fn caret_joined(app: &mut LiveApp) {
    let edit = &mut app.drive.ui.edit;
    let at = edit.editor.doc().caret();
    let Some(live) = edit.live.as_mut() else {
        return;
    };
    if !std::mem::take(&mut live.caret_held) || !live.session.editable() {
        return;
    }
    live.caret = Some(at);
    post_caret(app);
}

pub(super) fn caret_due(app: &mut LiveApp) {
    let Some(live) = app.drive.ui.edit.live.as_mut() else {
        return;
    };
    let now = live.now();
    if live.throttle.due(now) {
        post_caret(app);
    }
}

// Why: run after every handler and every arrival (`runner::settle`), so an
// edit leaves without waiting for the next input.
pub fn flush(app: &mut LiveApp) {
    follow(app);
    local(app);
    menus::follow_menus(app);
    caret(app);
    let locale = app.locale;
    chrome::fill(&mut app.drive.ui.edit, locale);
}
