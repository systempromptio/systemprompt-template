//! The joined document drawn: the session's notice and who else is here
//! over the editor kit's body, the others' carets and selections drawn by
//! the kit in the one real paragraph each is in, all inside the editor's
//! chrome.

use systemprompt_drive::collab::session::{CollabMode, CollabStatus};
use systemprompt_identifiers::DocumentId;
use systemprompt_ui_views::components::anchored_popover::{Access, AnchoredState};
use systemprompt_ui_views::components::editor::{
    BlockEditor, BlockKey, EditorLens, PeerMark, editor_view_margin,
};
use systemprompt_ui_views::components::margin_mark::MarginMark;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, TextEdit, col, row};
use systemprompt_ui_views::drive::workspace::DocEditing;
use systemprompt_ui_views::editor::collab::{
    CollabFace, CollabPeer, collab_notice, presence_faces,
};
use systemprompt_ui_views::editor::{
    EditorChrome, EditorHost, EditorParts, ReadReason, doc_mode_bar, editor_chrome, joining_chip,
    read_reason_words, save_chip,
};
use systemprompt_ui_views::frame::SizeClass;

use super::super::super::LiveApp;
use super::follow::{can_edit, is_text, join_as};
use super::intents::{collab_intent, editor_intent, mode_intent};
use super::live::LiveEdit;

const fn read(app: &LiveApp) -> &BlockEditor {
    &app.drive.ui.edit.editor
}

const fn write(app: &mut LiveApp) -> &mut BlockEditor {
    &mut app.drive.ui.edit.editor
}

const fn chrome(app: &mut LiveApp) -> &mut EditorChrome {
    &mut app.drive.ui.edit.chrome
}

const fn link(app: &mut LiveApp) -> &mut AnchoredState {
    &mut app.drive.ui.edit.link
}

const fn address(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.drive.ui.edit.address
}

const LENS: EditorLens<LiveApp> = EditorLens { read, write };
const HOST: EditorHost<LiveApp> = EditorHost {
    chrome,
    link: Access {
        state: link,
        edit: address,
    },
    send: editor_intent,
    mode: mode_intent,
};

fn face(peer: &CollabPeer) -> CollabFace {
    CollabFace {
        row: peer.key.row(),
        user: peer.key.user.clone(),
        name: peer.state.name.clone(),
        mode: peer.state.mode,
        assistant: peer.is_agent(),
        place: None,
    }
}

// Why: the others' carets and selections, by block, for the kit to draw
// over the one real paragraph each is in.
fn peers(app: &LiveApp, live: &LiveEdit) -> Vec<PeerMark> {
    let Some(source) = live.source.as_ref() else {
        return Vec::new();
    };
    let peers = live.roster.visible(live.clock());
    if peers.is_empty() {
        return Vec::new();
    }
    let mut all = Vec::new();
    for block in app.drive.ui.edit.editor.doc().blocks() {
        all.extend(
            source
                .marks_in(block, &peers)
                .into_iter()
                .map(|mark| PeerMark {
                    block: block.key,
                    cell: 0,
                    caret: mark.caret,
                    selection: mark.selection.clone(),
                    tint: mark.tint_id().to_owned(),
                    name: mark.name,
                }),
        );
    }
    all
}

type Marks = Vec<(usize, MarginMark<LiveApp>)>;

// Why: the workspace's marks name blocks by their place; the kit's margin
// names them by key.
fn keyed(app: &LiveApp, marks: Marks) -> Vec<(BlockKey, MarginMark<LiveApp>)> {
    let blocks = app.drive.ui.edit.editor.doc().blocks();
    marks
        .into_iter()
        .filter_map(|(i, mark)| Some((blocks.get(i)?.key, mark)))
        .collect()
}

fn body(
    app: &LiveApp,
    t: &'static Tokens,
    (size, width): (SizeClass, f32),
    (marks, layer): (Marks, &mut Vec<El>),
) -> Option<El> {
    let edit = &app.drive.ui.edit;
    let live = edit.live.as_ref()?;
    live.source.as_ref()?;
    let locale = app.locale;
    let faces: Vec<CollabFace> = live
        .roster
        .visible(live.clock())
        .into_iter()
        .map(face)
        .collect();
    let mut head = row()
        .key("doc-edit-head")
        .w_full()
        .gap(t.layout.space.xs)
        .center_y();
    // Why: where the edits stand is the workspace bar's chip; the line here
    // says only what the chip does not (connecting, offline, refused).
    let notice = live.session.status();
    if !matches!(
        notice,
        CollabStatus::Saved | CollabStatus::Saving | CollabStatus::Unsaved
    ) {
        head = head.child(collab_notice(t, locale, notice, (size, collab_intent)));
    }
    if let Some(faces) = presence_faces(t, locale, &faces, size) {
        head = head.child(faces);
    }
    let inner = col()
        .key("doc-edit-body")
        .w_full()
        .h_full()
        .min_h(t.layout.space.none)
        .gap(t.layout.space.xs)
        .child(head)
        .child(editor_view_margin(
            t,
            &edit.editor,
            (LENS, peers(app, live)),
            keyed(app, marks),
        ));
    let parts = EditorParts {
        bubble: &edit.bubble,
        link: &edit.link,
        address: &edit.address,
        size,
        width,
        mode: Some((can_edit(app, &live.id), live.wanted == CollabMode::Edit)),
    };
    Some(editor_chrome(t, &edit.chrome, parts, HOST, (inner, layer)))
}

// Why: every reader of a text document holds a session; while it joins
// the bar says so and the last read body stays drawn, and once it holds a
// replica the editor is the body, read only below edit access, laid out in
// the width of the pane that holds it, with the comment marks in its margin.
#[must_use]
pub fn editing_in(
    app: &LiveApp,
    t: &'static Tokens,
    (id, size, width): (&DocumentId, SizeClass, f32),
    (marks, layer): (Marks, &mut Vec<El>),
) -> Option<DocEditing<LiveApp>> {
    if !is_text(app, id) {
        return None;
    }
    let live = app.drive.ui.edit.live.as_ref().filter(|l| &l.id == id);
    let joined = live.is_some_and(|l| l.source.is_some());
    let status = match live {
        Some(_) if joined => Some(save_chip(t, &app.drive.ui.edit.chrome, size)),
        Some(_) => Some(joining_chip(t, app.locale, size)),
        None => None,
    };
    Some(DocEditing {
        can_edit: can_edit(app, id),
        editing: live.is_some_and(|l| l.wanted == CollabMode::Edit),
        send: mode_intent,
        editor: joined
            .then(|| body(app, t, (size, width), (marks, layer)))
            .flatten(),
        status,
    })
}

// Why: a sheet or a deck draws its own toolbar and has no read mode of its
// own, so a switch over it chose nothing; below edit access the row says
// why the desk only reads, and with it there is no row at all.
#[must_use]
pub fn framed_desk(app: &LiveApp, t: &Tokens, at: (&DocumentId, SizeClass), body: El) -> El {
    let frame = col()
        .key("workspace-framed")
        .w_full()
        .grow(1.0)
        .min_h(t.layout.space.none);
    if can_edit(app, at.0) {
        return frame.child(body);
    }
    frame.child(mode_bar(app, t, at)).child(body)
}

fn mode_bar(app: &LiveApp, t: &Tokens, (id, size): (&DocumentId, SizeClass)) -> El {
    let may = can_edit(app, id);
    let why = (!may).then(|| {
        let reason = if join_as(app, id) == CollabMode::Comment {
            ReadReason::CommentOnly
        } else {
            ReadReason::ViewOnly
        };
        read_reason_words(app.locale, reason)
    });
    doc_mode_bar(t, (app.locale, size), ((may, may), why), mode_intent)
}
