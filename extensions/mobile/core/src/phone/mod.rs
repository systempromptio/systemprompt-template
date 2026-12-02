//! What the Android activity and the Rune shell share in one process.
//!
//! The one [`App`], the [`SignInOptions`] the shell signs in with, the platform
//! services the activity implements and the events it delivers. Kotlin opens
//! the app and records the options here (the application class, the
//! activity's start); the Rune host reads both and runs the process's one
//! sign-in itself, so the library holds one copy of the shared state and one
//! sign-in machine whichever side asks.

mod services;

pub use services::{
    DictationReport, DictationStop, PhoneEvent, PhoneServices, PushPermission, browser_returned,
    deliver_to, dictation_changed, install_phone_services, launch_sign_in, pairing_camera_refused,
    pairing_code_scanned, push_permission_changed, push_token_issued, route_opened, services,
};

use std::sync::{Arc, Mutex, PoisonError};

use systemprompt_mobile::{App, AppFacts, MobileError, SignInOptions};

static APP: Mutex<Option<Arc<App>>> = Mutex::new(None);
static SIGN_IN_OPTIONS: Mutex<Option<SignInOptions>> = Mutex::new(None);

// Why: the process has one app; later calls hand out the first one and
// ignore their facts, so a recreated activity cannot fork the state.
#[uniffi::export]
pub fn open_app(facts: AppFacts) -> Result<Arc<App>, MobileError> {
    let mut slot = APP.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(app) = slot.as_ref() {
        return Ok(Arc::clone(app));
    }
    let app = App::new(facts)?;
    *slot = Some(Arc::clone(&app));
    drop(slot);
    Ok(app)
}

// Why: the shell builds its one sign-in from the options recorded when it
// first attaches and keeps them for the process; a later record (a recreated
// activity) only replaces what a shell not yet attached would read. A
// managed configuration core refuses surfaces as the shell's sign-in fault,
// not here.
#[uniffi::export]
pub fn set_sign_in_options(options: SignInOptions) {
    *SIGN_IN_OPTIONS
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = Some(options);
}

#[must_use]
pub fn app() -> Option<Arc<App>> {
    APP.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

#[must_use]
pub fn sign_in_options() -> Option<SignInOptions> {
    SIGN_IN_OPTIONS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}
