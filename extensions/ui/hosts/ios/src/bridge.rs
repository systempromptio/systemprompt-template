//! The device's half of the phone's requests that answer later, between the
//! phone state and the Swift shell. What the phone asks for (a push token, a
//! pairing scan, dictation, the notification permission or settings) waits as
//! request bits the shell takes after each frame
//! (`sp_ui_phone_take_requests`); what the device answers (a token, a
//! scanned code or a refused camera, dictation's report, the notification
//! permission, a route a tapped notification names, reduced motion) waits
//! here until the phone state's next poll ([`deliver`]). The theme the phone
//! draws in goes the other way (`sp_ui_phone_theme`), so the status bar, the
//! keyboard and the system's own sheets follow it.

use std::ffi::c_char;
use std::sync::Mutex;
use std::sync::atomic::{AtomicI8, AtomicU32, Ordering};

use systemprompt_ui_phone::PhoneState;
use systemprompt_ui_phone::platform::{DictationReport, DictationStop, PushPermission};

use crate::abi::text_in;

/// The phone asked for the device's push token.
pub const REQUEST_PUSH_TOKEN: u32 = 1;
/// The phone asked the camera to read a pairing code.
pub const REQUEST_PAIRING_SCAN: u32 = 1 << 1;
/// The phone asked to start dictation into the composer.
pub const REQUEST_DICTATION_START: u32 = 1 << 2;
/// The phone asked to stop dictation.
pub const REQUEST_DICTATION_STOP: u32 = 1 << 3;
/// The phone asked whether it may post notifications.
pub const REQUEST_PUSH_PERMISSION: u32 = 1 << 4;
/// The phone asked to open the system's notification settings for the app.
pub const REQUEST_NOTIFICATION_SETTINGS: u32 = 1 << 5;

// Why: a route a notification names can arrive before the session is
// restored (a cold launch from the tap); it is retried on that many polls.
const ROUTE_TRIES: u32 = 600;

static REQUESTS: AtomicU32 = AtomicU32::new(0);
static THEME: AtomicI8 = AtomicI8::new(-1);
static ANSWERS: Mutex<Vec<Answer>> = Mutex::new(Vec::new());
static PENDING_ROUTE: Mutex<Option<(String, u32)>> = Mutex::new(None);

/// One answer from the device, held for the next poll.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    PushToken(String),
    Scanned(String),
    ScanRefused,
    Dictation(DictationReport),
    PushPermission(PushPermission),
    Route(String),
    ReducedMotion(bool),
}

/// Records a request for the shell to serve after the next frame.
pub fn request(bit: u32) {
    REQUESTS.fetch_or(bit, Ordering::AcqRel);
}

/// Holds an answer for the next poll.
pub fn answer(answer: Answer) {
    if let Ok(mut answers) = ANSWERS.lock() {
        answers.push(answer);
    }
}

/// The requests since the last call, as `REQUEST_*` bits.
#[unsafe(no_mangle)]
pub extern "C" fn sp_ui_phone_take_requests() -> u32 {
    REQUESTS.swap(0, Ordering::AcqRel)
}

/// The theme the phone draws in: -1 when it follows the system, 0 light, 1
/// dark.
#[unsafe(no_mangle)]
pub extern "C" fn sp_ui_phone_theme() -> i8 {
    THEME.load(Ordering::Acquire)
}

/// The device's push token, as the lowercase hexadecimal APNs issues.
///
/// # Safety
/// `token` is a NUL-terminated string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_phone_push_token(token: *const c_char) {
    let token = text_in(token);
    if !token.is_empty() {
        answer(Answer::PushToken(token));
    }
}

/// The camera read `code` for the pairing step; null or empty when the
/// camera was refused or the device has none, so the code is typed.
///
/// # Safety
/// `code` is a NUL-terminated string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_phone_pairing_scanned(code: *const c_char) {
    let code = text_in(code).trim().to_owned();
    answer(if code.is_empty() {
        Answer::ScanRefused
    } else {
        Answer::Scanned(code)
    });
}

/// What dictation reports: `kind` 0 the words so far (`text`), 1 the words
/// it settled on (`text`), 2 stopped with nothing heard, 3 stopped because
/// the device cannot listen, 4 stopped without the permission.
///
/// # Safety
/// `text` is a NUL-terminated string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_phone_dictation(kind: u8, text: *const c_char) {
    let text = text_in(text);
    let report = match kind {
        0 => DictationReport::Listening { heard: text },
        1 => DictationReport::Heard { words: text },
        2 => DictationReport::Stopped {
            reason: DictationStop::NothingHeard,
        },
        3 => DictationReport::Stopped {
            reason: DictationStop::NotAvailable,
        },
        _ => DictationReport::Stopped {
            reason: DictationStop::NoPermission,
        },
    };
    answer(Answer::Dictation(report));
}

/// Whether the app may post notifications: 0 granted, 1 not asked yet, 2
/// denied.
#[unsafe(no_mangle)]
pub extern "C" fn sp_ui_phone_push_permission(permission: u8) {
    answer(Answer::PushPermission(match permission {
        0 => PushPermission::Granted,
        1 => PushPermission::NotAsked,
        _ => PushPermission::Denied,
    }));
}

/// A route a tapped notification or a link names (`inbox/notification/<id>`,
/// `approvals`, `runs/run/<id>`, ...).
///
/// # Safety
/// `route` is a NUL-terminated string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_phone_open_route(route: *const c_char) {
    let route = text_in(route);
    if !route.trim().is_empty() {
        answer(Answer::Route(route));
    }
}

/// The device's reduced-motion setting, as the phone state takes it.
pub fn note_reduced_motion(reduced: bool) {
    answer(Answer::ReducedMotion(reduced));
}

/// Hands the held answers to the phone state; true when there were any.
pub fn deliver(state: &mut PhoneState) -> bool {
    let answers = ANSWERS
        .lock()
        .map(|mut a| std::mem::take(&mut *a))
        .unwrap_or_default();
    let any = !answers.is_empty();
    for answer in answers {
        match answer {
            Answer::PushToken(token) => state.push_token(token),
            Answer::Scanned(code) => state.pairing_scanned(code),
            Answer::ScanRefused => state.pairing_refused(),
            Answer::Dictation(report) => state.dictation(report),
            Answer::PushPermission(permission) => state.push_permission(permission),
            Answer::ReducedMotion(reduced) => state.set_reduced_motion(reduced),
            Answer::Route(route) => {
                if let Ok(mut pending) = PENDING_ROUTE.lock() {
                    *pending = Some((route, ROUTE_TRIES));
                }
            },
        }
    }
    open_pending_route(state) || any
}

fn open_pending_route(state: &mut PhoneState) -> bool {
    let Ok(mut pending) = PENDING_ROUTE.lock() else {
        return false;
    };
    let Some((route, tries)) = pending.take() else {
        return false;
    };
    if state.open_route(&route) {
        return true;
    }
    if tries > 1 {
        *pending = Some((route, tries - 1));
    }
    false
}

/// Keeps the theme the phone draws in for the shell; call after each poll.
pub fn note_theme(state: &PhoneState) {
    THEME.store(state.dark.map_or(-1, i8::from), Ordering::Release);
}
