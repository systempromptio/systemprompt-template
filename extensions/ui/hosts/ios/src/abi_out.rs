//! The C ABI's queries and settings: focus and the focused field for the
//! text responder, the accessibility list and its actions for VoiceOver,
//! system settings in, and haptics and URL requests out.

use std::ffi::c_char;

use crate::a11y::Act;
use crate::abi::{SpHost, text_in, text_out, with};
use crate::host::Setting;
use crate::keyboard::KeyboardMotion;

#[repr(C)]
#[derive(Debug, Default, Clone, Copy)]
pub struct SpRect {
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

/// The focused element's key, or null when nothing keyed has focus.
///
/// # Safety
/// `host` is a live host.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_focus_key(host: *mut SpHost) -> *mut c_char {
    with(host, None, |driver| driver.focus().0.key.clone()).map_or(std::ptr::null_mut(), text_out)
}

/// The focused field's text (null for none or a secure field) with its
/// selection in UTF-16 units written to `selection` (two values).
///
/// # Safety
/// `host` is a live host; `selection` is null or writable for two `u32`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_focused_text(host: *mut SpHost, selection: *mut u32) -> *mut c_char {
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
    field.text.map_or(std::ptr::null_mut(), text_out)
}

/// The focused element's rectangle and caret in view points; false when
/// nothing has focus. A field without a caret reports a zero caret.
///
/// # Safety
/// `host` is a live host; `field` and `caret` are null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_focus_rects(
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

/// The accessibility list as JSON (`{"generation", "items"}`), rebuilt now;
/// `changed` says whether it differs from the last one returned.
///
/// # Safety
/// `host` is a live host; `changed` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_a11y_snapshot(host: *mut SpHost, changed: *mut bool) -> *mut c_char {
    let (json, moved) = with(host, (String::from("{}"), false), |driver| {
        driver.accessibility()
    });
    // SAFETY: the caller passes a writable bool or null.
    if let Some(out) = unsafe { changed.as_mut() } {
        *out = moved;
    }
    text_out(json)
}

/// Runs a VoiceOver action on item `index` of the last snapshot: 0 activate,
/// 1 focus, 2 increment, 3 decrement, 4 set value (`value`), 5 scroll into
/// view. True when Rune took it; the next frame applies it.
///
/// # Safety
/// `host` is a live host; `value` is null or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_a11y_action(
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

/// # Safety
/// `host` is a live host.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_set_dark(host: *mut SpHost, dark: bool) {
    setting(host, Setting::Dark(dark));
}

/// # Safety
/// `host` is a live host.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_set_reduced_motion(host: *mut SpHost, reduced: bool) {
    setting(host, Setting::ReducedMotion(reduced));
}

/// The view's safe area in points.
///
/// # Safety
/// `host` is a live host.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_set_safe_area(
    host: *mut SpHost,
    top: f32,
    right: f32,
    bottom: f32,
    left: f32,
) {
    setting(host, Setting::SafeArea([top, right, bottom, left]));
}

/// How far the on-screen keyboard overlaps the view's bottom, in points.
///
/// # Safety
/// `host` is a live host.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_set_keyboard_inset(host: *mut SpHost, points: f32) {
    setting(host, Setting::KeyboardInset(points));
}

/// The keyboard animation the next inset belongs to, from the keyboard
/// notification: `duration` in seconds
/// (`UIKeyboardAnimationDurationUserInfoKey`) and `curve` as
/// `UIKeyboardAnimationCurveUserInfoKey`'s raw value. The shell calls this
/// before `sp_ui_set_keyboard_inset`.
///
/// # Safety
/// `host` is a live host.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_set_keyboard_motion(host: *mut SpHost, duration: f64, curve: i64) {
    setting(
        host,
        Setting::KeyboardMotion(KeyboardMotion::from_uikit(duration, curve)),
    );
}

/// The last keyboard animation's duration in seconds and its curve's raw
/// value into `duration` and `curve`; false when none was reported.
///
/// # Safety
/// `host` is a live host; `duration` and `curve` are null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_keyboard_motion(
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

/// Moves up to `capacity` haptic codes (`crate::haptics`) into `out`,
/// oldest first; returns how many.
///
/// # Safety
/// `host` is a live host; `out` is writable for `capacity` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_take_haptics(host: *mut SpHost, out: *mut u8, capacity: u32) -> u32 {
    if out.is_null() {
        return 0;
    }
    let codes = with(host, Vec::new(), |driver| driver.take_haptics());
    let n = codes.len().min(capacity as usize);
    // SAFETY: `out` has room for `capacity` bytes and `n` does not exceed it.
    unsafe { std::ptr::copy_nonoverlapping(codes.as_ptr(), out, n) };
    u32::try_from(n).unwrap_or(0)
}

/// The URLs Rune asked to open since the last call, one per line, or null.
///
/// # Safety
/// `host` is a live host.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_ui_take_urls(host: *mut SpHost) -> *mut c_char {
    let urls = with(host, Vec::new(), |driver| driver.take_urls());
    if urls.is_empty() {
        return std::ptr::null_mut();
    }
    text_out(urls.join("\n"))
}
