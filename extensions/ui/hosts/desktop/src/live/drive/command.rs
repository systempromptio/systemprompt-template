//! What one line of the driver's command file asks the window to type:
//! text into the focused field, a named key, or a chord of modifiers and a
//! key (`Mod+K`, where Mod is the platform's shortcut key).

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
    match command.key.as_deref().and_then(named) {
        Some(key) => vec![press(key)],
        None => {
            tracing::warn!(line, "a drive command names no text and no known key");
            Vec::new()
        },
    }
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
        assert!(keys_of(r#"{"key": "Hyper"}"#).is_empty());
        assert!(keys_of("not json").is_empty());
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
    fn a_chord_takes_several_modifiers_and_a_named_key() {
        let keys = keys_of(r#"{"chord": "Mod+Shift+Enter"}"#);
        assert!(matches!(
            &keys[..],
            [KeyEvent { key: Key::Enter, mods }] if mods.cmd && mods.shift
        ));
        assert!(keys_of(r#"{"chord": "Hyper+K"}"#).is_empty());
        assert!(keys_of(r#"{"chord": "Mod+Nowhere"}"#).is_empty());
        assert!(keys_of(r#"{"chord": ""}"#).is_empty());
    }
}
