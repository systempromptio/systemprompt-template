//! The Drive drawn from its section.
//!
//! One entry for every host: [`drive_section_page`] is the page the section
//! shows (the list or the open document) at the host's size class, each
//! press sent back through the section's port. What the section has open
//! over the page is [`drive_over`]: a sheet's title and content or a
//! confirmation's words, which a phone presents as a bottom sheet and a
//! centred dialog and [`drive_dialogs`] presents as dialogs on a desktop
//! layer.

mod bar;
mod commands;
mod kit;
mod links;
mod list;
mod over;
mod panels;
mod reader;
mod rows;
mod share;
mod sheets;
pub mod words;

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_sections::drive::{DriveIntent, DrivePage, DrivePort, DriveState};

pub use over::{ConfirmView, Over, SheetView, drive_dialogs, drive_over};
pub use reader::{DRIVE_BODY_KEY, DRIVE_PAGE_FRAME_KEY};
pub use rows::entry_key;
pub use words::DriveWords;

pub const DRIVE_SECTION_KEY: &str = "drive-section";
pub const DRIVE_NOTICE_KEY: &str = "drive-notice";

/// How a Drive view hands an intent to the host's state.
pub type Dispatch<P> = fn(&mut P, DriveIntent);

/// What the view reads besides the state: the size class and the way in.
pub type Cx<P> = (SizeClass, Dispatch<P>);

/// What a host adds to the pages.
#[derive(Default)]
pub struct DriveSlots {
    // Why: drawn at the head of the list (a host's own way to a neighbour).
    pub under_title: Vec<El>,
    // Why: the host's web pane for a rendered page; the view draws an empty
    // slot under [`DRIVE_PAGE_FRAME_KEY`] when the host lends none.
    pub page_frame: Option<El>,
}

impl std::fmt::Debug for DriveSlots {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DriveSlots").finish_non_exhaustive()
    }
}

// Why: the list alone, whatever page the section shows: what a phone keeps
// drawn under a document pushed over it.
pub fn drive_section_root<P: DrivePort + 'static>(
    t: &Tokens,
    state: &DriveState,
    cx: Cx<P>,
    slots: DriveSlots,
) -> El {
    list::page(t, state, cx, slots.under_title)
}

pub fn drive_section_page<P: DrivePort + 'static>(
    t: &Tokens,
    state: &DriveState,
    cx: Cx<P>,
    slots: DriveSlots,
) -> El {
    match (&state.page, &state.reader) {
        (DrivePage::Document(_), Some(open)) => reader::page(t, state, open, cx, slots.page_frame),
        _ => list::page(t, state, cx, slots.under_title),
    }
}
