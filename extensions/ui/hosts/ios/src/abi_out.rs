//! The C ABI's queries and settings: focus and the focused field for the
//! text responder, the accessibility list and its actions for `VoiceOver`,
//! system settings in, and haptics and URL requests out.

use std::ffi::c_char;

use crate::a11y::Act;
use crate::abi::{SpHost, text_in, text_out, with};
use crate::host::Setting;
use crate::keyboard::KeyboardMotion;

#[repr(C)]
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct SpRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl From<[f32; 4]> for SpRect {
    fn from([x, y, width, height]: [f32; 4]) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_focus_key(host: *mut SpHost) -> *mut c_char {
    with(host, None, |driver| driver.focus().0.key.clone())
        .map_or(std::ptr::null_mut(), |key| text_out(&key))
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_focused_text(
    host: *mut SpHost,
    selection: *mut u32,
) -> *mut c_char {
    let Some(field) = with(host, None, |driver| driver.field()) else {
        return std::ptr::null_mut();
    };
    if !selection.is_null() {
        let [start, end] = field
            .selection
            .map(|v| u32::try_from(v).unwrap_or(u32::MAX));
        // SAFETY: the caller passes room for two `u32` values.
        unsafe {
            selection.write(start);
            selection.add(1).write(end);
        }
    }
    field
        .text
        .map_or(std::ptr::null_mut(), |text| text_out(&text))
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_focus_rects(
    host: *mut SpHost,
    field: *mut SpRect,
    caret: *mut SpRect,
) -> bool {
    let Some(found) = with(host, None, |driver| driver.field()) else {
        return false;
    };
    // SAFETY: the caller passes writable rects or null.
    unsafe {
        if let Some(out) = field.as_mut() {
            *out = found.rect.into();
        }
        if let Some(out) = caret.as_mut() {
            *out = found.caret.map(SpRect::from).unwrap_or_default();
        }
    }
    true
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_a11y_snapshot(
    host: *mut SpHost,
    changed: *mut bool,
) -> *mut c_char {
    let (json, moved) = with(host, (String::from("{}"), false), |driver| {
        driver.accessibility()
    });
    // SAFETY: the caller passes a writable bool or null.
    if let Some(out) = unsafe { changed.as_mut() } {
        *out = moved;
    }
    text_out(&json)
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_a11y_action(
    host: *mut SpHost,
    index: u32,
    action: u8,
    value: *const c_char,
) -> bool {
    let act = match action {
        0 => Act::Activate,
        1 => Act::Focus,
        2 => Act::Increment,
        3 => Act::Decrement,
        4 => Act::SetValue(text_in(value)),
        5 => Act::ScrollIntoView,
        _ => return false,
    };
    with(host, false, |driver| {
        driver.accessibility_action(index as usize, act)
    })
}

fn setting(host: *mut SpHost, setting: Setting) {
    with(host, (), |driver| driver.setting(setting));
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_set_dark(host: *mut SpHost, dark: bool) {
    setting(host, Setting::Dark(dark));
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_set_reduced_motion(host: *mut SpHost, reduced: bool) {
    setting(host, Setting::ReducedMotion(reduced));
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_set_safe_area(
    host: *mut SpHost,
    top: f32,
    right: f32,
    bottom: f32,
    left: f32,
) {
    setting(host, Setting::SafeArea([top, right, bottom, left]));
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_set_keyboard_inset(host: *mut SpHost, points: f32) {
    setting(host, Setting::KeyboardInset(points));
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_set_keyboard_motion(
    host: *mut SpHost,
    duration: f64,
    curve: i64,
) {
    setting(
        host,
        Setting::KeyboardMotion(KeyboardMotion::from_uikit(duration, curve)),
    );
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_keyboard_motion(
    host: *mut SpHost,
    duration: *mut f64,
    curve: *mut i64,
) -> bool {
    let Some(motion) = with(host, None, |driver| driver.keyboard_motion()) else {
        return false;
    };
    let raw = motion.curve.uikit_raw();
    // SAFETY: the caller passes writable memory or null for each.
    unsafe {
        if let Some(out) = duration.as_mut() {
            *out = motion.duration;
        }
        if let Some(out) = curve.as_mut() {
            *out = raw;
        }
    }
    true
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_take_haptics(
    host: *mut SpHost,
    out: *mut u8,
    capacity: u32,
) -> u32 {
    if out.is_null() {
        return 0;
    }
    let codes = with(host, Vec::new(), |driver| driver.take_haptics());
    let n = codes.len().min(capacity as usize);
    // SAFETY: `out` has room for `capacity` bytes and `n` does not exceed it.
    unsafe { std::ptr::copy_nonoverlapping(codes.as_ptr(), out, n) };
    u32::try_from(n).unwrap_or(0)
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn sp_ui_take_urls(host: *mut SpHost) -> *mut c_char {
    let urls = with(host, Vec::new(), |driver| driver.take_urls());
    if urls.is_empty() {
        return std::ptr::null_mut();
    }
    text_out(&urls.join("\n"))
}
