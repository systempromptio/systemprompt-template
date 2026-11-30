//! What the Android activity and the Rune shell share in one process: the
//! one [`App`], the one [`SignIn`], the platform services the activity
//! implements and the events it delivers. Kotlin opens the app and the
//! sign-in here (the application class, the activity's start), and the Rune
//! host reads the same two objects, so the library holds one copy of the
//! shared state whichever side asks.

mod services;

pub use services::{
    DictationReport, DictationStop, PhoneEvent, PhoneServices, PushPermission, deliver_to,
    dictation_changed, install_phone_services, pairing_camera_refused, pairing_code_scanned,
    push_permission_changed, push_token_issued, route_opened, services,
};

use std::sync::{Arc, Mutex, PoisonError};

use systemprompt_mobile::{App, AppFacts, BrowserLauncher, MobileError, SignIn, SignInOptions};

static APP: Mutex<Option<Arc<App>>> = Mutex::new(None);
static SIGN_IN: Mutex<Option<Arc<SignIn>>> = Mutex::new(None);

/// The process's one app, built from `facts` the first time; later calls
/// hand out the same one and ignore their facts.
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

/// The process's one sign-in, opened on [`open_app`]'s app the first time.
#[uniffi::export]
pub fn open_sign_in(
    options: SignInOptions,
    browser: Arc<dyn BrowserLauncher>,
) -> Result<Arc<SignIn>, MobileError> {
    let mut slot = SIGN_IN.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(sign_in) = slot.as_ref() {
        return Ok(Arc::clone(sign_in));
    }
    let app = app().ok_or(MobileError::PlatformNotInitialised)?;
    let sign_in = app.sign_in(options, browser)?;
    *slot = Some(Arc::clone(&sign_in));
    drop(slot);
    services::emit(PhoneEvent::SignInOpened);
    Ok(sign_in)
}

#[must_use]
pub fn app() -> Option<Arc<App>> {
    APP.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

#[must_use]
pub fn sign_in() -> Option<Arc<SignIn>> {
    SIGN_IN
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}
