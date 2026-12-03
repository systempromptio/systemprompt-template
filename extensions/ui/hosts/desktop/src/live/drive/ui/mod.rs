//! The Drive's new views joined to the live window.
//!
//! The browser in the Drive's place, the open document's workspace with its
//! share popover and its tabs, and the live page of an HTML document, each
//! drawn from [`DriveActions`](super::actions::DriveActions) and the state
//! kept here, each press turned into the client call it asks for. The watch
//! reads the open folder and document again on its cadence, and Upload asks
//! the system for files.

mod browser;
mod browser_intents;
mod browser_nav;
mod browser_notice;
mod browser_rows;
mod centre;
mod desk_live;
mod desks;
mod draw;
mod keys;
mod live_frame;
mod pane;
mod run;
mod share;
mod share_links;
mod slots;
mod tabs;
mod watch;
mod workspace;
mod workspace_intents;
mod workspace_place;

use chrono::{Duration as Days, Utc};
use systemprompt_identifiers::{DocumentId, UserId};
use systemprompt_ui_views::components::anchored_popover::AnchoredState;
use systemprompt_ui_views::components::date_time::DateTimeState;
use systemprompt_ui_views::components::drawer_tabs::{DrawerTabsHost, DrawerTabsState};
use systemprompt_ui_views::components::mention_field::MentionState;
use systemprompt_ui_views::components::multiselect::Pick;
use systemprompt_ui_views::components::theme::current;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::drive::browser::{
    BrowserFilters, BrowserLayout, BrowserNotice, BrowserScope, BrowserSort, Editing,
};
use systemprompt_ui_views::drive::share::{OwnerTransfer, Revoking};
use systemprompt_ui_views::drive::workspace::{CommentFilter, DocPanes};
use systemprompt_ui_views::frame::work::tabs::DocTabs;
use systemprompt_ui_views::transcript::RowRef;

use super::super::LiveApp;

pub use centre::{document_centre, document_side};
pub(crate) use desk_live::on_event as desk_heard;
pub use desks::{Desks, follow as follow_desks, pixel_ratio as pdf_pixel_ratio};
pub use draw::drive_list;
pub use keys::page_key;
pub use pane::document_body;
pub use run::{DriveUiEffect, DriveUiEvent, on_event, run};
pub use slots::{live_frame, pdf_body, thumb_key, thumb_slot};
pub use tabs::opened;
pub use watch::{answered, focused, follow, hinted};

pub(crate) use browser::copy_link;
#[cfg(test)]
pub(crate) use browser::page as browser_page;
pub(crate) use run::choose_files;
#[cfg(test)]
pub(crate) use browser_intents::browser as browser_intent;
pub(crate) use browser_rows::rows as browser_rows;
#[cfg(test)]
pub(crate) use share::{panel as share_panel, share as share_intent};
#[cfg(test)]
pub(crate) use tabs::{moved as tab_moved, tab as tab_intent};
#[cfg(test)]
pub(crate) use workspace::document as workspace_document;
#[cfg(test)]
pub(crate) use workspace_intents::workspace as workspace_intent;

// Why: how long a public link made from the panel lasts unless changed.
const LINK_DAYS: i64 = 7;
const LINK_ZONE: &str = "UTC";

/// The browser's own state: where it looks and how, and the edit under way.
#[derive(Debug, Clone, Default)]
pub struct BrowserUi {
    pub scope: BrowserScope,
    pub layout: BrowserLayout,
    pub sort: BrowserSort,
    pub filters: BrowserFilters,
    pub filters_open: bool,
    pub sort_open: bool,
    pub selected: Vec<RowRef>,
    pub menu: Option<RowRef>,
    pub new_open: bool,
    pub editing: Editing,
    pub rename: TextEdit,
    // Why: the search field's text, kept across a document opened and left.
    pub search: TextEdit,
    // Why: what the last change told, until it is dismissed or replaced.
    pub notice: Option<BrowserNotice>,
    // Why: a list asked for and not yet answered draws loading.
    pub listing: bool,
}

/// The open document's workspace state beside what the Drive answered.
#[derive(Debug, Clone)]
pub struct WorkspaceUi {
    pub panes: DocPanes,
    pub filter: CommentFilter,
    pub reading: Option<usize>,
    pub page: u32,
    pub presenting: bool,
    pub popup: AnchoredState,
    pub note: TextEdit,
    pub reply: MentionState,
    pub replying: Option<RowRef>,
    pub comment_on: Option<usize>,
    // Why: the open document's comments have answered once.
    pub threads_read: bool,
    pub drawer: DrawerTabsState,
    // Why: in the working pane the drawer is a page the overflow menu's Info
    // asks for, and `more` is whether that menu is open.
    pub info: bool,
    pub more: bool,
    pub name_menu: bool,
}

impl Default for WorkspaceUi {
    fn default() -> Self {
        Self {
            panes: DocPanes::default(),
            filter: CommentFilter::default(),
            reading: None,
            page: 1,
            presenting: false,
            popup: AnchoredState::default(),
            note: TextEdit::default(),
            reply: MentionState::default(),
            replying: None,
            comment_on: None,
            threads_read: false,
            drawer: DrawerTabsState::from_tokens(current().tokens(false)),
            info: false,
            more: false,
            name_menu: false,
        }
    }
}

/// The share panel's state for the document it was opened on.
#[derive(Debug, Clone)]
pub struct ShareUi {
    pub document: Option<DocumentId>,
    pub open: bool,
    pub roles: Option<UserId>,
    pub revoking: Option<Revoking>,
    pub transfer: Option<OwnerTransfer>,
    pub link_shown: bool,
    pub invite: MentionState,
    pub expiry: DateTimeState,
}

impl Default for ShareUi {
    fn default() -> Self {
        let wall = (Utc::now() + Days::days(LINK_DAYS)).naive_utc();
        Self {
            document: None,
            open: false,
            roles: None,
            revoking: None,
            transfer: None,
            link_shown: false,
            invite: MentionState::default(),
            expiry: DateTimeState::new(wall, LINK_ZONE),
        }
    }
}

/// Every part of the Drive's views the window keeps between frames.
#[derive(Debug, Clone, Default)]
pub struct DriveUi {
    pub browser: BrowserUi,
    pub workspace: WorkspaceUi,
    pub share: ShareUi,
    pub tabs: DocTabs,
    // Why: the open text document's editor and live edit session.
    pub edit: super::edit::DocEdit,
    // Why: the open workbook or deck, and the open PDF's pages, the
    // browser's thumbnails and the live page's web pane.
    pub desks: Desks,
    pub pdf: crate::platform::pdf::pages::PdfPages,
    pub thumbs: crate::platform::thumbs::Thumbs,
    pub live_slot: crate::platform::webview::slot::LiveSlot,
    // Why: the open live page's consent, calls and replies for its frame.
    pub live: live_frame::LiveDesk,
    // Why: whether this window counts as one watcher of the Drive now.
    pub watching: bool,
    pub watch_round: u64,
}

impl DrawerTabsHost for LiveApp {
    fn drawer_tabs(&mut self) -> &mut DrawerTabsState {
        &mut self.drive.ui.workspace.drawer
    }
}

// Why: the browser's filters, read the same way by the view and the list.
#[must_use]
pub fn picks(pick: &Pick, value: &str) -> bool {
    match pick {
        Pick::All => true,
        Pick::Some(values) => values.iter().any(|v| v == value),
    }
}
