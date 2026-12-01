//! The person's look beyond the layout: the window's zoom, whether motion
//! is reduced, and what a message written during a run does. Saved with
//! the layout in the window file. The zoom and the motion are applied to
//! every commit through Rune (`Cx::zoom`, `Cx::reduced_motion`), the
//! follow-up to the composer's delivery. The font size is withheld: the
//! theme is installed once, before the window opens, so a running window
//! has no type scale to change, and the zoom scales the text with the rest.

use serde::{Deserialize, Serialize};
use systemprompt_engine::run::Delivery;
use systemprompt_ui_views::components::theme::rune::Cx;
use systemprompt_ui_views::settings::{DEFAULT_ZOOM, FollowUp, MotionPref, Pref, ZOOM_STEPS};

use super::{LiveApp, SettingsState};

// Why: the save-state keys of the look's controls (`Pref::key`).
pub const LOOK_KEYS: [&str; 3] = ["zoom", "reduce-motion", "follow-up"];

// Why: the Appearance controls this window cannot apply, so not drawn.
pub const WITHHELD: [&str; 1] = ["font-size"];

/// The look as the window holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Look {
    pub zoom: u16,
    pub reduce_motion: MotionPref,
    pub follow_up: FollowUp,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            zoom: DEFAULT_ZOOM,
            reduce_motion: MotionPref::default(),
            follow_up: FollowUp::default(),
        }
    }
}

/// Whether motion is reduced, as the window file writes it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SavedMotion {
    #[default]
    System,
    On,
    Off,
}

/// What a follow-up does, as the window file writes it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SavedFollowUp {
    Queue,
    #[default]
    Steer,
}

/// The look as the window file writes it; a field an older file lacks
/// reads as its default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedLook {
    pub zoom: u16,
    pub reduce_motion: SavedMotion,
    pub follow_up: SavedFollowUp,
}

impl Default for SavedLook {
    fn default() -> Self {
        Look::default().into()
    }
}

impl From<Look> for SavedLook {
    fn from(l: Look) -> Self {
        Self {
            zoom: l.zoom,
            reduce_motion: match l.reduce_motion {
                MotionPref::System => SavedMotion::System,
                MotionPref::On => SavedMotion::On,
                MotionPref::Off => SavedMotion::Off,
            },
            follow_up: match l.follow_up {
                FollowUp::Queue => SavedFollowUp::Queue,
                FollowUp::Steer => SavedFollowUp::Steer,
            },
        }
    }
}

// Why: a zoom the window file holds that is not one of the levels (an
// edited file) opens at actual size.
impl From<SavedLook> for Look {
    fn from(s: SavedLook) -> Self {
        Self {
            zoom: if ZOOM_STEPS.contains(&s.zoom) {
                s.zoom
            } else {
                DEFAULT_ZOOM
            },
            reduce_motion: match s.reduce_motion {
                SavedMotion::System => MotionPref::System,
                SavedMotion::On => MotionPref::On,
                SavedMotion::Off => MotionPref::Off,
            },
            follow_up: match s.follow_up {
                SavedFollowUp::Queue => FollowUp::Queue,
                SavedFollowUp::Steer => FollowUp::Steer,
            },
        }
    }
}

/// The next zoom level up or down from `current`, held at the first and
/// the last.
#[must_use]
pub fn zoom_step(current: u16, up: bool) -> u16 {
    let next = if up {
        ZOOM_STEPS.iter().copied().find(|z| *z > current)
    } else {
        ZOOM_STEPS.iter().rev().copied().find(|z| *z < current)
    };
    next.unwrap_or(current)
}

impl SettingsState {
    #[must_use]
    pub fn with_look(self, look: Look) -> Self {
        Self {
            look,
            written_look: look,
            ..self
        }
    }
}

// Why: the zoom as a factor, and motion reduced as the person chose over
// the system's setting; the walk's override reduces it whatever they chose.
pub(super) fn apply(app: &LiveApp, cx: &mut Cx<LiveApp>) {
    let look = app.settings.look;
    cx.zoom(f32::from(look.zoom) / 100.0);
    let system = cx.is_reduced_motion();
    cx.reduced_motion(look.reduce_motion.reduced(system) || super::motion::reduce_motion());
}

impl LiveApp {
    #[must_use]
    pub const fn look(&self) -> &Look {
        &self.settings.look
    }

    // Why: a message written while a run is going steers it or waits its
    // turn, as Settings > Appearance says.
    #[must_use]
    pub const fn delivery(&self) -> Delivery {
        match self.settings.look.follow_up {
            FollowUp::Queue => Delivery::Queue,
            FollowUp::Steer => Delivery::Steer,
        }
    }

    pub fn zoom_in(&mut self) {
        self.set_pref(Pref::Zoom(zoom_step(self.settings.look.zoom, true)));
    }

    pub fn zoom_out(&mut self) {
        self.set_pref(Pref::Zoom(zoom_step(self.settings.look.zoom, false)));
    }

    pub fn zoom_reset(&mut self) {
        self.set_pref(Pref::Zoom(DEFAULT_ZOOM));
    }
}
