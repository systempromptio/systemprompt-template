//! The C ABI's device outputs for the phone: the web pane over the Drive's
//! page slot (which page, where, and the document to load) and the text the
//! phone copied, for the shell's pasteboard.

use std::ffi::c_char;

use crate::abi::{SpHost, text_out, with};
use crate::abi_out::SpRect;
use crate::pane::PaneView;

const PANE_ABSENT: u8 = 0;
const PANE_HIDDEN: u8 = 1;
const PANE_SHOWN: u8 = 2;

// Why: the web pane after a frame, as the Swift shell reads it: `state` 0
// none (remove it), 1 hidden (keep the page loaded), 2 shown at `frame` in
// view points; `document` changes when another page is to be loaded.
#[repr(C)]
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct SpPane {
    pub state: u8,
    pub document: u64,
    pub frame: SpRect,
    pub opacity: f32,
}

impl From<PaneView> for SpPane {
    fn from(view: PaneView) -> Self {
        match view {
            PaneView::Absent => Self {
                state: PANE_ABSENT,
                ..Self::default()
            },
            PaneView::Hidden { document } => Self {
                state: PANE_HIDDEN,
                document,
                ..Self::default()
            },
            PaneView::Shown {
                document,
                frame,
                opacity,
            } => Self {
                state: PANE_SHOWN,
                document,
                frame: frame.into(),
                opacity,
            },
        }
    }
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_pane(host: *mut SpHost, out: *mut SpPane) {
    let pane = with(host, PaneView::Absent, |driver| driver.pane());
    // SAFETY: the caller passes writable memory for one `SpPane` or null.
    if let Some(out) = unsafe { out.as_mut() } {
        *out = pane.into();
    }
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_pane_document(host: *mut SpHost) -> *mut c_char {
    with(host, None, |driver| driver.pane_document())
        .map_or(std::ptr::null_mut(), |html| text_out(&html))
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_phone_take_copy(host: *mut SpHost) -> *mut c_char {
    // SAFETY: the caller passes a live host from a `*_create` entry or
    // null, on the main thread.
    let device = unsafe { host.as_ref() }.and_then(|host| host.device.as_ref());
    device
        .and_then(|device| device.take_copied())
        .map_or(std::ptr::null_mut(), |text| text_out(&text))
}
