//! The workspace put together for where the host draws it: the bar, the
//! row under it, the body and, beside it or over it, the drawer.

use systemprompt_ui_components::drawer_tabs::DrawerTabsHost;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, col};

use super::model::{DocPanes, WorkspaceDocument};
use super::{
    DocEditing, WORKSPACE_KEY, WorkspaceHost, WorkspaceIntent, WorkspaceParts, bar, drawer, mode,
    pane_bar, popup, viewer,
};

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
        (Some(switch), e.editor.filter(|_| e.editing), e.status)
    });
    // Why: the editor brings its own toolbar, which ends in the switch; the
    // viewer has the switch's row over it instead, so one switch shows.
    let live = editor.is_some();
    let main = match (editor, place) {
        (Some(editor), _) => editor,
        (None, WorkPlace::Pane { .. }) => viewer::main(t, doc, parts.size, send),
        (None, _) => {
            let row = switch.as_ref().map_or_else(
                || mode::held::<S>(t, doc.locale, parts.size),
                |sw| mode::live(t, doc.locale, parts.size, sw),
            );
            col()
                .key("workspace-reading")
                .w_full()
                .grow(1.0)
                .min_h(t.layout.space.none)
                .child(row)
                .child(viewer::main(t, doc, parts.size, send))
        },
    };
    let top = match place {
        WorkPlace::Pane { more } => {
            let offered = switch.filter(|_| !live);
            pane_bar::bar(t, doc, parts.size, (send, offered, more), layer)
        },
        WorkPlace::Beside | WorkPlace::Column => bar::bar(t, doc, parts, (send, status), layer),
    };
    let body = if !matches!(place, WorkPlace::Column) && doc.panes.drawer {
        drawer::drawer(t, doc, parts, host, (layer, main, pane))
    } else {
        main
    };
    root.child(top).child(body)
}
