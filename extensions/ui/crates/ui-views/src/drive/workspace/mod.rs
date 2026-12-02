//! The open document's workspace, as dynapps draws it:
//!
//! the bar (back, title, who else is here, the index and marks toggles,
//! Present, Share and the read or edit mode), the index beside the
//! document, the viewer its format needs, the side drawer with Info,
//! Comments and Versions, and the comment popup anchored where the reader
//! comments. Editing is a later phase: the mode switch shows Edit disabled
//! with its reason. A press never changes the document here; it hands the
//! host a [`WorkspaceIntent`].

mod bar;
mod bindings;
mod comments;
mod drawer;
mod formats;
mod index;
mod model;
mod popup;
mod reply;
mod viewer;
mod words;

pub use bindings::workspace_bindings;
pub use model::{
    CommentFilter, DocBody, DocHeading, DocPanes, DocPresence, DocThread, DocThreads, SheetGrid,
    SlideText, ThreadAnchor, WorkspaceDocument,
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
    workspace(t, doc, (parts, true), host, layer)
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
    workspace(t, doc, (parts, false), host, layer)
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

fn workspace<S: DrawerTabsHost + 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    (parts, inline): (WorkspaceParts<'_>, bool),
    host: WorkspaceHost<S>,
    layer: &mut Vec<El>,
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
    popup::comment_popup(t, doc, parts, host, layer);
    let main = viewer::main(t, doc, parts.size, send);
    let body = if inline && doc.panes.drawer {
        drawer::drawer(t, doc, parts, host, (layer, main))
    } else {
        main
    };
    root.child(bar::bar(t, doc, parts.size, send)).child(body)
}
