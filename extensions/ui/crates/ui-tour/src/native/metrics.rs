//! N9, a tool's density by size class. At Regular and Wide every pressable
//! row or control and every bar is at most 36 points tall, so nothing on a
//! pointer is forced to the touch minimum; at Compact every focus stop is at
//! least 44 points each way (`rules::touch_targets`, as `min_size` checks).

use super::TOLERANCE;
use super::chrome::HEADERS;
use crate::capture::Capture;
use crate::cell::COMPACT;
use crate::drawn::name;

const TOUCH: f32 = 44.0;
const POINTER_MAX: f32 = 36.0;
// Why: what a pointer presses as one row or control; text fields are left
// out, since the composer grows with what is typed.
const PRESSABLE: &[&str] = &[
    "button", "link", "listitem", "row", "option", "treeitem", "tab", "menuitem", "checkbox",
    "switch", "radio", "combobox",
];
const BARS: &[&str] = &["banner", "toolbar"];

pub(super) fn check(got: &Capture) -> Result<(), String> {
    if got.viewport == COMPACT {
        return crate::rules::touch_targets(got, None, TOUCH);
    }
    let tall = got.drawn.iter().find(|d| {
        let pressable = d.focusable && PRESSABLE.contains(&d.role.as_str());
        let bar = BARS.contains(&d.role.as_str())
            || d.key.as_deref().is_some_and(|k| HEADERS.contains(&k));
        (pressable || bar) && d.rect[3] > POINTER_MAX + TOLERANCE
    });
    match tall {
        Some(d) => Err(format!(
            "the {} {:?} is {} points tall on a pointer size class, expected at most {POINTER_MAX}",
            d.role,
            name(d),
            d.rect[3]
        )),
        None => Ok(()),
    }
}
