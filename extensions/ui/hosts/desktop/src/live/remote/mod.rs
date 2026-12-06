//! Remote control joined to the window: the Remote control page, its live
//! line in the title bar and its palette entries.
//!
//! Core's remote member (`RemoteDeskHandle`, shared through the extension
//! handles) holds the switch, the desktop key, the pairing code on show and
//! the paired phones; the window keeps the last view it read, its own asks
//! (turning on, revoking, a rename), the pairing countdown's clock and the
//! key it last saw, and hands every change to the handle (`RemoteEffect`).

mod draw;
mod effect;
mod intents;
#[cfg(test)]
mod log_tests;
mod model;
mod run;
mod words;

use systemprompt_device_members::remote::RemoteDeskView;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::remote::{LiveShare, RevokeAsk};
use systemprompt_ui_views::transcript::RowRef;

use super::{LiveApp, Page};

pub use draw::{opens, page, palette_entries, run_palette, with_live};
pub use effect::{PairFailure, RemoteEffect, RemoteEvent};
pub use intents::{intent, on_event};
pub use model::page_model;
#[cfg(test)]
pub(crate) use run::answer;
pub use run::{attach, run, watch};

pub const ID: &str = "remote";

/// What the window holds of remote control between frames.
///
/// The handle's view as last read, whether one has arrived, the asks the
/// page shows (turning on, revoking), the phone whose name is edited, the
/// pairing call in flight and how the last one ended, the countdown's clock,
/// the desktop key first seen and a changed one awaiting acknowledgement,
/// and the sessions phones drive.
#[derive(Debug, Clone, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent flags the page reads one by one"
)]
pub struct RemoteDesk {
    pub view: RemoteDeskView,
    pub heard: bool,
    pub asking: bool,
    pub busy: bool,
    pub creating: bool,
    pub pair_failed: Option<PairFailure>,
    pub copied: bool,
    pub renaming: Option<RowRef>,
    pub name: TextEdit,
    pub rename_empty: bool,
    pub revoking: Option<RevokeAsk>,
    pub now_ms: i64,
    pub ticking: bool,
    pub known_key: Option<String>,
    pub key_changed: Option<String>,
    pub shares: Vec<LiveShare>,
    pub log_open: bool,
}

#[must_use]
pub fn is_open(app: &LiveApp) -> bool {
    matches!(&app.page, Page::Destination(id) if id == ID)
}

pub fn open(app: &mut LiveApp) {
    app.page = Page::Destination(ID.to_owned());
}

pub(super) fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}
