//! What one line of the driver's command file asks the window to do: type
//! text into the focused field, a named key, or a chord of modifiers and a
//! key (`Mod+K`, where Mod is the platform's shortcut key), or scroll a part
//! into view or a list by pages.

use systemprompt_ui_views::components::theme::rune::edit::Mods;
use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent};

fn named(name: &str) -> Option<Key> {
    Some(match name {
        "Enter" => Key::Enter,
        "Escape" => Key::Escape,
        "Tab" => Key::Tab,
        "Backspace" => Key::Backspace,
        "Up" => Key::Up,
        "Down" => Key::Down,
        "Left" => Key::Left,
        "Right" => Key::Right,
        "PageUp" => Key::PageUp,
        "PageDown" => Key::PageDown,
        _ => return None,
    })
}

// Why: Mod is Command on macOS and Control elsewhere, reported as the
// system reports a held key: `cmd` set with the key that stands for it.
fn with_modifier(mut mods: Mods, name: &str) -> Option<Mods> {
    match name.to_ascii_lowercase().as_str() {
        "mod" => {
            mods.cmd = true;
            if cfg!(target_os = "macos") {
                mods.logo = true;
            } else {
                mods.ctrl = true;
            }
        },
        "ctrl" => mods.ctrl = true,
        "alt" => mods.alt = true,
        "shift" => mods.shift = true,
        _ => return None,
    }
    Some(mods)
}

fn chord_key(name: &str) -> Option<Key> {
    let mut chars = name.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => Some(Key::Text(c.to_lowercase().to_string())),
        _ => named(name),
    }
}

// Why: a chord is its modifiers and then one key, joined by '+'; a part
// that names nothing known refuses the whole chord.
fn chord_event(spec: &str) -> Option<KeyEvent> {
    let parts: Vec<&str> = spec.split('+').map(str::trim).collect();
    let (last, held) = parts.split_last()?;
    let mods = held
        .iter()
        .try_fold(Mods::default(), |mods, name| with_modifier(mods, name))?;
    Some(KeyEvent {
        key: chord_key(last)?,
        mods,
    })
}

#[derive(Debug, serde::Deserialize)]
struct DriveCommand {
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    key: Option<String>,
    #[serde(default)]
    chord: Option<String>,
    #[serde(default)]
    reveal: Option<String>,
    #[serde(default)]
    page: Option<String>,
    #[serde(default)]
    pages: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Scroll {
    Reveal(String),
    Page { part: String, pages: i32 },
}

// Why: `{"reveal": "KEY"}` brings a part into view and `{"page": "KEY",
// "pages": N}` moves the list keyed so by N pages, one down when unsaid.
#[must_use]
pub(super) fn scroll_of(line: &str) -> Option<Scroll> {
    let command = serde_json::from_str::<DriveCommand>(line).ok()?;
    if let Some(part) = command.reveal {
        return Some(Scroll::Reveal(part));
    }
    command.page.map(|part| Scroll::Page {
        part,
        pages: command.pages.unwrap_or(1),
    })
}

// Why: the keys one command line asks for; a line that is not understood
// is logged and asks for none.
#[must_use]
pub fn keys_of(line: &str) -> Vec<KeyEvent> {
    let press = |key| KeyEvent {
        key,
        mods: Mods::default(),
    };
    let command = match serde_json::from_str::<DriveCommand>(line) {
        Ok(command) => command,
        Err(error) => {
            tracing::warn!(line, %error, "a drive command is not understood");
            return Vec::new();
        },
    };
    if let Some(text) = command.text {
        return text
            .chars()
            .map(|c| press(Key::Text(c.to_string())))
            .collect();
    }
    if let Some(spec) = command.chord {
        return chord_event(&spec).map_or_else(
            || {
                tracing::warn!(
                    line,
                    "a drive chord names a key or modifier this driver does not know"
                );
                Vec::new()
            },
            |event| vec![event],
        );
    }
    command.key.as_deref().and_then(named).map_or_else(
        || {
            tracing::warn!(line, "a drive command names no text and no known key");
            Vec::new()
        },
        |key| vec![press(key)],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_line_is_text_or_a_named_key() {
        let typed = keys_of(r#"{"text": "hi"}"#);
        assert_eq!(typed.len(), 2);
        assert!(matches!(&typed[0].key, Key::Text(t) if t == "h"));
        assert!(matches!(
            keys_of(r#"{"key": "Enter"}"#)[..],
            [KeyEvent {
                key: Key::Enter,
                ..
            }]
        ));
        assert_eq!(keys_of(r#"{"key": "Hyper"}"#).len(), 0);
        assert_eq!(keys_of("not json").len(), 0);
    }

    #[test]
    fn a_chord_holds_the_platform_shortcut_key() {
        let keys = keys_of(r#"{"chord": "Mod+K"}"#);
        let [
            KeyEvent {
                key: Key::Text(typed),
                mods,
            },
        ] = &keys[..]
        else {
            panic!("one key event, not {}", keys.len());
        };
        assert_eq!(typed, "k");
        assert!(mods.cmd);
        assert_eq!(mods.ctrl, !cfg!(target_os = "macos"));
        assert!(!mods.shift && !mods.alt);
    }

    #[test]
    fn a_reveal_or_a_page_names_a_part_and_types_nothing() {
        assert_eq!(
            scroll_of(r#"{"reveal": "entry-name-Plan.md"}"#),
            Some(Scroll::Reveal("entry-name-Plan.md".to_owned()))
        );
        assert_eq!(
            scroll_of(r#"{"page": "browser-items", "pages": -2}"#),
            Some(Scroll::Page {
                part: "browser-items".to_owned(),
                pages: -2
            })
        );
        assert_eq!(
            scroll_of(r#"{"page": "browser-items"}"#),
            Some(Scroll::Page {
                part: "browser-items".to_owned(),
                pages: 1
            })
        );
        assert_eq!(scroll_of(r#"{"key": "Enter"}"#), None);
        assert_eq!(scroll_of("not json"), None);
    }

    #[test]
    fn a_chord_takes_several_modifiers_and_a_named_key() {
        let keys = keys_of(r#"{"chord": "Mod+Shift+Enter"}"#);
        assert!(matches!(
            &keys[..],
            [KeyEvent { key: Key::Enter, mods }] if mods.cmd && mods.shift
        ));
        assert_eq!(keys_of(r#"{"chord": "Hyper+K"}"#).len(), 0);
        assert_eq!(keys_of(r#"{"chord": "Mod+Nowhere"}"#).len(), 0);
        assert_eq!(keys_of(r#"{"chord": ""}"#).len(), 0);
    }
}
