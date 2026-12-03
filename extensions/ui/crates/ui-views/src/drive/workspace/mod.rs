//! The open document's workspace, as dynapps draws it:
//!
//! the bar (back, title, who else is here, the index and marks toggles,
//! Present, Share and the read or edit mode), the index beside the
//! document, the viewer its format needs, the side drawer with Info,
//! Comments and Versions, and the comment popup anchored where the reader
//! comments. The mode switch offers Edit by the reader's access; while
//! editing, the host's editor takes the viewer's place. A press never
//! changes the document here; it hands the host a [`WorkspaceIntent`] or a
//! [`DocModeIntent`].

mod bar;
mod bindings;
mod comments;
mod drawer;
mod formats;
mod index;
mod model;
mod pane_bar;
mod popup;
mod reply;
mod viewer;
mod words;

pub use bindings::{doc_mode_bindings, workspace_bindings};
pub use model::{
    CommentFilter, DocBody, DocHeading, DocPanes, DocPresence, DocThread, DocThreads, ThreadAnchor,
    WorkspaceDocument,
};

use systemprompt_ui_components::anchored_popover::{Access, AnchoredState};
use systemprompt_ui_components::drawer_tabs::{DrawerTabsHost, DrawerTabsState};
use systemprompt_ui_components::mention_field::MentionState;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, TextEdit, col};

use crate::transcript::RowRef;

pub const WORKSPACE_KEY: &str = "drive-workspace";

/// What a press or a key in the open document asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkspaceIntent {
    Back,
    ToggleOutline,
    ToggleMarks,
    ToggleDrawer,
    // Why: the pane's overflow menu opens and closes by this.
    ToggleMore,
    // Why: the document held in the working pane moves to the Drive's centre.
    OpenInDrive,
    GoToHeading(RowRef),
    // Why: the host maps these two to the platform's Present request,
    // which takes the window full screen and gives it back.
    Present,
    ExitPresent,
    Share,
    Download,
    PreviousPage,
    NextPage,
    // Why: the paragraph the reader asks to comment on; the host offers
    // the popover's spot there.
    CommentOn(RowRef),
    SendComment,
    OpenThread(RowRef),
    ReplyTo(RowRef),
    SendReply,
    CancelReply,
    Resolve(RowRef),
    Reopen(RowRef),
    ShowOpenComments,
    ShowResolvedComments,
}

/// How a workspace view hands an intent to the host's state.
pub type Send<S> = fn(&mut S, WorkspaceIntent);

/// What the read or edit switch asks the host to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocModeIntent {
    Read,
    Edit,
}

/// How the mode switch hands an intent to the host's state.
pub type ModeSend<S> = fn(&mut S, DocModeIntent);

/// The mode switch as the host offers it, and its editor while editing.
pub struct DocEditing<S> {
    pub can_edit: bool,
    pub editing: bool,
    pub send: ModeSend<S>,
    pub editor: Option<El>,
}

systemprompt_ui_components::opaque_debug!(DocEditing<S>; S);

/// The host's lenses onto its workspace state and its intent handler.
#[derive(Debug)]
pub struct WorkspaceHost<S> {
    pub popup: Access<S>,
    pub reply: fn(&mut S) -> &mut MentionState,
    pub send: Send<S>,
}

impl<S> Clone for WorkspaceHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for WorkspaceHost<S> {}

/// What the host holds for the workspace's kit parts this frame: the
/// drawer, the comment popup and its note, and the reply field.
#[derive(Debug, Clone, Copy)]
pub struct WorkspaceParts<'a> {
    pub drawer: &'a DrawerTabsState,
    pub popup: &'a AnchoredState,
    pub note: &'a TextEdit,
    pub reply: &'a MentionState,
    pub size: SizeClass,
    pub width: f32,
}

// Why: overlays (the comment popup, the drawer as a page at Compact) mount
// in `layer`, the overlay the host places at its root.
pub fn drive_workspace<S: DrawerTabsHost + 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    parts: WorkspaceParts<'_>,
    host: WorkspaceHost<S>,
    layer: &mut Vec<El>,
) -> El {
    workspace(t, doc, (parts, Place::Beside), host, (None, layer))
}

// Why: the workspace with its mode switch live; `inline` says whether the
// drawer is drawn beside the body (false where the host draws it in a
// column of its own, as [`drive_workspace_centre`] does).
pub fn drive_workspace_editing<S: DrawerTabsHost + 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    (parts, inline): (WorkspaceParts<'_>, bool),
    host: WorkspaceHost<S>,
    (editing, layer): (DocEditing<S>, &mut Vec<El>),
) -> El {
    let place = if inline { Place::Beside } else { Place::Column };
    workspace(t, doc, (parts, place), host, (Some(editing), layer))
}

// Why: the document where it holds the centre column: its drawer is drawn
// by the host in the column beside it ([`drive_workspace_side`]), and the
// bar's drawer toggle only says whether that column shows it.
pub fn drive_workspace_centre<S: DrawerTabsHost + 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    parts: WorkspaceParts<'_>,
    host: WorkspaceHost<S>,
    layer: &mut Vec<El>,
) -> El {
    workspace(t, doc, (parts, Place::Column), host, (None, layer))
}

// Why: the document where it holds the working pane, which is narrow: the
// bar is one compact row (title, Read and Edit, an overflow menu), the
// contents column stays out of the way, and the drawer is never a column
// beside the editor but a page over it that the menu's Info opens, so the
// editor keeps the pane's whole width. `more` says whether the menu is open.
pub fn drive_workspace_pane<S: DrawerTabsHost + 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    parts: WorkspaceParts<'_>,
    host: WorkspaceHost<S>,
    (editing, more): (Option<DocEditing<S>>, bool),
    layer: &mut Vec<El>,
) -> El {
    workspace(
        t,
        doc,
        (parts, Place::Pane { more }),
        host,
        (editing, layer),
    )
}

// Why: the drawer's details, comments and history as a column of their own.
pub fn drive_workspace_side<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    parts: WorkspaceParts<'_>,
    host: WorkspaceHost<S>,
) -> El {
    drawer::side(t, doc, parts, host)
}

// Why: where the workspace is drawn decides its bar and where its drawer goes.
#[derive(Debug, Clone, Copy)]
enum Place {
    Beside,
    Column,
    Pane { more: bool },
}

fn workspace<S: DrawerTabsHost + 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    (parts, place): (WorkspaceParts<'_>, Place),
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
    if doc.presenting {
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
    let pane = matches!(place, Place::Pane { .. });
    let narrowed;
    let doc = if pane && doc.panes.outline {
        narrowed = WorkspaceDocument {
            panes: DocPanes {
                outline: false,
                ..doc.panes
            },
            ..doc.clone()
        };
        &narrowed
    } else {
        doc
    };
    popup::comment_popup(t, doc, parts, host, layer);
    let switch = editing.as_ref().map(|e| bar::Switch {
        can_edit: e.can_edit,
        editing: e.editing,
        send: e.send,
    });
    let main = editing
        .and_then(|e| e.editor.filter(|_| e.editing))
        .unwrap_or_else(|| viewer::main(t, doc, parts.size, send));
    let head = match place {
        Place::Pane { more } => pane_bar::bar(t, doc, parts.size, (send, switch, more), layer),
        Place::Beside | Place::Column => bar::bar(t, doc, parts.size, (send, switch)),
    };
    let body = if !matches!(place, Place::Column) && doc.panes.drawer {
        drawer::drawer(t, doc, parts, host, (layer, main, pane))
    } else {
        main
    };
    root.child(head).child(body)
}
