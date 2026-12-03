//! The file picker's answers from the Swift shell: a file's name, type and
//! bytes, or how the pick ended without one.
//!
//! The shell asks [`sp_ui_phone_file_limit`] before it reads anything, so a
//! file over the ceiling is refused by its size alone; the bytes that do
//! cross are held to the same ceiling here.

use std::ffi::c_char;

use systemprompt_ui_phone::platform::{LARGEST_PICK, PickRefusal};
use systemprompt_ui_phone::state::drive::PickedFile;

use crate::abi::text_in;
use crate::bridge::{Answer, answer};

const UNTYPED: &str = "application/octet-stream";

pub const PICK_CLOSED: u8 = 0;
pub const PICK_TOO_LARGE: u8 = 1;

#[must_use]
pub fn picked(name: &str, mime: &str, bytes: &[u8]) -> Answer {
    let name = name.trim();
    if bytes.len() > LARGEST_PICK {
        return Answer::FileRefused(PickRefusal::TooLarge);
    }
    if name.is_empty() {
        return Answer::FileRefused(PickRefusal::Unread);
    }
    let mime = Some(mime.trim()).filter(|mime| !mime.is_empty());
    Answer::File(PickedFile {
        name: name.to_owned(),
        mime: mime.unwrap_or(UNTYPED).to_owned(),
        bytes: bytes.to_vec(),
    })
}

#[must_use]
pub const fn ended(reason: u8) -> Answer {
    match reason {
        PICK_CLOSED => Answer::FileClosed,
        PICK_TOO_LARGE => Answer::FileRefused(PickRefusal::TooLarge),
        _ => Answer::FileRefused(PickRefusal::Unread),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn sp_ui_phone_file_limit() -> u64 {
    u64::try_from(LARGEST_PICK).unwrap_or(u64::MAX)
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_phone_file_picked(
    name: *const c_char,
    mime: *const c_char,
    bytes: *const u8,
    len: usize,
) {
    let bytes = if bytes.is_null() {
        &[]
    } else {
        // SAFETY: the caller passes `len` readable bytes that outlive the call.
        unsafe { std::slice::from_raw_parts(bytes, len) }
    };
    answer(picked(&text_in(name), &text_in(mime), bytes));
}

// Why: the pick ended with no file: 0 the picker was closed, 1 the file is
// over the limit, anything else it could not be read.
#[unsafe(no_mangle)]
pub extern "C" fn sp_ui_phone_file_pick_ended(reason: u8) {
    answer(ended(reason));
}
