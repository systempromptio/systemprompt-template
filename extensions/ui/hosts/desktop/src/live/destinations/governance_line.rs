//! The account line over the Governance page: the instance, its sync, the
//! instance as the policy's source, and the project as its scope.

use systemprompt_harness::client::screen::governance::{InstanceName, SyncLine};
use systemprompt_ui_views::governance::{LiveLine, PolicySource};

use super::super::LiveApp;

const SIGNED_OUT: &str = "Not signed in";
const NO_PROJECT: &str = "No project";

pub(super) fn line(app: &LiveApp) -> LiveLine {
    let active = app.active_instance();
    let scope = app.project.as_deref().map_or_else(
        || NO_PROJECT.to_owned(),
        |p| {
            p.file_name().map_or_else(
                || p.display().to_string(),
                |n| n.to_string_lossy().into_owned(),
            )
        },
    );
    LiveLine {
        instance: active.as_ref().map_or_else(
            || InstanceName::Label(SIGNED_OUT.to_owned()),
            |row| row.name.clone(),
        ),
        sync: active.as_ref().map_or(SyncLine::SignedOut, |row| row.sync),
        policy: PolicySource::Instance,
        scope,
        last: None,
    }
}
