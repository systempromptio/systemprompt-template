//! The soft keyboard's edits, as `UITextInput` hands them over, turned into
//! Rune input for the focused field.
//!
//! Committed text goes in as `Ime::Commit`, as Rune's Android host does for
//! `commitText`, except into a secure field, which takes it as `Key::Text` so
//! a password never opens a composition. Marked text (an input method's
//! composition) is `Ime::Preedit` with its selection in bytes; ending it is
//! `finish_composition`, which makes what it shows text. UIKit counts in
//! UTF-16 code units and Rune in UTF-8 bytes; `byte_at` and `unit_at` convert.

use systemprompt_ui_components::theme::rune::{Ime, Key, KeyEvent, Mods, Runtime};

fn key(key: Key) -> KeyEvent {
    KeyEvent {
        key,
        mods: Mods::default(),
    }
}

pub fn insert<S: 'static>(rt: &mut Runtime<S>, text: &str, secure: bool) {
    if text.is_empty() {
        return;
    }
    if text == "\n" {
        rt.key(key(Key::Enter));
    } else if secure {
        rt.key(key(Key::Text(text.to_owned())));
    } else {
        rt.ime(Ime::Commit(text.to_owned()));
    }
}

pub fn delete_backward<S: 'static>(rt: &mut Runtime<S>) {
    rt.key(key(Key::Backspace));
}

/// `selected` is UIKit's `(location, length)` inside `text`, in UTF-16 units.
pub fn set_marked<S: 'static>(rt: &mut Runtime<S>, text: &str, selected: (usize, usize)) {
    let start = byte_at(text, selected.0);
    let end = byte_at(text, selected.0.saturating_add(selected.1));
    rt.ime(Ime::Preedit(
        text.to_owned(),
        Some((start, end)),
        Vec::new(),
    ));
}

pub fn unmark<S: 'static>(rt: &mut Runtime<S>) {
    rt.finish_composition();
}

pub fn paste<S: 'static>(rt: &mut Runtime<S>, text: &str) {
    rt.paste(text);
}

/// The byte offset of the `units`-th UTF-16 code unit of `text`, clamped to
/// its end; an offset inside a surrogate pair rounds up past the character.
pub fn byte_at(text: &str, units: usize) -> usize {
    let mut seen = 0;
    for (byte, ch) in text.char_indices() {
        if seen >= units {
            return byte;
        }
        seen += ch.len_utf16();
    }
    text.len()
}

/// The UTF-16 offset of byte `byte` of `text`; a byte inside a character
/// counts from that character's start.
pub fn unit_at(text: &str, byte: usize) -> usize {
    text.char_indices()
        .take_while(|(at, _)| *at < byte)
        .map(|(_, ch)| ch.len_utf16())
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offsets_convert_between_utf16_and_utf8() {
        let text = "aé日😀b";
        assert_eq!(byte_at(text, 0), 0);
        assert_eq!(byte_at(text, 1), 1);
        assert_eq!(byte_at(text, 2), 3);
        assert_eq!(byte_at(text, 3), 6);
        assert_eq!(byte_at(text, 5), 10);
        assert_eq!(byte_at(text, 99), text.len());
        assert_eq!(unit_at(text, 0), 0);
        assert_eq!(unit_at(text, 3), 2);
        assert_eq!(unit_at(text, 6), 3);
        assert_eq!(unit_at(text, 10), 5);
        assert_eq!(unit_at(text, text.len()), 6);
    }
}
