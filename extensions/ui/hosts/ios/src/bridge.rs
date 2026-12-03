//! The device's half of the phone's requests that answer later, between the
//! phone state and the Swift shell.
//!
//! What the phone asks for (a push token, a pairing scan, dictation, the
//! notification permission or settings, a file to pick) waits as request bits
//! the shell takes after each frame (`sp_ui_phone_take_requests`); what the
//! device answers (a token, a scanned code or a refused camera, dictation's
//! report, the notification permission, a route a tapped notification names,
//! reduced motion, a picked file or how the pick ended, `crate::files`) waits
//! here until the phone state's next poll ([`deliver`]). The
//! theme the phone draws in goes the other way (`sp_ui_phone_theme`), so the
//! status bar, the keyboard and the system's own sheets follow it.

use std::ffi::c_char;
use std::sync::Mutex;
use std::sync::atomic::{AtomicI8, AtomicU32, Ordering};
use std::time::{Duration, Instant};

use systemprompt_ui_phone::PhoneState;
use systemprompt_ui_phone::platform::{
    DictationReport, DictationStop, PickRefusal, PushPermission,
};
use systemprompt_ui_phone::state::drive::PickedFile;

use crate::abi::text_in;

pub const REQUEST_PUSH_TOKEN: u32 = 1;
pub const REQUEST_PAIRING_SCAN: u32 = 1 << 1;
pub const REQUEST_DICTATION_START: u32 = 1 << 2;
pub const REQUEST_DICTATION_STOP: u32 = 1 << 3;
pub const REQUEST_PUSH_PERMISSION: u32 = 1 << 4;
pub const REQUEST_NOTIFICATION_SETTINGS: u32 = 1 << 5;
pub const REQUEST_FILE_PICK: u32 = 1 << 6;

// Why: a route a notification names can arrive before the session is
// restored (a cold launch from the tap); it waits that long for the phone to
// open it and is then dropped, so a sign-in much later is not thrown to it.
// Polls run only on frames, so a count of polls is no measure of time.
const ROUTE_WAIT: Duration = Duration::from_secs(20);

static REQUESTS: AtomicU32 = AtomicU32::new(0);
static THEME: AtomicI8 = AtomicI8::new(-1);
static ANSWERS: Mutex<Vec<Answer>> = Mutex::new(Vec::new());
static PENDING_ROUTE: Mutex<Option<(String, Instant)>> = Mutex::new(None);

/// One answer from the device, held for the next poll.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    PushToken(String),
    Scanned(String),
    ScanRefused,
    // Why: the scanner closed with no code and no refusal (cancelled).
    ScanClosed,
    Dictation(DictationReport),
    PushPermission(PushPermission),
    Route(String),
    ReducedMotion(bool),
    File(PickedFile),
    // Why: the picker closed with nothing chosen.
    FileClosed,
    FileRefused(PickRefusal),
}

pub fn request(bit: u32) {
    REQUESTS.fetch_or(bit, Ordering::AcqRel);
}

pub fn answer(answer: Answer) {
    if let Ok(mut answers) = ANSWERS.lock() {
        answers.push(answer);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn sp_ui_phone_take_requests() -> u32 {
    REQUESTS.swap(0, Ordering::AcqRel)
}

#[unsafe(no_mangle)]
pub extern "C" fn sp_ui_phone_theme() -> i8 {
    THEME.load(Ordering::Acquire)
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_phone_push_token(token: *const c_char) {
    let token = text_in(token);
    if !token.is_empty() {
        answer(Answer::PushToken(token));
    }
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_phone_pairing_scanned(code: *const c_char) {
    let code = text_in(code).trim().to_owned();
    answer(if code.is_empty() {
        Answer::ScanRefused
    } else {
        Answer::Scanned(code)
    });
}

// Why: the scanner ended without a code: `refused` when the camera was
// refused or there is none, otherwise the person closed it.
#[unsafe(no_mangle)]
pub extern "C" fn sp_ui_phone_pairing_closed(refused: bool) {
    answer(if refused {
        Answer::ScanRefused
    } else {
        Answer::ScanClosed
    });
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_phone_dictation(kind: u8, text: *const c_char) {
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
        4 => DictationReport::Stopped {
            reason: DictationStop::NoPermission,
        },
        // Why: a kind this library does not know says nothing it can trust.
        _ => {
            tracing::warn!(kind, "an unknown dictation report");
            return;
        },
    };
    answer(Answer::Dictation(report));
}

#[unsafe(no_mangle)]
pub extern "C" fn sp_ui_phone_push_permission(permission: u8) {
    answer(Answer::PushPermission(match permission {
        0 => PushPermission::Granted,
        1 => PushPermission::NotAsked,
        _ => PushPermission::Denied,
    }));
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_phone_open_route(route: *const c_char) {
    let route = text_in(route);
    if !route.trim().is_empty() {
        answer(Answer::Route(route));
    }
}

pub fn note_reduced_motion(reduced: bool) {
    answer(Answer::ReducedMotion(reduced));
}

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
            Answer::ScanClosed => state.type_pairing_code(),
            Answer::Dictation(report) => state.dictation(report),
            Answer::PushPermission(permission) => state.push_permission(permission),
            Answer::ReducedMotion(reduced) => state.set_reduced_motion(reduced),
            Answer::File(file) => state.file_picked(Some(file)),
            Answer::FileClosed => state.file_picked(None),
            Answer::FileRefused(refusal) => state.file_refused(refusal),
            Answer::Route(route) => {
                if let Ok(mut pending) = PENDING_ROUTE.lock() {
                    *pending = Some((route, Instant::now() + ROUTE_WAIT));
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
    let Some((route, deadline)) = pending.take() else {
        return false;
    };
    if state.open_route(&route) {
        return true;
    }
    if Instant::now() < deadline {
        *pending = Some((route, deadline));
    }
    false
}

pub fn note_theme(state: &PhoneState) {
    THEME.store(state.dark.map_or(-1, i8::from), Ordering::Release);
}
