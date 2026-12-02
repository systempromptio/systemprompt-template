//! N5, the window is the surface: no bordered, rounded card holds the
//! content inside the window (NF-33), and no button draws an outline set
//! off from its fill (NF-28: a secondary button is a fill). A dialog or a
//! raised popup is a card on purpose and is left out, as is the keyboard
//! focus ring.

use super::TOLERANCE;
use crate::capture::Capture;
use crate::drawn::{Drawn, ancestors, name};
use crate::error::RuleViolation;

// Why: the share of the window a card must cover to be the main surface
// rather than a card in the content.
const MAIN_WIDTH: f32 = 0.5;
const MAIN_HEIGHT: f32 = 0.6;
const LAYERS: &[&str] = &["dialog", "alertdialog", "menu", "listbox", "tooltip"];

fn layered(all: &[Drawn], i: usize) -> bool {
    let own = &all[i];
    own.raised
        || LAYERS.contains(&own.role.as_str())
        || ancestors(all, i).any(|(_, a)| a.raised || LAYERS.contains(&a.role.as_str()))
}

pub(super) fn main_card(got: &Capture) -> Option<&Drawn> {
    let (vw, vh) = got.viewport;
    let all = &got.drawn;
    (0..all.len())
        .find(|&i| {
            let d = &all[i];
            let [_, _, w, h] = d.rect;
            d.bordered
                && d.radius > TOLERANCE
                && w >= vw * MAIN_WIDTH
                && h >= vh * MAIN_HEIGHT
                && !layered(all, i)
        })
        .map(|i| &all[i])
}

pub(super) fn outlined_button(got: &Capture) -> Option<&Drawn> {
    got.drawn
        .iter()
        .find(|d| d.role == "button" && d.outlined && !d.focus_ring)
}

pub(super) fn check(got: &Capture) -> Result<(), RuleViolation> {
    if let Some(d) = main_card(got) {
        return Err(RuleViolation::new(format!(
            "{:?} is a bordered card of radius {} around the content; the content is the window ground",
            name(d),
            d.radius
        )));
    }
    if let Some(d) = outlined_button(got) {
        return Err(RuleViolation::new(format!(
            "the button {:?} draws an outline; a secondary button is a fill with no border",
            name(d)
        )));
    }
    Ok(())
}
