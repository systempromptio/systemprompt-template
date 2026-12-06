//! The Drive's device half that a host shell serves: the rendered page its
//! web pane shows over the page slot, and a picked file the device would
//! not hand over.
//!
//! The pane is the host's own view laid over the slot the shared page
//! draws under [`PAGE_FRAME_KEY`]; the phone says which page it shows and
//! when something of the phone's stands over the slot, so the host hides
//! the pane instead of drawing over a sheet or the drawer.

use systemprompt_ui_sections::drive::{DriveAnswer, DriveAsked, DriveProblem};
pub use systemprompt_ui_views::drive::section::DRIVE_PAGE_FRAME_KEY as PAGE_FRAME_KEY;

use super::PhoneState;
use crate::platform::PickRefusal;
use crate::route::Screen;

/// The rendered page a host's web pane shows, with the policy the instance
/// sent for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PagePane<'a> {
    pub html: &'a str,
    pub policy: Option<&'a str>,
    // Why: a sheet, a confirmation or the drawer stands over the slot.
    pub covered: bool,
}

// Why: the Drive names one problem for a picked file that did not arrive;
// a file over the ceiling is said with it until the section names its own.
const fn problem(refusal: PickRefusal) -> DriveProblem {
    match refusal {
        PickRefusal::TooLarge | PickRefusal::Unread => DriveProblem::FileUnread,
    }
}

impl PhoneState {
    // Why: none unless the open document on top of the stack reads as a
    // rendered page, so a host removes its pane when the page is left.
    #[must_use]
    pub fn page_pane(&self) -> Option<PagePane<'_>> {
        if !matches!(self.routes.top(), Screen::Document(_)) {
            return None;
        }
        let page = self.drive_page()?;
        let drawer = self.drawer.is_open() || self.drawer.is_dragging();
        Some(PagePane {
            html: &page.html,
            policy: page.policy.as_deref(),
            covered: drawer || self.drive.sheet.is_open(),
        })
    }

    // Why: the device chose a file and would not hand it over; the upload
    // that asked for it is refused with the reason, and felt.
    pub fn file_refused(&mut self, refusal: PickRefusal) {
        if self.drive_picking.take().is_none() {
            return;
        }
        self.heard_drive(DriveAnswer::Refused {
            asked: DriveAsked::Upload(None),
            problem: problem(refusal),
        });
    }
}
