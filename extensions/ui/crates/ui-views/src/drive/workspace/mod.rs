//! The open document's workspace, as dynapps draws it:
//!
//! one top bar (back, the name and its menu, the format, where the edits
//! stand, who else is here, the contents, comments, present and details
//! icons, and Share), under it the row the body supplies (the read or edit
//! switch while reading, the editor's toolbar ending in it while editing),
//! then the outline rail, the document with its comment marks in the
//! margin, and the tabbed drawer. A press
//! never changes the document here; it hands the host a [`WorkspaceIntent`]
//! or a [`DocModeIntent`].

mod bar;
mod bindings;
mod comment_body;
mod comments;
mod drawer;
mod formats;
mod history;
mod margin;
mod mention;
mod mode;
mod model;
mod outline;
mod outline_layout;
mod pane_bar;
mod popup;
mod reply;
mod sharing;
mod shell;
mod viewer;
mod words;

pub use bindings::{doc_mode_bindings, workspace_bindings};
pub use comment_body::{
    Block, ComposerNote, Inline, MAX_DEPTH, MAX_LABEL, comment_body, composer_note, https_href,
    mention_name, parse_body, parse_inline, plain_text, unshared_mentions,
};
pub use margin::{margin_marks, margin_threads};
pub(crate) use mention::mention_text;
pub use mode::doc_mode_switch;
pub use model::{
    BarMenus, CommentFilter, CommentPopup, DocBody, DocHeading, DocPanes, DocPresence, DocThread,
    DocThreads, ThreadAnchor, WorkspaceDocument,
};
pub use outline::fits as outline_fits;
pub use outline_layout::{BarStep, bar_step, outline_range, outline_width};
pub use sharing::drive_workspace_sharing;

use systemprompt_ui_components::anchored_popover::{Access, AnchoredState};
use systemprompt_ui_components::drawer_tabs::{DrawerTab, DrawerTabsHost, DrawerTabsState};
use systemprompt_ui_components::mention_field::MentionState;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit};

use crate::transcript::RowRef;
use shell::WorkPlace;

pub const WORKSPACE_KEY: &str = "drive-workspace";

/// What a press or a key in the open document asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkspaceIntent {
    Back,
    ToggleOutline,
    // Why: the bar's toggle where the rail has no room opens the outline
    // as a flyout; Escape, a press outside or a heading chosen puts it away.
    OpenOutline,
    CloseOutline,
    ToggleMarks,
    ToggleDrawer,
    // Why: the drawer opened on this tab, or put away when it already shows
    // it.
    OpenTab(DrawerTab),
    // Why: the pane's overflow menu, and the bar's More menu below Regular,
    // open and close by this.
    ToggleMore,
    // Why: Escape or a press outside the menu closes it by this, so a press
    // on the trigger at the same time cannot reopen it.
    CloseMore,
    ToggleNameMenu,
    // Why: the document held in the working pane moves to the Drive's centre.
    OpenInDrive,
    GoToHeading(RowRef),
    // Why: the host maps these two to the platform's Present request,
    // which takes the window full screen and gives it back.
    Present,
    ExitPresent,
    Share,
    Download,
    ExportPdf,
    ExportMarkdown,
    // Why: the open document referenced in its chat's draft, the chat
    // focused, or a new one when none is open.
    AskAgent,
    // Why: the name menu's Rename and Move, carried out by the Drive
    // browser's own rename field and folder picker.
    Rename,
    Move,
    // Why: the revision the document is put back to; a new revision on top.
    Restore(RowRef),
    PreviousPage,
    NextPage,
    // Why: the paragraph the reader asks to comment on; the host offers
    // the popover's spot there.
    CommentOn(RowRef),
    SendComment,
    OpenThread(RowRef),
    // Why: a thread chosen in the drawer's list; the press scrolls the page
    // to its paragraph and the host marks it selected.
    SelectThread(RowRef),
    // Why: Escape or a press outside the comment popup closes it.
    ClosePopup,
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

/// What the drawing side reports of the workspace's layout: the index
/// dragged, or stepped by a key, to a width in points, which the host holds
/// live, and the change settled, which the host keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceReport {
    ResizeOutline(u32),
    SettleOutline,
}

/// How a workspace view hands a layout report to the host's state.
pub type Report<S> = fn(&mut S, WorkspaceReport);

/// What the read or edit switch asks the host to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocModeIntent {
    Read,
    Edit,
}

/// How the mode switch hands an intent to the host's state.
pub type ModeSend<S> = fn(&mut S, DocModeIntent);

/// The mode switch as the host offers it, and its editor while editing,
/// with where the editor's edits stand for the bar (`editor::save_chip`).
pub struct DocEditing<S> {
    pub can_edit: bool,
    pub editing: bool,
    pub send: ModeSend<S>,
    pub editor: Option<El>,
    pub status: Option<El>,
}

systemprompt_ui_components::opaque_debug!(DocEditing<S>; S);

/// The host's lenses onto its workspace state and its intent handler.
#[derive(Debug)]
pub struct WorkspaceHost<S> {
    pub popup: Access<S>,
    pub reply: fn(&mut S) -> &mut MentionState,
    pub send: Send<S>,
    pub report: Report<S>,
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

// Why: the workspace with its mode switch live; `inline` says whether the
// drawer is drawn beside the body (false where the host draws it in a
// column of its own, as [`drive_workspace_centre`] does). Overlays (the
// comment popup, the drawer as a page at Compact) mount in `layer`, the
// overlay the host places at its root.
pub fn drive_workspace_editing<S: DrawerTabsHost + 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    (parts, inline): (WorkspaceParts<'_>, bool),
    host: WorkspaceHost<S>,
    (editing, layer): (DocEditing<S>, &mut Vec<El>),
) -> El {
    let place = if inline {
        WorkPlace::Beside
    } else {
        WorkPlace::Column
    };
    shell::workspace(t, doc, (parts, place), host, (Some(editing), layer))
}

// Why: the document where it holds the centre column: its drawer is drawn
// by the host in the column beside it ([`drive_workspace_side_shared`]), and
// the bar's drawer toggle only says whether that column shows it.
pub fn drive_workspace_centre<S: DrawerTabsHost + 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    parts: WorkspaceParts<'_>,
    host: WorkspaceHost<S>,
    layer: &mut Vec<El>,
) -> El {
    shell::workspace(t, doc, (parts, WorkPlace::Column), host, (None, layer))
}

// Why: the document where it holds the working pane, which is narrow: the
// bar is one compact row (title, Read and Edit, an overflow menu), the
// contents column stays out of the way, and the drawer is never a column
// beside the editor but a page over it that the menu's Info opens, so the
// editor keeps the pane's whole width. `more` says whether the menu is open.
pub fn drive_workspace_pane<S: DrawerTabsHost + 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    (parts, more): (WorkspaceParts<'_>, bool),
    host: WorkspaceHost<S>,
    (editing, layer): (Option<DocEditing<S>>, &mut Vec<El>),
) -> El {
    shell::workspace(
        t,
        doc,
        (parts, WorkPlace::Pane { more }),
        host,
        (editing, layer),
    )
}

// Why: the centre's drawer column: Proposals among its tabs when the host
// hands the changes waiting on the document, Sharing when it hands the card
// [`drive_workspace_sharing`] draws.
pub fn drive_workspace_side_shared<S: DrawerTabsHost + 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    parts: WorkspaceParts<'_>,
    host: WorkspaceHost<S>,
    (proposals, sharing): (Option<El>, Option<El>),
) -> El {
    drawer::side(
        t,
        doc,
        (parts, host),
        drawer::SideCards { proposals, sharing },
    )
}
