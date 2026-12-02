//! The app's own commands from the command spine:
//!
//! stepping through the sessions in the list's order (or only those with
//! activity), searching them in the session picker, full screen, About, the log
//! folder and Quit.

use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::sidebar::{SidebarModel, SidebarRow};
use systemprompt_ui_views::pickers::{PickerKind, PickerList, session_items};
use systemprompt_ui_views::settings::SettingsSection;

use super::paths::LivePaths;
use super::{Effect, LiveApp, Page};

// Why: the Home search field, which takes focus back when the session
// picker closes.
pub const SEARCH_OPENER: &str = "search-field";
pub const LOGS_NOT_SHOWN: &str = "The log folder did not open";
const NO_LOG_FOLDER: &str = "This system names no folder for the app's logs";

// Why: the next row from `current` in the list's order, wrapping as
// OpenCode does; with `active_only` only a row with activity is taken.
// From no row the first or the last is the start.
#[must_use]
pub fn step<T: PartialEq + Clone>(
    rows: &[(T, bool)],
    current: Option<&T>,
    forward: bool,
    active_only: bool,
) -> Option<T> {
    let n = rows.len();
    let at = current.and_then(|c| rows.iter().position(|(id, _)| id == c));
    (1..=n)
        .map(|k| match (at, forward) {
            (Some(a), true) => (a + k) % n,
            (Some(a), false) => (a + n - k) % n,
            (None, true) => k - 1,
            (None, false) => n - k,
        })
        .filter_map(|i| rows.get(i))
        .find(|(id, active)| (!active_only || *active) && Some(id) != current)
        .map(|(id, _)| id.clone())
}

// Why: the session rows as the sidebar lists them; a row has activity
// while it runs or carries a notice (unread, failed).
fn session_rows(model: &SidebarModel) -> Vec<(SessionId, bool)> {
    let SidebarModel::Rows(rows) = model else {
        return Vec::new();
    };
    rows.iter()
        .filter_map(|row| match row {
            SidebarRow::Session(entry) => {
                Some((entry.id.clone(), entry.busy || entry.notice.is_some()))
            },
            SidebarRow::Header(_) => None,
        })
        .collect()
}

// Why: the folder the window's log is written to, as `before_window`
// placed it: under the data root the app was started on with
// `--data-root`, else the system's place for the brand's logs.
pub fn reveal_logs(paths: &LivePaths) -> Result<(), String> {
    let identity = systemprompt_harness_brand::identity();
    let own = (paths.root != identity.data_root()).then_some(paths.root.as_path());
    let folder =
        crate::platform::log_folder(identity, own).ok_or_else(|| NO_LOG_FOLDER.to_owned())?;
    open::that_detached(&folder).map_err(|e| e.to_string())
}

impl LiveApp {
    pub(super) fn step_session(&mut self, forward: bool, active_only: bool) {
        let rows = session_rows(&self.sidebar_rows());
        let current = self.current().filter(|_| self.page == Page::Session);
        if let Some(id) = step(&rows, current, forward, active_only) {
            self.select(id);
        }
    }

    pub(super) fn search_sessions(&mut self) {
        self.picker.open(PickerKind::Session, SEARCH_OPENER);
    }

    // Why: the session picker's list: the sessions as the sidebar lists
    // them, or why there are none yet.
    #[must_use]
    pub fn session_list(&self) -> PickerList {
        if let Some(cause) = &self.list_failed {
            return PickerList::Failed {
                cause: cause.clone(),
            };
        }
        if self.listing && self.sessions.is_empty() {
            return PickerList::Loading;
        }
        PickerList::Ready(session_items(&self.sidebar_rows()))
    }

    #[must_use]
    pub fn lists_session(&self, id: &str) -> bool {
        SessionId::parse(id).is_ok_and(|id| self.sessions.contains(&id))
    }

    pub(super) fn choose_session(&mut self, id: &str) {
        if let Ok(id) = SessionId::parse(id) {
            self.select(id);
        }
    }

    pub(super) fn about(&mut self) {
        self.open_settings(Some(SettingsSection::About));
    }

    pub(super) fn logs_revealed(&mut self, result: Result<(), String>) {
        if let Err(cause) = result {
            self.toast_failure(LOGS_NOT_SHOWN, cause, None);
        }
    }

    pub(super) fn toggle_full_screen(&mut self) {
        self.push(Effect::ToggleFullScreen);
    }

    pub(super) fn reveal_log_folder(&mut self) {
        self.push(Effect::RevealLogs);
    }
}
