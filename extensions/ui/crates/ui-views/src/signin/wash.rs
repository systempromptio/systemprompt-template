//! The splash's ground and its moment. The brand panel's ground is flat,
//! with one tight, still glow in the accent behind the wordmark, as the
//! empty session draws its own (`composer::ambient`). Between the logo and
//! the pitch sits Surfaces, the ambient moment: where the signature moments
//! run and no scrim is up its requests and decisions travel; under reduced
//! motion, reduced transparency and on the CPU renderer it is drawn still
//! and nothing loops.

use systemprompt_ui_components::ambient;
use systemprompt_ui_components::effects::{self, Extras};
use systemprompt_ui_components::surface::WORDMARK_GRID;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, el};

pub const AMBIENT_WASH_KEY: &str = "ambient-wash";
pub const STILL_WASH_KEY: &str = "still-wash";

// Why: the glow's radii as shares of the wordmark's width and height, as
// the empty session's: it ends inside the word's width and a little over a
// line above and below, so it lights the mark and never becomes a wash.
const HALO_ACROSS: f32 = 0.42;
const HALO_TALL: f32 = 1.8;
// Why: an eased falloff (smoothstep at five points) that reaches nothing at
// the rim, so the glow has no edge.
const FALLOFF: [(f32, f32); 5] = [
    (0.0, 1.0),
    (0.25, 0.84),
    (0.5, 0.5),
    (0.75, 0.16),
    (1.0, 0.0),
];

// Why: the still glow behind a wordmark `wide` points across, keyed
// `still-wash`, pinned past the mark's box so its falloff is never cut.
pub(super) fn halo(t: &Tokens, wide: f32) -> El {
    let high = wide * WORDMARK_GRID[1] / WORDMARK_GRID[0];
    let (across, tall) = (wide * HALO_ACROSS, high * HALO_TALL);
    let none = t.layout.space.none;
    let (x, y) = (
        -(across - wide / 2.0).max(none),
        -(tall - high / 2.0).max(none),
    );
    let fx = &t.effects;
    el().key(STILL_WASH_KEY)
        .pin(Some(x), Some(y), Some(x), Some(y))
        .radial_gradient(
            [0.5, 0.5],
            [across, tall],
            FALLOFF.map(|(at, k)| (at, fx.glow.alpha(fx.halo_strength * k))),
        )
        .a11y_hidden()
}

// Why: the figure travels only where the signature moments run, motion is
// not reduced and no scrim is up; otherwise it is the same figure, still.
pub(super) fn moment(t: &Tokens, reduced: bool, extras: &Extras) -> El {
    let live = !reduced && effects::on() && !extras.scrim;
    ambient::surfaces(t, AMBIENT_WASH_KEY, live)
}
