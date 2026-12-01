//! The live phone: once the Kotlin side has opened the process's one `App`
//! and recorded how the shell signs in, the placeholder state is replaced by
//! one driven by a `systemprompt_ui_phone::Client` over that same `App`,
//! and the activity's events (a scanned code, dictation, a push token or
//! permission, a notification's route) are taken from then on, each frame,
//! into the state's own inputs.
//!
//! Until then each poll asks again a moment later, as the feed this replaces
//! waited for the session. Events the activity raises meanwhile wait in the
//! binding library, which hands them over in order once the sink is set.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use systemprompt_mobile_app::phone::{self as bridge, PhoneEvent};
use systemprompt_ui_components::theme::rune::{Tx, Waker};
use systemprompt_ui_phone::{
    Client, DevicePlatform, DictationReport, DictationStop, PhoneState, PushPermission,
};

use crate::device::AndroidDevice;

// Why: the length of Android's own IME show animation (`InsetsController`'s
// synced IME duration); the platform reports the inset, not its motion.
const IME_DURATION: f32 = 0.285;
const OPEN_WAIT: Duration = Duration::from_millis(100);

static WAKER: Mutex<Option<Waker>> = Mutex::new(None);
static EVENTS: Mutex<Vec<PhoneEvent>> = Mutex::new(Vec::new());

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn keep_waker(waker: Waker) {
    *locked(&WAKER) = Some(waker);
}

pub(crate) fn wake() {
    let waker = locked(&WAKER).clone();
    if let Some(wake) = waker {
        wake();
    }
}

// Why: true on the frame the live state replaced the placeholder.
pub fn attach(state: &mut PhoneState, tx: &mut Tx) -> bool {
    if state.client().is_some() {
        return false;
    }
    let (Some(app), Some(options)) = (bridge::app(), bridge::sign_in_options()) else {
        tx.wake_after(OPEN_WAIT);
        return false;
    };
    let platform: Arc<dyn DevicePlatform> = Arc::new(AndroidDevice::open());
    let client = Client::new(app, platform, options);
    if let Some(waker) = locked(&WAKER).clone() {
        client.set_waker(waker);
    }
    let mut live = PhoneState::new(state.viewport, client);
    live.set_reduced_motion(state.reduced_motion);
    live.set_keyboard_duration(IME_DURATION);
    *state = live;
    bridge::deliver_to(|event| {
        locked(&EVENTS).push(event);
        wake();
    });
    true
}

// Why: true when the activity sent anything since the last frame.
pub fn receive(state: &mut PhoneState) -> bool {
    let events = std::mem::take(&mut *locked(&EVENTS));
    let any = !events.is_empty();
    for event in events {
        apply(state, event);
    }
    any
}

fn apply(state: &mut PhoneState, event: PhoneEvent) {
    match event {
        // Why: the shell's client opens and watches its own sign-in on the
        // shared `App`; Kotlin opening one changes nothing the shell draws.
        PhoneEvent::SignInOpened => {},
        PhoneEvent::PairingCode(Some(code)) => state.pairing_scanned(code),
        // Why: the scan was closed without a code; the code is typed instead.
        PhoneEvent::PairingCode(None) => state.type_pairing_code(),
        PhoneEvent::CameraRefused => state.pairing_refused(),
        PhoneEvent::Dictation(report) => state.dictation(dictation(report)),
        PhoneEvent::PushToken(Some(token)) => state.push_token(token),
        PhoneEvent::PushToken(None) => {
            eprintln!("systemprompt-ui: no push token: this build links no push provider");
        },
        PhoneEvent::PushPermission(permission) => state.push_permission(push(permission)),
        PhoneEvent::OpenRoute(route) => {
            if !state.open_route(&route) {
                eprintln!("systemprompt-ui: the route {route:?} names nothing open now");
            }
        },
    }
}

fn dictation(report: bridge::DictationReport) -> DictationReport {
    match report {
        bridge::DictationReport::Listening { heard } => DictationReport::Listening { heard },
        bridge::DictationReport::Heard { words } => DictationReport::Heard { words },
        bridge::DictationReport::Stopped { reason } => DictationReport::Stopped {
            reason: match reason {
                bridge::DictationStop::NothingHeard => DictationStop::NothingHeard,
                bridge::DictationStop::NotAvailable => DictationStop::NotAvailable,
                bridge::DictationStop::NoPermission => DictationStop::NoPermission,
            },
        },
    }
}

const fn push(permission: bridge::PushPermission) -> PushPermission {
    match permission {
        bridge::PushPermission::Granted => PushPermission::Granted,
        bridge::PushPermission::NotAsked => PushPermission::NotAsked,
        bridge::PushPermission::Denied => PushPermission::Denied,
    }
}
