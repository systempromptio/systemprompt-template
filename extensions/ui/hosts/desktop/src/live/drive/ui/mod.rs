//! The Drive's new views joined to the live window.
//!
//! The browser in the Drive's place, drawn from the Drive section and each
//! press dispatched through it; the open document's workspace with its
//! share popover and its tabs, and the live page of an HTML document, drawn
//! from [`DriveActions`](super::actions::DriveActions) and the state kept
//! here, each press turned into the client call it asks for. The watch
//! reads the open folder and document again on its cadence, and Upload asks
//! the system for files.

mod browser;
mod browser_intents;
mod browser_nav;
mod browser_notice;
mod browser_page;
mod browser_rows;
mod centre;
mod desk_live;
mod desks;
mod draw;
mod keys;
mod live_frame;
pub(crate) use live_frame::serve as serve_live_frame;
mod palette;
mod pane;
mod part_keys;
mod run;
mod share;
mod share_heard;
mod share_links;
mod slots;
mod tabs;
mod text_view;
mod thumb_ask;
mod thumb_run;
mod watch;
mod workspace;
mod workspace_intents;
mod workspace_layout;
mod workspace_live;
mod workspace_marks;
mod workspace_outline;
mod workspace_panes;
mod workspace_place;
mod workspace_threads;

use chrono::{Duration as Days, Utc};
use systemprompt_identifiers::{DocumentId, UserId};
use systemprompt_ui_sections::drive::DriveProblem as SectionProblem;
use systemprompt_ui_views::components::anchored_popover::AnchoredState;
use systemprompt_ui_views::components::date_time::DateTimeState;
use systemprompt_ui_views::components::drawer_tabs::{DrawerTabsHost, DrawerTabsState};
use systemprompt_ui_views::components::mention_field::MentionState;
use systemprompt_ui_views::components::theme::current;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::drive::browser::BrowserFilters;
use systemprompt_ui_views::drive::share::{OwnerTransfer, Revoking};
use systemprompt_ui_views::drive::workspace::DocPanes;
use systemprompt_ui_views::frame::work::tabs::DocTabs;
use systemprompt_ui_views::transcript::RowRef;

use super::super::LiveApp;

pub use centre::{document_centre, document_side};
pub(crate) use desk_live::on_event as desk_heard;
pub use desks::{Desks, follow as follow_desks, pixel_ratio as pdf_pixel_ratio};
pub use draw::drive_list;
pub use keys::page_key;
pub use palette::{entries as palette_entries, run as run_palette};
pub use pane::document_body;
pub use part_keys::part_keys;
pub use run::{DriveUiEffect, DriveUiEvent, on_event, run};
pub use share_heard::follow as follow_share;
pub use slots::{live_frame, pdf_body, thumb_key, thumb_slot};
pub use tabs::opened;
pub use watch::{answered, focused, follow, hinted, reread_unreached};
pub(crate) use workspace::is_delimited;
pub use workspace_panes::SavedPanes;

#[cfg(test)]
pub(crate) use browser::page as browser_page;
pub(crate) use browser::{copy_link, open_document, save_failed};
#[cfg(test)]
pub(crate) use browser_intents::browser as browser_intent;
pub(crate) use browser_rows::rows as browser_rows;
pub(crate) use run::choose_files;
pub(crate) use share::person_held as share_person_held;
#[cfg(test)]
pub(crate) use share::{panel as share_panel, share as share_intent};
#[cfg(test)]
pub(crate) use tabs::{moved as tab_moved, tab as tab_intent};
pub(crate) use workspace::anchor_of as comment_anchor;
#[cfg(test)]
pub(crate) use workspace::document as workspace_document;
#[cfg(test)]
pub(crate) use workspace_intents::report as workspace_report;
#[cfg(test)]
pub(crate) use workspace_intents::workspace as workspace_intent;
#[cfg(test)]
pub(crate) use workspace_threads::anchor as thread_anchor;

// Why: how long a public link made from the panel lasts unless changed.
const LINK_DAYS: i64 = 7;
const LINK_ZONE: &str = "UTC";

/// The browser's own state beside the section's: the picks the kit's filter
/// controls write, told to the section as kinds and owners.
#[derive(Debug, Clone, Default)]
pub struct BrowserUi {
    pub filters: BrowserFilters,
}

/// The open document's workspace state beside what the Drive answered.
#[derive(Debug, Clone)]
pub struct WorkspaceUi {
    pub panes: DocPanes,
    pub reading: Option<usize>,
    pub page: u32,
    pub presenting: bool,
    pub popup: AnchoredState,
    pub note: TextEdit,
    pub reply: MentionState,
    pub comment_on: Option<usize>,
    // Why: the node the new comment is pinned to, found when the popup
    // opened, so blocks moved while the note is typed do not move it.
    pub comment_node: Option<String>,
    // Why: the thread the popup holds, none for a new comment; and the
    // thread chosen in the drawer or by a mark, whose mark shows current.
    pub popup_thread: Option<RowRef>,
    pub selected: Option<RowRef>,
    pub drawer: DrawerTabsState,
    // Why: in the working pane the drawer is a page the overflow menu's Info
    // asks for, and `more` is whether that menu is open.
    pub info: bool,
    pub more: bool,
    pub name_menu: bool,
    // Why: the index is being dragged, so its width is not written yet; and
    // the layout last written to the window file.
    pub dragging: bool,
    pub kept: SavedPanes,
}

impl Default for WorkspaceUi {
    fn default() -> Self {
        Self {
            panes: DocPanes::default(),
            reading: None,
            page: 1,
            presenting: false,
            popup: AnchoredState::default(),
            note: TextEdit::default(),
            reply: MentionState::default(),
            comment_on: None,
            comment_node: None,
            popup_thread: None,
            selected: None,
            drawer: DrawerTabsState::from_tokens(current().tokens(false)),
            info: false,
            more: false,
            name_menu: false,
            dragging: false,
            kept: SavedPanes::default(),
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
    // Why: the instance refused this session the share reads, or the last
    // link asked for; each is drawn with its reason.
    pub refused: Option<SectionProblem>,
    pub link_refused: Option<SectionProblem>,
    // Why: the people search last sent for what the invite field holds.
    pub searched: String,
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
            refused: None,
            link_refused: None,
            searched: String::new(),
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
