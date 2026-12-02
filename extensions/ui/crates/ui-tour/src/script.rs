//! A state reached by script: a seed builds the subject's input,
//!
//! then each step is an intent applied to the state or a key pressed, in order,
//! so a state a person once had to walk to (a keyboard-only flow, a dialog
//! opened and closed) is reached headlessly.

use std::path::Path;

use serde::Serialize;
use systemprompt_ui_components::theme::rune::{Key, KeyEvent, Mods};

use crate::capture::{self, Capture, View};
use crate::cell::Cell;
use crate::error::TourError;

/// A key the script presses. `Command` is the primary shortcut modifier
/// with a character (Ctrl off macOS).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    Tab,
    BackTab,
    Enter,
    Escape,
    Space,
    Up,
    Down,
    Left,
    Right,
    Char(char),
    Command(char),
}

impl Press {
    pub fn event(self) -> KeyEvent {
        let plain = Mods::default();
        let (key, mods) = match self {
            Self::Tab => (Key::Tab, plain),
            Self::BackTab => (
                Key::Tab,
                Mods {
                    shift: true,
                    ..plain
                },
            ),
            Self::Enter => (Key::Enter, plain),
            Self::Escape => (Key::Escape, plain),
            Self::Space => (Key::Text(" ".to_owned()), plain),
            Self::Up => (Key::Up, plain),
            Self::Down => (Key::Down, plain),
            Self::Left => (Key::Left, plain),
            Self::Right => (Key::Right, plain),
            Self::Char(c) => (Key::Text(c.to_string()), plain),
            Self::Command(c) => (Key::Command(c), Mods { cmd: true, ..plain }),
        };
        KeyEvent { key, mods }
    }

    // Why: the names Rune's input script reads, so a window replays the same
    // presses the in-process tour made.
    fn script_name(self) -> String {
        match self {
            Self::Tab | Self::BackTab => "Tab".to_owned(),
            Self::Enter => "Enter".to_owned(),
            Self::Escape => "Escape".to_owned(),
            Self::Space => " ".to_owned(),
            Self::Up => "Up".to_owned(),
            Self::Down => "Down".to_owned(),
            Self::Left => "Left".to_owned(),
            Self::Right => "Right".to_owned(),
            Self::Char(c) | Self::Command(c) => c.to_string(),
        }
    }
}

/// One step of a script.
#[derive(Debug)]
pub enum Step<S> {
    Intent(fn(&mut S)),
    Press(Press),
}

/// How a state is built: the seed, the view drawing it, its regular
/// viewport, and the steps that reach it from the seed.
#[derive(Debug)]
pub struct Script<S: 'static> {
    pub seed: fn() -> S,
    pub view: View<S>,
    pub regular: (f32, f32),
    pub steps: &'static [Step<S>],
}

#[derive(Serialize)]
struct ScriptKey {
    t: f64,
    #[serde(rename = "type")]
    kind: &'static str,
    name: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    shift: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    cmd: bool,
}

impl<S: 'static> Script<S> {
    // Why: focus is recorded after each step, for the focus_restored rule.
    pub fn capture(&self, cell: Cell) -> Capture {
        let viewport = crate::cell::viewport(cell.size, self.regular);
        let mut rt = capture::start((self.seed)(), self.view, cell, viewport);
        let mut history = Vec::with_capacity(self.steps.len());
        for step in self.steps {
            match step {
                Step::Intent(apply) => {
                    rt.update(|s, _| apply(s));
                    capture::settle(&mut rt);
                },
                Step::Press(key) => capture::press(&mut rt, key.event()),
            }
            history.push(capture::focused(&rt));
        }
        capture::capture(&mut rt, viewport, history)
    }

    // Why: a window starts from the seed with every intent applied and gets
    // the presses as a Rune input script (`write_presses`), so it can show only
    // a script whose intents all come first (`window_ready`).
    pub fn start(&self) -> S {
        let mut state = (self.seed)();
        for step in self.steps {
            if let Step::Intent(apply) = step {
                apply(&mut state);
            }
        }
        state
    }

    pub fn window_ready(&self) -> bool {
        let first_press = self
            .steps
            .iter()
            .position(|s| matches!(s, Step::Press(_)))
            .unwrap_or(self.steps.len());
        !self.steps[first_press..]
            .iter()
            .any(|s| matches!(s, Step::Intent(_)))
    }

    pub fn has_presses(&self) -> bool {
        self.steps.iter().any(|s| matches!(s, Step::Press(_)))
    }

    pub fn write_presses(&self, path: &Path) -> Result<(), TourError> {
        let keys: Vec<ScriptKey> = self
            .steps
            .iter()
            .filter_map(|s| match s {
                Step::Press(p) => Some(*p),
                Step::Intent(_) => None,
            })
            .zip(1u32..)
            .map(|(p, i)| ScriptKey {
                t: 0.1 * f64::from(i),
                kind: "key",
                name: p.script_name(),
                shift: p == Press::BackTab,
                cmd: matches!(p, Press::Command(_)),
            })
            .collect();
        let text = serde_json::to_string(&keys).map_err(TourError::json(path))?;
        std::fs::write(path, text).map_err(TourError::io(path))
    }
}
