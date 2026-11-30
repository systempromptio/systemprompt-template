//! Shortcut notation: one function that writes a key binding for the
//! platform, and the keycaps that draw it. A binding is written once in a
//! neutral form, keys joined by `+` ("Mod+Shift+P", "Up", "Enter"), where
//! `Mod` is the platform's command key. On macOS the modifiers are the
//! command, option, shift and control glyphs; elsewhere they are spelled
//! (Ctrl, Alt, Shift). Arrows are glyphs everywhere.

use crate::theme::Tokens;
use crate::theme::rune::{El, TextStyle, el, row, text};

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
        "enter" | "return" if mac => "\u{21A9}",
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

/// A binding drawn as keycaps: one small bordered cap per key, hidden from
/// readers, who hear the binding from the control it belongs to.
pub struct Keycaps {
    binding: String,
    platform: Platform,
}

impl Keycaps {
    pub fn new(binding: impl Into<String>) -> Self {
        Self {
            binding: binding.into(),
            platform: Platform::current(),
        }
    }

    // Why: a story or a test pins the notation; the app takes the machine's.
    #[must_use]
    pub const fn platform(mut self, platform: Platform) -> Self {
        self.platform = platform;
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let k = &t.kit;
        let s = &t.layout.space;
        let font = TextStyle {
            size: k.ty.text_xsmall.size,
            line_height: k.ty.text_xsmall.line_height,
            ..k.ty.ui
        };
        let cap = font.line_px() + s.xxs;
        row().gap(s.xxs).center_y().a11y_hidden().children(
            keys(&self.binding, self.platform).into_iter().map(|key| {
                el().min_w(cap)
                    .h(cap)
                    .px(s.xxs)
                    .center()
                    .radius(k.radius.sm)
                    .border(crate::layout::edge(t), k.c.border_base)
                    .fill(k.c.layer_01)
                    .child(text(key).font(font).color(k.c.text_muted))
            }),
        )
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
