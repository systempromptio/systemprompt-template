//! The fit rule: how the sidebar, the conversation and the working pane share
//! a window's width. Pure arithmetic on widths in points, so every rule and
//! invariant is tested without drawing.
//!
//! The rules, in order:
//!
//! 1. Each side's wanted width is clamped to its range: the sidebar to
//!    [`SIDEBAR_MIN`]..=[`SIDEBAR_MAX`], the pane to
//!    [`PANE_MIN`]..=[`pane_max`].
//! 2. When the conversation (the window less each docked side and one
//!    [`HAIRLINE`] per docked side) is under [`CHAT_MIN`], the pane shrinks
//!    toward its minimum, then the sidebar toward its minimum.
//! 3. When it is still under, the side opened longest ago is hidden and the
//!    other is fitted again from its wanted width.
//! 4. When it is still under and the side left is the pane, the pane floats
//!    over the conversation as an overlay; when it is the sidebar, the sidebar
//!    is hidden too.
//!
//! The invariants, each tested over a sweep of window widths:
//!
//! - the conversation is never narrower than [`CHAT_MIN`] while the window is
//!   at least that wide;
//! - a side is hidden (or the pane floated) only when docking it at its
//!   minimum, beside the other side as shown at that side's minimum, would
//!   leave the conversation under [`CHAT_MIN`];
//! - widening the window never hides a side that was shown.
//!
//! Hidden is not Closed: the caller keeps the side's stored preference, so
//! widening the window brings it back. A closed side takes no width.

use super::Side;

// Why: The narrowest the conversation is drawn while the window allows it.
pub const CHAT_MIN: f32 = 480.0;
pub const SIDEBAR_MIN: f32 = 200.0;
pub const SIDEBAR_MAX: f32 = 360.0;
pub const PANE_MIN: f32 = 320.0;
pub const PANE_MAX: f32 = 720.0;
// Why: The rule between a docked side and the conversation.
pub const HAIRLINE: f32 = 1.0;

// Why: The widest the pane docks in a window: half the window up to
// [`PANE_MAX`], and never under [`PANE_MIN`].
#[must_use]
pub fn pane_max(window: f32) -> f32 {
    (window / 2.0).clamp(PANE_MIN, PANE_MAX)
}

/// What the person last asked of a side: whether it is open, and how wide.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SideWant {
    pub open: bool,
    pub width: f32,
}

/// How a side is presented. The sidebar is never an overlay.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shown {
    Docked(f32),
    Overlay(f32),
    Hidden,
    Closed,
}

impl Shown {
    // Why: The width it takes from the conversation, its hairline included.
    #[must_use]
    pub fn taken(self) -> f32 {
        match self {
            Self::Docked(width) => width + HAIRLINE,
            Self::Overlay(_) | Self::Hidden | Self::Closed => 0.0,
        }
    }

    #[must_use]
    pub const fn is_shown(self) -> bool {
        matches!(self, Self::Docked(_) | Self::Overlay(_))
    }
}

/// Where the window's width went.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fit {
    pub sidebar: Shown,
    pub pane: Shown,
    pub chat: f32,
}

const fn clamped(width: f32, min: f32, max: f32) -> f32 {
    if width.is_finite() {
        width.round().clamp(min, max)
    } else {
        min
    }
}

fn chat(window: f32, sidebar: Option<f32>, pane: Option<f32>) -> f32 {
    let taken = |side: Option<f32>| side.map_or(0.0, |width| width + HAIRLINE);
    window - taken(sidebar) - taken(pane)
}

// Why: rule 2, the pane gives first, then the sidebar, each no further
// than its minimum.
fn shrink(window: f32, sidebar: &mut Option<f32>, pane: &mut Option<f32>) {
    let mut short = CHAT_MIN - chat(window, *sidebar, *pane);
    if let Some(width) = pane.as_mut() {
        let give = short.clamp(0.0, *width - PANE_MIN);
        *width -= give;
        short -= give;
    }
    if let Some(width) = sidebar.as_mut() {
        *width -= short.clamp(0.0, *width - SIDEBAR_MIN);
    }
}

// Why: Fits the two sides around the conversation in a window `window` points
// wide. `last_opened` names the side opened most recently, so the other
// is the one opened longest ago and gives way first; a host with no
// record passes [`Side::Pane`], and the sidebar gives way.
#[must_use]
pub fn fit(window: f32, sidebar: SideWant, pane: SideWant, last_opened: Side) -> Fit {
    let window = if window.is_finite() {
        window.max(0.0)
    } else {
        0.0
    };
    let sidebar_want = clamped(sidebar.width, SIDEBAR_MIN, SIDEBAR_MAX);
    let pane_want = clamped(pane.width, PANE_MIN, pane_max(window));
    let mut docked_sidebar = sidebar.open.then_some(sidebar_want);
    let mut docked_pane = pane.open.then_some(pane_want);
    shrink(window, &mut docked_sidebar, &mut docked_pane);
    if chat(window, docked_sidebar, docked_pane) < CHAT_MIN
        && docked_sidebar.is_some()
        && docked_pane.is_some()
    {
        match last_opened {
            Side::Pane => docked_sidebar = None,
            Side::Sidebar => docked_pane = None,
        }
        docked_sidebar = docked_sidebar.map(|_| sidebar_want);
        docked_pane = docked_pane.map(|_| pane_want);
        shrink(window, &mut docked_sidebar, &mut docked_pane);
    }
    let mut overlay = None;
    if chat(window, docked_sidebar, docked_pane) < CHAT_MIN {
        overlay = docked_pane.take().map(|_| pane_want.min(window));
        docked_sidebar = None;
    }
    let sidebar_shown = match (sidebar.open, docked_sidebar) {
        (false, _) => Shown::Closed,
        (true, Some(width)) => Shown::Docked(width),
        (true, None) => Shown::Hidden,
    };
    let pane_shown = match (pane.open, docked_pane, overlay) {
        (false, ..) => Shown::Closed,
        (true, Some(width), _) => Shown::Docked(width),
        (true, None, Some(width)) => Shown::Overlay(width),
        (true, None, None) => Shown::Hidden,
    };
    Fit {
        sidebar: sidebar_shown,
        pane: pane_shown,
        chat: chat(window, docked_sidebar, docked_pane),
    }
}
