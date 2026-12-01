//! The splash's warm wash: two wide, faint lights in the brand's accent
//! from the brand panel's top leading corner, as the bridge's sign-in
//! draws them. Where the signature moments run it is the aurora on the
//! kit's one ambient loop; under reduced motion, reduced transparency and
//! on the CPU renderer it is a still wash and nothing loops.

use systemprompt_ui_components::effects::{Extras, aurora_with};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, el};

pub const AMBIENT_WASH_KEY: &str = "ambient-wash";
pub const STILL_WASH_KEY: &str = "still-wash";

// Why: the two lights: a broad one from the corner and a tighter, brighter
// one inside it. Centres are fractions of the panel, radii in tall rows,
// strengths the accent's opacity at the centre.
const FAR_CENTRE: [f32; 2] = [0.0, 0.0];
const FAR_RADIUS: [f32; 2] = [26.0, 20.0];
const FAR_STRENGTH: f32 = 0.16;
const NEAR_CENTRE: [f32; 2] = [0.1, 0.08];
const NEAR_RADIUS: [f32; 2] = [14.0, 11.0];
const NEAR_STRENGTH: f32 = 0.12;

fn light(t: &Tokens, key: &str, centre: [f32; 2], radius: [f32; 2], strength: f32) -> El {
    let accent = Tone::Accent.colors(t).solid;
    let none = t.layout.space.none;
    let r = t.layout.row_tall;
    el().key(key.to_owned())
        .pin(Some(none), Some(none), Some(none), Some(none))
        .radial_gradient(
            centre,
            [radius[0] * r, radius[1] * r],
            [(0.0, accent.alpha(strength)), (1.0, accent.alpha(none))],
        )
}

pub(super) fn wash(t: &Tokens, reduced: bool) -> El {
    wash_with(t, reduced, false)
}

// Why: the aurora (S2), keyed `ambient-wash`, where the signature moments
// run and no scrim is up; otherwise the two lights, still and hidden from
// readers.
pub(super) fn wash_with(t: &Tokens, reduced: bool, scrim: bool) -> El {
    if !reduced && let Some(aurora) = aurora_with(t, AMBIENT_WASH_KEY, &Extras { scrim }) {
        return aurora;
    }
    let near = light(
        t,
        "still-wash-near",
        NEAR_CENTRE,
        NEAR_RADIUS,
        NEAR_STRENGTH,
    );
    light(t, STILL_WASH_KEY, FAR_CENTRE, FAR_RADIUS, FAR_STRENGTH)
        .a11y_hidden()
        .child(near)
}
