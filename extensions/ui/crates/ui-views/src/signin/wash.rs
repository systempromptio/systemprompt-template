//! The splash's warm wash: two wide, faint lights in the brand's accent
//! from the brand panel's top leading corner, as the bridge's sign-in
//! draws them. It drifts on the kit's one ambient loop, and holds still
//! under reduced motion.

use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::motion::{ambient, still};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, el};

pub const AMBIENT_WASH_KEY: &str = "ambient-wash";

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

// Why: exactly one element loops, the one keyed `ambient-wash`; the inner
// light rides on it and lands at once itself. Hidden from readers.
pub(super) fn wash(t: &Tokens, reduced: bool) -> El {
    // Why: the aurora (S2) where the signature moments run.
    if !reduced
        && let Some(aurora) = systemprompt_ui_components::effects::aurora(t, AMBIENT_WASH_KEY)
    {
        return aurora;
    }
    let near = light(t, "ambient-wash-near", NEAR_CENTRE, NEAR_RADIUS, NEAR_STRENGTH);
    let far = light(t, AMBIENT_WASH_KEY, FAR_CENTRE, FAR_RADIUS, FAR_STRENGTH)
        .a11y_hidden()
        .child(still(near));
    ambient(far, reduced)
}
