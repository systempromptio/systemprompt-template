//! The joined document drawn: the session's notice and who else is here
//! over the editor kit's body, the others' carets named and shown where
//! they are, all inside the editor's chrome.

use systemprompt_identifiers::DocumentId;
use systemprompt_ui_views::components::anchored_popover::{Access, AnchoredState};
use systemprompt_ui_views::components::editor::{BlockEditor, EditorLens, editor_view_with};
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, TextEdit, col, row};
use systemprompt_ui_views::components::typography;
use systemprompt_ui_views::drive::workspace::DocEditing;
use systemprompt_ui_views::editor::collab::{
    CollabFace, CollabMark, CollabPeer, caret_tags, collab_notice, presence_faces,
    with_remote_marks,
};
use systemprompt_ui_views::editor::{
    EditorChrome, EditorHost, EditorParts, editor_chrome, save_chip,
};
use systemprompt_ui_views::frame::SizeClass;

use super::super::super::LiveApp;
use super::follow::{can_edit, is_text};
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

// Why: the kit draws its rows itself, so the others' carets are shown on a
// line of their own: the block each is in, with the caret painted on it.
fn carets(app: &LiveApp, t: &Tokens, live: &LiveEdit, size: SizeClass) -> Vec<El> {
    let Some(source) = live.source.as_ref() else {
        return Vec::new();
    };
    let peers = live.roster.visible(live.clock());
    if peers.is_empty() {
        return Vec::new();
    }
    let mut all: Vec<CollabMark> = Vec::new();
    let mut lines = Vec::new();
    for block in app.drive.ui.edit.editor.doc().blocks() {
        let marks = source.marks_in(block, &peers);
        if marks.is_empty() {
            continue;
        }
        let text = block.plain();
        let shown =
            typography::meta(t, size, text.clone()).key(format!("collab-at-{}", block.key.0));
        lines.push(with_remote_marks(t, shown, &text, &marks));
        all.extend(marks);
    }
    caret_tags(t, app.locale, &all, size)
        .into_iter()
        .chain(lines)
        .collect()
}

fn body(
    app: &LiveApp,
    t: &'static Tokens,
    (size, width): (SizeClass, f32),
    layer: &mut Vec<El>,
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
        .center_y()
        .child(collab_notice(
            t,
            locale,
            live.session.notice(),
            (size, collab_intent),
        ));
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
        .children(carets(app, t, live, size))
        .child(editor_view_with(t, &edit.editor, LENS));
    let parts = EditorParts {
        bubble: &edit.bubble,
        link: &edit.link,
        address: &edit.address,
        size,
        width,
        mode: Some((can_edit(app, &live.id), true)),
    };
    Some(editor_chrome(t, &edit.chrome, parts, HOST, (inner, layer)))
}

// Why: the read or edit switch for a text document: Edit offered by access,
// and while the session holds a replica its editor in the body, laid out in
// the window's width; [`editing_in`] takes the document's own.
#[must_use]
pub fn editing(
    app: &LiveApp,
    t: &'static Tokens,
    (id, size): (&DocumentId, SizeClass),
    layer: &mut Vec<El>,
) -> Option<DocEditing<LiveApp>> {
    editing_in(app, t, (id, size, app.window.frame.width), layer)
}

#[must_use]
pub fn editing_in(
    app: &LiveApp,
    t: &'static Tokens,
    (id, size, width): (&DocumentId, SizeClass, f32),
    layer: &mut Vec<El>,
) -> Option<DocEditing<LiveApp>> {
    if !is_text(app, id) {
        return None;
    }
    let held = app.drive.ui.edit.live.as_ref().is_some_and(|l| &l.id == id);
    Some(DocEditing {
        can_edit: can_edit(app, id),
        editing: held,
        send: mode_intent,
        editor: held.then(|| body(app, t, (size, width), layer)).flatten(),
        status: held.then(|| save_chip(t, &app.drive.ui.edit.chrome, size)),
    })
}
