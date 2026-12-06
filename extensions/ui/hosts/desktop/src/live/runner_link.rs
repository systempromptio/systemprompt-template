//! The one [`ServiceLink`] the window runs on: set once at launch, read by
//! [`settle`] after every handler to hand the queued effects to the runtime.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Mutex, Once, OnceLock};

use systemprompt_traits::BackgroundTasks;
use systemprompt_ui_views::components::theme::rune::AppHandle;
use tokio::runtime::Handle;

use super::LiveApp;
use super::launch::LaunchError;
use super::runner::ServiceLink;
use super::services::Services;
use crate::platform::keep_awake::Hold;

static LINK: OnceLock<ServiceLink> = OnceLock::new();

pub fn connect(
    services: Services,
    runtime: Handle,
    handle: AppHandle<LiveApp>,
    applied: u8,
) -> Result<&'static ServiceLink, LaunchError> {
    let link = ServiceLink {
        services,
        runtime,
        handle,
        hold: Mutex::new(Hold::default()),
        applied: AtomicU8::new(applied),
        people_followed: Once::new(),
        resume_watched: Once::new(),
        thumbs_swept: Once::new(),
        document_watch: Mutex::new(None),
        tasks: BackgroundTasks::new(),
    };
    if LINK.set(link).is_err() {
        return Err(LaunchError::Twice);
    }
    LINK.get().ok_or(LaunchError::Twice)
}

#[must_use]
pub fn link() -> Option<&'static ServiceLink> {
    LINK.get()
}

// Why: run after every handler and every arrival, so an effect never waits
// for the next input.
pub fn settle(app: &mut LiveApp) {
    super::drive::edit::flush(app);
    super::drive::ui::follow_desks(app);
    super::drive::ui::follow_share(app);
    super::shell_extras::follow_hero(app);
    let effects = app.take_effects();
    if let Some(link) = link() {
        let applied = link.applied.load(Ordering::Relaxed);
        let now = crate::platform::appearance::follow(&link.handle, applied, app.settings.theme);
        link.applied.store(now, Ordering::Relaxed);
        for effect in effects {
            link.run(effect);
        }
    }
}
