//! The workspace put together for where the host draws it: the bar, the
//! row under it, the body and, beside it or over it, the drawer.

use systemprompt_ui_components::drawer_tabs::DrawerTabsHost;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, col};

use super::model::{DocPanes, WorkspaceDocument};
use super::words::WorkspaceWords as W;
use super::{
    DocEditing, Send, WORKSPACE_KEY, WorkspaceHost, WorkspaceIntent, WorkspaceParts, bar, drawer,
    mode, pane_bar, popup, viewer,
};
use crate::editor::doc_mode_bar;

// Why: where the workspace is drawn decides its bar and where its drawer goes.
#[derive(Debug, Clone, Copy)]
pub(super) enum WorkPlace {
    Beside,
    Column,
    Pane { more: bool },
}

fn narrowed(doc: &WorkspaceDocument) -> WorkspaceDocument {
    WorkspaceDocument {
        panes: DocPanes {
            outline: false,
            ..doc.panes
        },
        ..doc.clone()
    }
}

fn mode_bar<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    size: SizeClass,
    sw: &bar::Switch<S>,
) -> El {
    let why = (!sw.can_edit).then(|| W::EditLevel.text(doc.locale).to_owned());
    doc_mode_bar(
        t,
        (doc.locale, size),
        ((sw.can_edit, sw.editing), why),
        sw.send,
    )
}

fn reading<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    size: SizeClass,
    (row, send): (El, Send<S>),
) -> El {
    col()
        .key("workspace-reading")
        .w_full()
        .grow(1.0)
        .min_h(t.layout.space.none)
        .child(row)
        .child(viewer::main(t, doc, size, send))
}

pub(super) fn workspace<S: DrawerTabsHost + 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    (parts, place): (WorkspaceParts<'_>, WorkPlace),
    host: WorkspaceHost<S>,
    (editing, layer): (Option<DocEditing<S>>, &mut Vec<El>),
) -> El {
    let send = host.send;
    let root = col()
        .key(WORKSPACE_KEY)
        .role("region")
        .label(doc.name.clone())
        .w_full()
        .h_full()
        .min_h(t.layout.space.none);
    if doc.panes.presenting {
        return root
            .on_key(move |state: &mut S, ev: &KeyEvent, _| {
                if ev.key != Key::Escape {
                    return false;
                }
                send(state, WorkspaceIntent::ExitPresent);
                true
            })
            .child(viewer::presenting(t, doc, parts.size, send));
    }
    let pane = matches!(place, WorkPlace::Pane { .. });
    let held;
    let doc = if pane && doc.panes.outline {
        held = narrowed(doc);
        &held
    } else {
        doc
    };
    popup::comment_popup(t, doc, parts, host, layer);
    let (switch, editor, status) = editing.map_or((None, None, None), |e| {
        let switch = bar::Switch {
            can_edit: e.can_edit,
            editing: e.editing,
            send: e.send,
        };
        (Some(switch), e.editor, e.status)
    });
    // Why: the editor brings the one Read or Edit switch, at the end of its
    // toolbar or on its own row; while the session is still joining the
    // last read body stays drawn under that same row, so one switch shows.
    let main = match (editor, switch) {
        (Some(editor), _) => editor,
        (None, Some(sw)) => reading(
            t,
            doc,
            parts.size,
            (mode_bar(t, doc, parts.size, &sw), send),
        ),
        (None, None) if matches!(place, WorkPlace::Pane { .. }) => {
            viewer::main(t, doc, parts.size, send)
        },
        (None, None) => reading(
            t,
            doc,
            parts.size,
            (mode::held::<S>(t, doc.locale, parts.size), send),
        ),
    };
    let top = match place {
        WorkPlace::Pane { more } => pane_bar::bar(t, doc, parts.size, (send, more), layer),
        WorkPlace::Beside | WorkPlace::Column => bar::bar(t, doc, parts, (send, status), layer),
    };
    let body = if !matches!(place, WorkPlace::Column) && doc.panes.drawer {
        drawer::drawer(t, doc, parts, host, (layer, main, pane))
    } else {
        main
    };
    root.child(top).child(body)
}
