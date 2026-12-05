//! What a desktop window saves when it closes and reads back when it opens:
//! its frame, whether it was maximised, the sidebar, and the last route.
//!
//! Data only. The surface reads the current displays from its toolkit and
//! passes them in; [`WindowRestore::clamp_to_screen`] brings a saved frame
//! back onto them, so a window saved on a display that is now gone, or at a
//! size below the minimum (`MIN_WIDTH` by `MIN_HEIGHT` points), opens where
//! it can be seen and used.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use serde::{Deserialize, Serialize};

pub const MIN_WIDTH: f32 = 720.0;
pub const MIN_HEIGHT: f32 = 480.0;

/// A rectangle in global screen points: a window frame or a display's
/// visible area.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    fn overlap(&self, other: &Self) -> f32 {
        let width = (self.x + self.width).min(other.x + other.width) - self.x.max(other.x);
        let height = (self.y + self.height).min(other.y + other.height) - self.y.max(other.y);
        if width > 0.0 && height > 0.0 {
            width * height
        } else {
            0.0
        }
    }
}

/// The sidebar as it was left.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SidebarRestore {
    pub width: f32,
    pub open: bool,
}

/// One window's saved state. `route` is the surface's own route key, kept
/// as text so an unknown route from an older build falls back to home.
///
/// Placed on the current displays, the frame keeps the display it overlaps
/// most; a frame that overlaps none goes to the first display, the primary.
/// It is grown to the minimum size, shrunk to the display where the display
/// is larger than the minimum, and moved inside the display. With no display
/// known only the minimum size applies.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WindowRestore {
    pub frame: Rect,
    pub maximised: bool,
    pub sidebar: SidebarRestore,
    pub route: Option<String>,
}

impl WindowRestore {
    #[must_use]
    pub fn clamp_to_screen(&self, displays: &[Rect]) -> Rect {
        let frame = self.frame;
        let width = frame.width.max(MIN_WIDTH);
        let height = frame.height.max(MIN_HEIGHT);
        let home = displays
            .iter()
            .map(|display| (display, frame.overlap(display)))
            .filter(|(_, area)| *area > 0.0)
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(display, _)| display)
            .or_else(|| displays.first());
        let Some(display) = home else {
            return Rect {
                width,
                height,
                ..frame
            };
        };
        let width = width.min(display.width.max(MIN_WIDTH));
        let height = height.min(display.height.max(MIN_HEIGHT));
        Rect {
            x: inside(frame.x, width, display.x, display.width),
            y: inside(frame.y, height, display.y, display.height),
            width,
            height,
        }
    }
}

fn inside(origin: f32, length: f32, start: f32, span: f32) -> f32 {
    let last = start + span - length;
    if last <= start {
        start
    } else {
        origin.clamp(start, last)
    }
}
