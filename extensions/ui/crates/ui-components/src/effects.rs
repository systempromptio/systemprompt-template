//! The signature moments (native bar section 4.2), a closed list: the
//! thinking shimmer, the ambient wash, the arrival glow and the drop target.
//! The shimmer and the glows are effect slots (`El::effect`) the desktop
//! host's compositor paints with rune-fx; the wash is three wide, soft
//! lights in Rune's own radial gradients, drifting on the one ambient loop.
//! Each is drawn only while the environment allows effects
//! (`crate::environment`: off under reduced motion, reduced transparency
//! and the CPU renderer), and the view reads whole without it, falling back
//! to the still or pulsing element it replaces. Every strength and colour is
//! the scheme's (`Tokens::effects`).
//!
//! A slot's mark says which effect; its data carries the few numbers the
//! compositor needs, colours packed as 24-bit sRGB integers (exact in an
//! `f32`).

use crate::theme::Tokens;
use crate::theme::rune::{Beat, Color, El, LoopSpec, Sequence, el, row};

/// The marks the compositor reads.
pub const SHIMMER: u32 = 0x5301;
pub const AURORA: u32 = 0x5302;
pub const GLOW: u32 = 0x5303;

/// The rune-fx aurora's speed, for a compositor that still paints the
/// `AURORA` mark; the wash itself lays no aurora slot.
pub const AURORA_PACE: f32 = 0.12;

// Why: rune-fx's glow reaches this multiple of its radius past the edge; the
// slot bleeds that far so the halo fades out rather than being cut.
const GLOW_REACH_MULTIPLE: f32 = 4.5;

// Why: Fluent's `emphasis` (333 ms, the motion token of the same name) as a
// beat time; a static beat list cannot read the token.
const EMPHASIS: f64 = 0.333;

// Why: the wash's three lights: centres as fractions of the page, radii in
// tall rows, each a share of the scheme's wash strength. Wide, overlapping
// and round, so the wash has no direction and no edge.
const LIGHTS: [([f32; 2], [f32; 2], f32); 3] = [
    ([0.28, 0.32], [16.0, 12.0], 1.0),
    ([0.74, 0.6], [18.0, 13.0], 0.8),
    ([0.5, 0.92], [14.0, 9.0], 0.6),
];
// Why: an eased falloff (smoothstep at five points) that reaches nothing at
// each light's rim, so no light shows a ring or an edge.
const FALLOFF: [(f32, f32); 5] = [
    (0.0, 1.0),
    (0.25, 0.84),
    (0.5, 0.5),
    (0.75, 0.16),
    (1.0, 0.0),
];

/// What a caller knows of the page around a moment; the default asks for
/// nothing more than the plain call.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Extras {
    /// A modal scrim is up over the page: the wash is not drawn under it.
    pub scrim: bool,
}

/// Whether the signature moments draw on this frame.
#[must_use]
pub fn on() -> bool {
    crate::environment::get().effects
}

// Why: a colour packed for the compositor: its sRGB bytes as one integer.
#[must_use]
pub fn pack(c: Color) -> f32 {
    let hex = c.hex();
    #[expect(
        clippy::cast_precision_loss,
        reason = "24 bits fit an f32 mantissa exactly"
    )]
    let packed = u32::from_str_radix(hex.get(1..7).unwrap_or("000000"), 16).unwrap_or(0) as f32;
    packed
}

fn slot(key: &str, mark: u32, data: [f32; 4]) -> El {
    let none = Some(0.0);
    el().key(key.to_owned())
        .pin(none, none, none, none)
        .a11y_hidden()
        .effect(mark)
        .effect_data(data)
}

// Why: S1, the thinking shimmer: a faint sheen crosses the label while a run
// waits, in the scheme's sheen colour and strength (far lower in dark, where
// the sheen adds light). The label is drawn as it is, in a wrapper that
// takes its place (a text element draws no children), and the slot lies
// over it.
#[must_use]
pub fn shimmer(t: &Tokens, label: El) -> El {
    if !on() {
        return label;
    }
    let fx = &t.effects;
    row()
        .key("shimmer-over")
        .shrink()
        .min_w(0.0)
        .center_y()
        .child(label)
        .child(slot(
            "shimmer",
            SHIMMER,
            [
                pack(fx.sheen),
                fx.sheen_strength,
                fx.sheen_period,
                fx.sheen_band,
            ],
        ))
}

// Why: S2, the ambient wash with nothing to say of the page.
#[must_use]
pub fn aurora(t: &Tokens, key: &str) -> Option<El> {
    aurora_with(t, key, &Extras::default())
}

// Why: S2, the ambient wash: three wide lights in the brand's accent hues,
// at a whisper, drifting slower than the eye follows on the one ambient
// loop (the element keyed `key`). `None` when effects are off or a scrim
// is up, so the caller keeps its still wash.
#[must_use]
pub fn aurora_with(t: &Tokens, key: &str, extras: &Extras) -> Option<El> {
    if !on() || extras.scrim {
        return None;
    }
    let fx = &t.effects;
    let none = Some(t.layout.space.none);
    let rows = t.layout.row_tall;
    let lights =
        LIGHTS
            .iter()
            .zip(fx.wash)
            .enumerate()
            .map(|(n, ((centre, radius, share), colour))| {
                let strength = fx.wash_strength * share;
                let light = el()
                    .key(format!("{key}-light-{n}"))
                    .pin(none, none, none, none)
                    .radial_gradient(
                        *centre,
                        [radius[0] * rows, radius[1] * rows],
                        FALLOFF.map(|(at, k)| (at, colour.alpha(strength * k))),
                    );
                crate::motion::still(light)
            });
    let wash = el()
        .key(key.to_owned())
        .pin(none, none, none, none)
        .a11y_hidden()
        .children(lights);
    Some(crate::motion::ambient(wash, false))
}

fn glow(t: &Tokens, key: &str, steady: f32) -> El {
    let fx = &t.effects;
    slot(
        key,
        GLOW,
        [pack(fx.glow), fx.glow_strength, fx.glow_reach, steady],
    )
    .effect_bleed(fx.glow_reach * GLOW_REACH_MULTIPLE)
}

// Why: S3, the arrival glow: a request that arrives glows its edge once in
// the accent and fades out over `emphasis`. The sequence holds its last
// pose (fully faded) once played; a released sequence springs back to the
// element's own pose, which left the glow standing at full strength.
const ONCE: &[Beat] = &[
    Beat::new(0.0).opacity(1.0),
    Beat::new(EMPHASIS).opacity(0.0),
];

#[must_use]
pub fn arrival(t: &Tokens, el: El) -> El {
    if !on() {
        return el;
    }
    let glow = glow(t, "arrival-glow", 0.0)
        .animated_changes()
        .looping(LoopSpec::sequence(Sequence::new(ONCE)));
    el.child(glow)
}

// Why: S4, the drop target: while files are dragged over the window the
// composer's edge glows steadily in the accent.
#[must_use]
pub fn drop_target(t: &Tokens, el: El, over: bool) -> El {
    if !over || !on() {
        return el;
    }
    el.child(glow(t, "drop-glow", 1.0))
}
