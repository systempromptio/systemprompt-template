//! N3, chrome recedes: no key hint drawn inside a control, and no absolute
//! path in the header. A key hint belongs in a tooltip, a menu or the
//! palette. Rune keeps keycaps out of the accessibility tree, so a keycap is
//! read from the drawn elements: a box of its own around one short text
//! that names a key, beside another or naming a modifier.

use crate::capture::Capture;
use crate::drawn::{Drawn, ancestors, children, name};
use crate::error::RuleViolation;

const CONTROLS: &[&str] = &[
    "button",
    "link",
    "listitem",
    "row",
    "option",
    "treeitem",
    "textbox",
    "searchbox",
    "combobox",
    "checkbox",
    "switch",
    "tab",
    "radio",
];
// Why: where a binding is the content: a menu's accelerators, a tooltip
// that names the shortcut, the palette's rows (a listbox in a dialog).
const HINT_PLACES: &[&str] = &["menu", "menubar", "tooltip"];
const NAMED_KEYS: &[&str] = &[
    "ctrl",
    "control",
    "cmd",
    "command",
    "shift",
    "alt",
    "opt",
    "option",
    "meta",
    "super",
    "win",
    "enter",
    "return",
    "esc",
    "escape",
    "tab",
    "space",
    "del",
    "delete",
    "backspace",
    "home",
    "end",
    "pgup",
    "pgdn",
    "\u{2318}",
    "\u{21e7}",
    "\u{2325}",
    "\u{2303}",
    "\u{21b5}",
    "\u{232b}",
    "\u{238b}",
    "\u{2191}",
    "\u{2193}",
    "\u{2190}",
    "\u{2192}",
];
pub(super) const HEADERS: &[&str] = &["session-header", "titlebar", "header"];
const MAX_KEY: usize = 9;

fn named(text: &str) -> bool {
    NAMED_KEYS.contains(&text.to_lowercase().as_str())
}

fn key_text(text: &str) -> bool {
    let t = text.trim();
    let one = t.chars().count() == 1 && t.chars().all(|c| !c.is_lowercase());
    let function = t.len() <= 3 && t.starts_with('F') && t[1..].parse::<u8>().is_ok();
    !t.is_empty() && t.chars().count() <= MAX_KEY && (named(t) || one || function)
}

// Why: a cap is a box around exactly one key text; it counts when it names
// a modifier or sits beside another cap, since a lone boxed letter is as
// likely an avatar's initial.
fn caps(all: &[Drawn]) -> Vec<usize> {
    let cap = |i: usize| -> Option<&str> {
        let d = &all[i];
        if !d.boxed {
            return None;
        }
        let mut inner = children(all, i);
        let (_, only) = inner.next()?;
        if inner.next().is_some() {
            return None;
        }
        only.text.as_deref().filter(|t| key_text(t))
    };
    (0..all.len())
        .filter(|&i| {
            let Some(text) = cap(i) else { return false };
            let beside = all[i]
                .parent
                .is_some_and(|p| children(all, p).filter(|&(j, _)| cap(j).is_some()).count() >= 2);
            named(text.trim()) || beside
        })
        .collect()
}

fn in_hint_place(all: &[Drawn], i: usize) -> bool {
    let mut listbox = false;
    for (_, a) in ancestors(all, i) {
        if HINT_PLACES.contains(&a.role.as_str()) || (listbox && a.role == "dialog") {
            return true;
        }
        listbox |= a.role == "listbox";
    }
    false
}

pub(super) fn keycap_in_control(all: &[Drawn]) -> Option<(usize, usize)> {
    caps(all).into_iter().find_map(|i| {
        if in_hint_place(all, i) {
            return None;
        }
        ancestors(all, i)
            .find(|(_, a)| CONTROLS.contains(&a.role.as_str()))
            .map(|(c, _)| (i, c))
    })
}

pub(super) fn is_path(text: &str) -> bool {
    text.split_whitespace().any(|w| {
        let b = w.as_bytes();
        let unix = b.first() == Some(&b'/') && w[1..].contains('/');
        let home = w.starts_with("~/");
        let drive = b.len() >= 3
            && b[0].is_ascii_alphabetic()
            && b[1] == b':'
            && (b[2] == b'\\' || b[2] == b'/');
        unix || home || drive
    })
}

fn in_header(all: &[Drawn], i: usize) -> bool {
    ancestors(all, i)
        .any(|(_, a)| a.role == "banner" || a.key.as_deref().is_some_and(|k| HEADERS.contains(&k)))
}

pub(super) fn check(got: &Capture) -> Result<(), RuleViolation> {
    let all = &got.drawn;
    if let Some((cap, control)) = keycap_in_control(all) {
        let key = children(all, cap)
            .find_map(|(_, d)| d.text.clone())
            .unwrap_or_default();
        return Err(RuleViolation::new(format!(
            "a keycap {key:?} is drawn inside the {} {:?}; a binding goes in its tooltip",
            all[control].role,
            name(&all[control])
        )));
    }
    let path = all
        .iter()
        .enumerate()
        .find(|(i, d)| d.text.as_deref().is_some_and(is_path) && in_header(all, *i));
    if let Some((_, d)) = path {
        return Err(RuleViolation::new(format!(
            "the header shows the path {:?} ({:?})",
            d.text.as_deref().unwrap_or_default(),
            name(d)
        )));
    }
    Ok(())
}
