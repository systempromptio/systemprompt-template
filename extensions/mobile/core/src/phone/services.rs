//! The platform services the activity implements for the shell, and the
//! events it hands back. The shell asks through [`PhoneServices`] from Rune's
//! thread or the client's runtime threads, never the activity's main thread,
//! so the activity posts each call to its main thread. It answers by calling
//! the exported functions below, which reach the host's sink, or wait in
//! order until the host installs one (a notification can open the app
//! before the shell is running).

use std::sync::{Arc, Mutex, PoisonError};

/// What the activity does for the shell: scan a pairing code with the
/// camera, run the platform recogniser (text only), fetch a push token from
/// the provider this build links, if any, show the system's prompt to allow
/// notifications, open the system's notification settings for the app, and
/// open an address (the browser sign-in) in a Custom Tab.
#[uniffi::export(with_foreign)]
pub trait PhoneServices: Send + Sync {
    fn scan_pairing_code(&self);
    fn start_dictation(&self);
    fn stop_dictation(&self);
    fn request_push_token(&self);
    fn request_push_permission(&self);
    fn open_notification_settings(&self);
    fn open_url(&self, url: String);
}

/// Whether the app may post notifications: allowed, not asked yet, or
/// refused by the person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, uniffi::Enum)]
pub enum PushPermission {
    Granted,
    NotAsked,
    Denied,
}

/// Why dictation stopped without words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, uniffi::Enum)]
pub enum DictationStop {
    NothingHeard,
    NotAvailable,
    NoPermission,
}

/// What the recogniser reports: the words so far, the words it settled
/// on, or why it stopped.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum DictationReport {
    Listening { heard: String },
    Heard { words: String },
    Stopped { reason: DictationStop },
}

/// An event from the activity, in the order it was delivered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhoneEvent {
    BrowserReturned(String),
    LaunchSignIn {
        instance: String,
        pairing: bool,
        pairing_code: Option<String>,
    },
    PairingCode(Option<String>),
    CameraRefused,
    Dictation(DictationReport),
    PushToken(Option<String>),
    PushPermission(PushPermission),
    OpenRoute(String),
}

type Sink = Arc<dyn Fn(PhoneEvent) + Send + Sync>;

#[derive(Default)]
struct Hub {
    sink: Option<Sink>,
    waiting: Vec<PhoneEvent>,
}

static HUB: Mutex<Hub> = Mutex::new(Hub {
    sink: None,
    waiting: Vec::new(),
});
static SERVICES: Mutex<Option<Arc<dyn PhoneServices>>> = Mutex::new(None);

pub(super) fn emit(event: PhoneEvent) {
    let mut hub = HUB.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(sink) = hub.sink.clone() else {
        hub.waiting.push(event);
        return;
    };
    drop(hub);
    sink(event);
}

// Why: events raised before the activity exists wait in the hub; a later
// call replaces the sink because the activity was created again.
pub fn deliver_to(sink: impl Fn(PhoneEvent) + Send + Sync + 'static) {
    let sink: Sink = Arc::new(sink);
    let waiting = {
        let mut hub = HUB.lock().unwrap_or_else(PoisonError::into_inner);
        hub.sink = Some(Arc::clone(&sink));
        std::mem::take(&mut hub.waiting)
    };
    for event in waiting {
        sink(event);
    }
}

#[must_use]
pub fn services() -> Option<Arc<dyn PhoneServices>> {
    SERVICES
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

#[uniffi::export]
pub fn install_phone_services(services: Arc<dyn PhoneServices>) {
    *SERVICES.lock().unwrap_or_else(PoisonError::into_inner) = Some(services);
}

#[uniffi::export]
pub fn pairing_code_scanned(code: Option<String>) {
    emit(PhoneEvent::PairingCode(code));
}

// Why: the person refused the camera, so the pairing code can only be
// typed; the shell shows that step rather than the scanner's.
#[uniffi::export]
pub fn pairing_camera_refused() {
    emit(PhoneEvent::CameraRefused);
}

#[uniffi::export]
pub fn dictation_changed(report: DictationReport) {
    emit(PhoneEvent::Dictation(report));
}

// Why: none is a real answer: this build links no push provider, or the
// provider gave no token.
#[uniffi::export]
pub fn push_token_issued(token: Option<String>) {
    emit(PhoneEvent::PushToken(token));
}

// Why: reported on start, on every return to the front and after the
// prompt, because the person can change it in system settings meanwhile.
#[uniffi::export]
pub fn push_permission_changed(permission: PushPermission) {
    emit(PhoneEvent::PushPermission(permission));
}

// Why: the browser sign-in's redirect, caught by the activity's intent
// filter; the shell's sign-in, which opened the browser, takes it.
#[uniffi::export]
pub fn browser_returned(url: String) {
    emit(PhoneEvent::BrowserReturned(url));
}

// Why: a debug build's launch arguments sign in through the shell's own
// steps (the address, the pairing path, the code) in place of typing, so a
// test or the tour reaches the same machine a person does. A release build
// never calls it.
#[uniffi::export]
pub fn launch_sign_in(instance: String, pairing: bool, pairing_code: Option<String>) {
    emit(PhoneEvent::LaunchSignIn {
        instance,
        pairing,
        pairing_code,
    });
}

#[uniffi::export]
pub fn route_opened(route: String) {
    emit(PhoneEvent::OpenRoute(route));
}
