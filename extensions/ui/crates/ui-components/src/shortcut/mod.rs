//! Shortcut notation: the functions that write a key binding for the platform.
//!
//! A binding is shown only by a tooltip, a menu and the palette, never inside a
//! button, a row or another control. It is written once in a neutral form, keys
//! joined by `+` ("Mod+Shift+P", "Up", "Enter"), where `Mod` is the platform's
//! command key. On macOS the modifiers are the command, option, shift and
//! control glyphs; elsewhere they are spelled (Ctrl, Alt, Shift). Arrows are
//! glyphs everywhere.

/// Which notation a binding is written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Platform {
    Mac,
    Other,
}

impl Platform {
    // Why: the notation of the machine the app runs on.
    #[must_use]
    pub const fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::Mac
        } else {
            Self::Other
        }
    }
}

// Why: the separator a neutral binding joins its keys with.
const JOIN: char = '+';

// Why: The key's name for the platform: a modifier's glyph or word, an
// arrow's glyph, any other key as written.
#[must_use]
pub fn key_name(key: &str, platform: Platform) -> String {
    let mac = platform == Platform::Mac;
    let named = match key.trim().to_ascii_lowercase().as_str() {
        "mod" | "cmd" | "command" if mac => "\u{2318}",
        "mod" | "ctrl" | "control" if !mac => "Ctrl",
        "ctrl" | "control" => "\u{2303}",
        "cmd" | "command" => "Win",
        "alt" | "option" | "opt" => {
            if mac {
                "\u{2325}"
            } else {
                "Alt"
            }
        },
        "shift" => {
            if mac {
                "\u{21E7}"
            } else {
                "Shift"
            }
        },
        "up" => "\u{2191}",
        "down" => "\u{2193}",
        "left" => "\u{2190}",
        "right" => "\u{2192}",
        // Why: San Francisco has no U+21A9, so the glyph would draw in a
        // fallback face (Apple Symbols); the key's own label is a word.
        "enter" | "return" if mac => "Return",
        "enter" | "return" => "Enter",
        "backspace" if mac => "\u{232B}",
        "backspace" => "Backspace",
        "escape" | "esc" => "Esc",
        "tab" => "Tab",
        "space" => "Space",
        _ => return key.trim().to_uppercase(),
    };
    named.to_owned()
}

// Why: A binding's keys in the platform's notation, one string per cap.
#[must_use]
pub fn keys(binding: &str, platform: Platform) -> Vec<String> {
    binding
        .split(JOIN)
        .filter(|k| !k.trim().is_empty())
        .map(|k| key_name(k, platform))
        .collect()
}

// Why: A binding as one line of text, for a tooltip or a reader's
// description: glyphs run together on macOS, words joined by + elsewhere.
#[must_use]
pub fn format(binding: &str, platform: Platform) -> String {
    let parts = keys(binding, platform);
    match platform {
        Platform::Mac => parts.concat(),
        Platform::Other => parts.join("+"),
    }
}

#[cfg(test)]
mod tests {
    use super::{Platform, format};

    #[test]
    fn mod_is_command_on_a_mac_and_ctrl_elsewhere() {
        assert_eq!(format("Mod+N", Platform::Mac), "\u{2318}N");
        assert_eq!(format("Mod+N", Platform::Other), "Ctrl+N");
        assert_eq!(format("Mod+Shift+P", Platform::Mac), "\u{2318}\u{21E7}P");
        assert_eq!(format("Mod+Shift+P", Platform::Other), "Ctrl+Shift+P");
        assert_eq!(format("Alt+Enter", Platform::Other), "Alt+Enter");
        assert_eq!(format("Ctrl+Backspace", Platform::Mac), "\u{2303}\u{232B}");
    }

    #[test]
    fn arrows_are_glyphs_on_every_platform() {
        for p in [Platform::Mac, Platform::Other] {
            assert_eq!(format("Up", p), "\u{2191}");
            assert_eq!(format("Down", p), "\u{2193}");
        }
    }
}
