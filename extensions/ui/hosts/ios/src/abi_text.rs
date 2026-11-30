//! The C ABI's text input: what the Swift shell's `UITextInput` responder
//! receives from the keyboard, passed to the focused field (see `text`).

use std::ffi::c_char;

use crate::abi::{SpHost, text_in, with};
use crate::host::Input;

/// # Safety
/// `host` is a live host; `text` a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_insert_text(host: *mut SpHost, text: *const c_char) {
    let text = text_in(text);
    with(host, (), |driver| driver.input(Input::Insert(text)));
}

/// # Safety
/// `host` is a live host.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_delete_backward(host: *mut SpHost) {
    with(host, (), |driver| driver.input(Input::DeleteBackward));
}

/// The input method's composition; `location` and `length` select inside
/// `text` in UTF-16 units. Empty text ends the composition.
///
/// # Safety
/// `host` is a live host; `text` a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_set_marked_text(
    host: *mut SpHost,
    text: *const c_char,
    location: u32,
    length: u32,
) {
    let text = text_in(text);
    let selected = (location as usize, length as usize);
    with(host, (), |driver| {
        driver.input(Input::Marked { text, selected })
    });
}

/// # Safety
/// `host` is a live host.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_unmark_text(host: *mut SpHost) {
    with(host, (), |driver| driver.input(Input::Unmark));
}

/// # Safety
/// `host` is a live host; `text` a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_paste(host: *mut SpHost, text: *const c_char) {
    let text = text_in(text);
    with(host, (), |driver| driver.input(Input::Paste(text)));
}
