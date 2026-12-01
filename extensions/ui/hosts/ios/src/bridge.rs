//! The device's half of the phone's requests that answer later, between the
//! phone state and the Swift shell. What the phone asks for (a push token, a
//! pairing scan, dictation) waits as request bits the shell takes after each
//! frame (`sp_ui_phone_take_requests`); what the device answers (a token, a
//! scanned code, the words dictation heard, a tapped notification) waits here
//! until the phone state's next poll ([`deliver`]). The theme the phone draws
//! in goes the other way (`sp_ui_phone_theme`), so the status bar, the
//! keyboard and the system's own sheets follow it.

use std::ffi::c_char;
use std::sync::Mutex;
use std::sync::atomic::{AtomicI8, AtomicU32, Ordering};

use systemprompt_ui_phone::{Destination, PhoneState};

use crate::abi::text_in;

/// The phone asked for the device's push token.
pub const REQUEST_PUSH_TOKEN: u32 = 1;
/// The phone asked the camera to read a pairing code.
pub const REQUEST_PAIRING_SCAN: u32 = 1 << 1;
/// The phone asked to start or stop dictation into the composer.
pub const REQUEST_DICTATION: u32 = 1 << 2;

static REQUESTS: AtomicU32 = AtomicU32::new(0);
static THEME: AtomicI8 = AtomicI8::new(-1);
static ANSWERS: Mutex<Vec<Answer>> = Mutex::new(Vec::new());
static DICTATION_BEFORE: Mutex<Option<String>> = Mutex::new(None);

/// One answer from the device, held for the next poll.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    PushToken(String),
    Scanned(String),
    Heard { text: String, done: bool },
    NotificationOpened { id: String, category: String },
}

/// Records a request for the shell to serve after the next frame.
pub fn request(bit: u32) {
    if bit == REQUEST_DICTATION
        && let Ok(mut before) = DICTATION_BEFORE.lock()
    {
        *before = None;
    }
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

/// The camera read `code` for the pairing step.
///
/// # Safety
/// `code` is a NUL-terminated string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_phone_pairing_scanned(code: *const c_char) {
    let code = text_in(code).trim().to_owned();
    if !code.is_empty() {
        answer(Answer::Scanned(code));
    }
}

/// Dictation heard `text` so far; `done` when it stopped listening.
///
/// # Safety
/// `text` is a NUL-terminated string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_phone_dictated(text: *const c_char, done: bool) {
    answer(Answer::Heard {
        text: text_in(text),
        done,
    });
}

/// The person tapped a notification carrying `id` (its `notification_id`)
/// and `category` (`approval` or `notification`).
///
/// # Safety
/// Each argument is a NUL-terminated string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_phone_notification_opened(
    id: *const c_char,
    category: *const c_char,
) {
    answer(Answer::NotificationOpened {
        id: text_in(id),
        category: text_in(category),
    });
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
            Answer::Heard { text, done } => heard(state, &text, done),
            Answer::NotificationOpened { id, category } => opened(state, id, &category),
        }
    }
    any
}

fn heard(state: &mut PhoneState, text: &str, done: bool) {
    let Ok(mut before) = DICTATION_BEFORE.lock() else {
        return;
    };
    let start = before
        .get_or_insert_with(|| state.composer.text.clone())
        .clone();
    state.dictated(&start, text);
    if done {
        *before = None;
    }
}

fn opened(state: &mut PhoneState, id: String, category: &str) {
    if category == "approval" {
        state.go(Destination::Approvals);
        return;
    }
    state.go(Destination::Inbox);
    if !id.is_empty() {
        state.open_notification(id);
    }
}

/// Keeps the theme the phone draws in for the shell; call after each poll.
pub fn note_theme(state: &PhoneState) {
    THEME.store(state.dark.map_or(-1, i8::from), Ordering::Release);
}
