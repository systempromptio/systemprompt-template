//! [`AndroidDevice`]: the phone shell's device services on Android.
//!
//! The camera scan, dictation, the push token and permission, the
//! notification settings and the Custom Tab an address opens in are the
//! activity's (`HostServices` in Kotlin, installed through the binding
//! library's `install_phone_services`). An address to open before those
//! services exist, and a haptic, are asked for on whichever thread the shell
//! or its client is on, so they wait here and the next frame's poll hands
//! them to Rune's `Tx`, which opens the address in the system's browser and
//! plays the haptic through `View.performHapticFeedback`.
//!
//! What the shell keeps (the last instance address and the preferences) is
//! sealed under a Keystore key of its own and kept in core's sealed-file store
//! (`systemprompt_mobile::platform::DeviceSlice`), the store core keeps the
//! credential in; it is never written in the clear. Off Android (the host's
//! own tests) there is no store and nothing is kept.

use std::sync::{Mutex, MutexGuard, PoisonError};

use systemprompt_mobile_app::phone as bridge;
use systemprompt_ui_components::theme::rune::{Haptic, HapticOutcome, ImpactStrength, Tx};
use systemprompt_ui_phone::{DevicePlatform, HapticKind};

// Why: the shell's own Keystore key and store service, apart from the
// credential vault's, so neither can read or replace the other's entries.
#[cfg(target_os = "android")]
const STORE_KEY: &str = "io.systemprompt.mobile.shell";
#[cfg(target_os = "android")]
const STORE_SERVICE: &str = "io.systemprompt.mobile.shell";

static URLS: Mutex<Vec<String>> = Mutex::new(Vec::new());
static HAPTICS: Mutex<Vec<HapticKind>> = Mutex::new(Vec::new());

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

// Why: core's sealed store on Android; elsewhere (the host's own tests)
// there is none, so the slot is always empty.
#[cfg(target_os = "android")]
type Sealed = systemprompt_mobile::platform::DeviceSlice;
#[cfg(not(target_os = "android"))]
#[derive(Debug)]
enum Sealed {}

#[cfg(target_os = "android")]
fn open_sealed() -> Option<Sealed> {
    Sealed::open(STORE_KEY)
        .inspect_err(|error| tracing::warn!(%error, "no sealed store"))
        .ok()
}

#[cfg(not(target_os = "android"))]
const fn open_sealed() -> Option<Sealed> {
    None
}

#[cfg(target_os = "android")]
fn load(sealed: &Sealed, key: &str) -> Option<String> {
    let opened = sealed.credentials().load(STORE_SERVICE, key).ok()??;
    String::from_utf8(opened.to_vec()).ok()
}

#[cfg(target_os = "android")]
fn store(sealed: &Sealed, key: &str, value: &str) -> bool {
    sealed
        .credentials()
        .store(STORE_SERVICE, key, value.as_bytes())
        .is_ok()
}

#[cfg(target_os = "android")]
fn delete(sealed: &Sealed, key: &str) {
    if sealed.credentials().delete(STORE_SERVICE, key).is_err() {
        tracing::warn!(key, "a key could not be removed from the sealed store");
    }
}

#[cfg(not(target_os = "android"))]
#[expect(
    clippy::uninhabited_references,
    reason = "the off-Android stubs are unreachable by construction"
)]
const fn load(sealed: &Sealed, _key: &str) -> Option<String> {
    match *sealed {}
}

#[cfg(not(target_os = "android"))]
#[expect(
    clippy::uninhabited_references,
    reason = "the off-Android stubs are unreachable by construction"
)]
const fn store(sealed: &Sealed, _key: &str, _value: &str) -> bool {
    match *sealed {}
}

#[cfg(not(target_os = "android"))]
#[expect(
    clippy::uninhabited_references,
    reason = "the off-Android stubs are unreachable by construction"
)]
const fn delete(sealed: &Sealed, _key: &str) {
    match *sealed {}
}

/// The phone as the shell sees it on Android.
#[derive(Debug)]
pub struct AndroidDevice {
    sealed: Option<Sealed>,
}

impl AndroidDevice {
    // Why: the store needs core's platform start-up, which the application
    // class ran before the activity made its view; without it nothing is kept.
    #[must_use]
    #[cfg_attr(
        not(target_os = "android"),
        expect(
            clippy::missing_const_for_fn,
            reason = "opening the store is not const on Android"
        )
    )]
    pub fn open() -> Self {
        Self {
            sealed: open_sealed(),
        }
    }
}

fn services(ask: &str) -> Option<std::sync::Arc<dyn bridge::PhoneServices>> {
    let services = bridge::services();
    if services.is_none() {
        tracing::warn!(ask, "no platform services");
    }
    services
}

impl DevicePlatform for AndroidDevice {
    fn read_secret(&self, key: &str) -> Option<String> {
        self.sealed.as_ref().and_then(|sealed| load(sealed, key))
    }

    fn write_secret(&self, key: &str, value: &str) -> bool {
        self.sealed
            .as_ref()
            .is_some_and(|sealed| store(sealed, key, value))
    }

    fn delete_secret(&self, key: &str) {
        if let Some(sealed) = &self.sealed {
            delete(sealed, key);
        }
    }

    fn request_push_token(&self) {
        if let Some(s) = services("fetch a push token") {
            s.request_push_token();
        }
    }

    fn request_pairing_scan(&self) {
        if let Some(s) = services("scan a pairing code") {
            s.scan_pairing_code();
        }
    }

    // Why: the activity opens the browser sign-in in a Custom Tab; Rune's
    // plain view intent is only the fallback before services are installed.
    fn open_url(&self, url: &str) {
        if let Some(s) = bridge::services() {
            s.open_url(url.to_owned());
            return;
        }
        locked(&URLS).push(url.to_owned());
        crate::live::wake();
    }

    fn haptic(&self, kind: HapticKind) {
        locked(&HAPTICS).push(kind);
        crate::live::wake();
    }

    fn start_dictation(&self) {
        if let Some(s) = services("start dictation") {
            s.start_dictation();
        }
    }

    fn stop_dictation(&self) {
        if let Some(s) = services("stop dictation") {
            s.stop_dictation();
        }
    }

    fn request_push_permission(&self) {
        if let Some(s) = services("ask to post notifications") {
            s.request_push_permission();
        }
    }

    fn open_notification_settings(&self) {
        if let Some(s) = services("open the notification settings") {
            s.open_notification_settings();
        }
    }
}

// Why: a decision that went through is a success, a denial a warning, a
// refused action an error, and the step that confirms a widening a rigid
// tap, as on iOS.
const fn haptic(kind: HapticKind) -> Haptic {
    match kind {
        HapticKind::Commit => Haptic::Notify(HapticOutcome::Success),
        HapticKind::Deny => Haptic::Notify(HapticOutcome::Warning),
        HapticKind::Refused => Haptic::Notify(HapticOutcome::Error),
        HapticKind::Snap => Haptic::Impact(ImpactStrength::Rigid),
    }
}

// Why: hands what the shell asked for since the last frame to Rune, which
// carries it out once the frame is done.
pub fn flush(tx: &mut Tx) {
    let urls = std::mem::take(&mut *locked(&URLS));
    for url in urls {
        if let Err(error) = tx.open_url(&url) {
            tracing::warn!(?error, "the address could not be opened");
        }
    }
    let haptics = std::mem::take(&mut *locked(&HAPTICS));
    for kind in haptics {
        tx.haptic(haptic(kind));
    }
}
