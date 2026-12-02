//! The window's frame across launches, kept for each arrangement of displays in
//! `<data root>/state/desktop-window-frames.json`:
//!
//! where the window was, its size, and whether it was maximised (zoomed on
//! macOS) or full screen.
//!
//! A frame comes back only where most of it lands on a display connected now;
//! otherwise the window opens at its first size centred on the main display.
//! Rects are in the desktop's own space: global points from the top left on
//! macOS, desktop pixels on Windows and X11 (Wayland keeps window positions to
//! itself, so Rune reports none there).

use serde::{Deserialize, Serialize};
use systemprompt_ui_views::components::theme::rune::{Display, WindowPlacement};

#[path = "window_frame_file.rs"]
mod file;
#[path = "window_frame_keep.rs"]
mod keep;

pub use file::Frames;
pub use keep::remember;

// Why: macOS places windows in global points, so a saved frame is points
// there and desktop pixels on the other systems (Rune's own split).
const POINTS: bool = cfg!(target_os = "macos");
// Why: "mostly on a display": at least this share of the frame's area.
const ON_DISPLAY: f64 = 0.5;
// Why: a saved side shorter than this is a broken file, not a window.
const MIN_SIDE: f64 = 200.0;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    fn intersection_area(self, other: Self) -> f64 {
        let w = (self.x + self.w).min(other.x + other.w) - self.x.max(other.x);
        let h = (self.y + self.h).min(other.y + other.h) - self.y.max(other.y);
        if w > 0.0 && h > 0.0 { w * h } else { 0.0 }
    }

    fn sane(self) -> bool {
        [self.x, self.y, self.w, self.h]
            .iter()
            .all(|v| v.is_finite())
            && self.w >= MIN_SIDE
            && self.h >= MIN_SIDE
    }
}

/// A connected display as the guard reads it: its bounds in the desktop's
/// space, its scale, and whether it is the main one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Screen {
    pub bounds: Rect,
    pub scale: f64,
    pub primary: bool,
}

impl Screen {
    fn from_display(display: &Display) -> Self {
        let [x, y, w, h] = display.native_bounds();
        Self {
            bounds: Rect { x, y, w, h },
            scale: display.scale,
            primary: display.primary,
        }
    }
}

#[must_use]
pub fn screens(displays: &[Display]) -> Vec<Screen> {
    displays.iter().map(Screen::from_display).collect()
}

/// One arrangement's window: the plain frame it returns to, the scale of
/// the display it was on, and the state it was left in.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Saved {
    pub frame: Rect,
    pub scale: f64,
    #[serde(default)]
    pub maximised: bool,
    #[serde(default)]
    pub full_screen: bool,
}

// Why: one key per set of displays, so the laptop alone and the laptop at
// its desk each keep their own frame, as AppKit's frame autosave does.
#[must_use]
pub fn arrangement(screens: &[Screen]) -> String {
    let mut parts: Vec<String> = screens
        .iter()
        .map(|s| {
            let b = s.bounds;
            format!(
                "{}:{}:{}x{}@{}",
                b.x.round(),
                b.y.round(),
                b.w.round(),
                b.h.round(),
                s.scale
            )
        })
        .collect();
    parts.sort_unstable();
    parts.join(",")
}

fn unit(scale: f64, points: bool) -> f64 {
    if points || !(scale.is_finite() && scale > 0.0) {
        1.0
    } else {
        scale
    }
}

fn centred(first_size: (f32, f32), screen: Screen, points: bool) -> Rect {
    let unit = unit(screen.scale, points);
    let b = screen.bounds;
    let w = (f64::from(first_size.0) * unit).min(b.w);
    let h = (f64::from(first_size.1) * unit).min(b.h);
    Rect {
        x: b.x + (b.w - w) / 2.0,
        y: b.y + (b.h - h) / 2.0,
        w,
        h,
    }
}

/// Where a saved frame opens: as it was, or centred on the main display.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Placement {
    AsSaved,
    Centred(Rect),
}

// Why: the off-screen guard. `None` when there is no display to measure
// against (nothing is moved then).
#[must_use]
pub fn guard(frame: Rect, screens: &[Screen], first_size: (f32, f32)) -> Option<Placement> {
    guard_in(frame, screens, first_size, POINTS)
}

fn guard_in(
    frame: Rect,
    screens: &[Screen],
    first_size: (f32, f32),
    points: bool,
) -> Option<Placement> {
    let main = screens
        .iter()
        .find(|s| s.primary)
        .or_else(|| screens.first())?;
    let shown = screens
        .iter()
        .map(|s| frame.intersection_area(s.bounds))
        .fold(0.0, f64::max);
    if frame.sane() && shown >= ON_DISPLAY * frame.w * frame.h {
        Some(Placement::AsSaved)
    } else {
        Some(Placement::Centred(centred(first_size, *main, points)))
    }
}

impl Saved {
    #[must_use]
    pub fn from_placement(placement: &WindowPlacement) -> Option<Self> {
        from_placement_in(placement, POINTS)
    }

    // Why: Rune reopens a window from a placement in its physical space and
    // divides by the scale on macOS, so this is the inverse of the reading.
    #[must_use]
    pub fn placement(&self) -> WindowPlacement {
        placement_in(self, POINTS)
    }
}

#[expect(
    clippy::many_single_char_names,
    reason = "a rectangle reads as x, y, w and h"
)]
fn from_placement_in(p: &WindowPlacement, points: bool) -> Option<Saved> {
    if p.minimized {
        return None;
    }
    let ((x, y), (w, h)) = p.restore.unwrap_or((p.position, p.content_size));
    let unit = if points { unit(p.scale, false) } else { 1.0 };
    let frame = Rect {
        x: f64::from(x) / unit,
        y: f64::from(y) / unit,
        w: f64::from(w) / unit,
        h: f64::from(h) / unit,
    };
    Some(Saved {
        frame,
        scale: p.scale,
        maximised: p.maximized,
        full_screen: p.full_screen,
    })
}

fn placement_in(saved: &Saved, points: bool) -> WindowPlacement {
    let unit = if points {
        unit(saved.scale, false)
    } else {
        1.0
    };
    let f = saved.frame;
    WindowPlacement {
        position: ((f.x * unit).round() as i32, (f.y * unit).round() as i32),
        content_size: (
            (f.w * unit).round().max(0.0) as u32,
            (f.h * unit).round().max(0.0) as u32,
        ),
        scale: saved.scale,
        maximized: saved.maximised,
        full_screen: saved.full_screen,
        ..WindowPlacement::default()
    }
}

#[cfg(test)]
#[path = "window_frame_tests.rs"]
mod tests;
