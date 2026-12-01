//! The signature moments (native bar section 4.2), a closed list: the
//! thinking shimmer, the aurora wash, the arrival glow and the drop target.
//! Each is an effect slot (`El::effect`) the desktop host's compositor
//! paints with rune-fx; each is drawn only while the environment allows
//! effects (`crate::environment`: off under reduced motion, reduced
//! transparency and the CPU renderer), and the view reads whole without it,
//! falling back to the still or pulsing element it replaces.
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

// Why: the shimmer's sheen, in fx units: a faint band that crosses a label
// in a little over a second and rests between passes.
const SHIMMER_INTENSITY: f32 = 0.35;
const SHIMMER_PERIOD: f32 = 1.6;
const SHIMMER_BAND: f32 = 36.0;
// Why: the aurora's strength and speed: a whisper of brand colour that moves
// slower than the eye follows.
const AURORA_INTENSITY: f32 = 0.22;
const AURORA_SPEED: f32 = 0.12;
// Why: the glow's strength and reach in points.
const GLOW_INTENSITY: f32 = 0.9;
const GLOW_REACH: f32 = 14.0;

/// Whether the signature moments draw on this frame.
#[must_use]
pub fn on() -> bool {
    crate::environment::get().effects
}

// Why: a colour packed for the compositor: its sRGB bytes as one integer.
#[must_use]
pub fn pack(c: Color) -> f32 {
    let hex = c.hex();
    #[expect(clippy::cast_precision_loss, reason = "24 bits fit an f32 mantissa exactly")]
    let packed = u32::from_str_radix(hex.get(1..7).unwrap_or("000000"), 16).unwrap_or(0) as f32;
    packed
}

fn slot(key: &str, mark: u32, data: [f32; 4]) -> El {
    el().key(key.to_owned())
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .a11y_hidden()
        .effect(mark)
        .effect_data(data)
}

// Why: S1, the thinking shimmer: a sheen crosses the label while a run
// waits. The label is drawn as it is, in a wrapper that takes its place
// (a text element draws no children), and the slot lies over it.
#[must_use]
pub fn shimmer(t: &Tokens, label: El) -> El {
    if !on() {
        return label;
    }
    let sheen = pack(t.kit.c.text_base);
    row()
        .key("shimmer-over")
        .shrink()
        .min_w(0.0)
        .center_y()
        .child(label)
        .child(slot(
            "shimmer",
            SHIMMER,
            [sheen, SHIMMER_INTENSITY, SHIMMER_PERIOD, SHIMMER_BAND],
        ))
}

// Why: S2, the aurora wash: a slow aurora in the brand's accent hues
// behind the page. `None` when effects are off, so the caller keeps its
// still wash.
#[must_use]
pub fn aurora(t: &Tokens, key: &str) -> Option<El> {
    if !on() {
        return None;
    }
    let c = &t.kit.c;
    Some(slot(
        key,
        AURORA,
        [pack(c.bg_accent), pack(c.border_focus), pack(c.icon_accent), AURORA_INTENSITY],
    ))
}

/// The aurora's speed, which the compositor reads with the mark.
pub const AURORA_PACE: f32 = AURORA_SPEED;

// Why: S3, the arrival glow: a request that arrives glows its edge once in
// the accent and fades over Fluent's `emphasis` (333 ms, the motion token
// of the same name); it plays once and is released, never looping.
const ONCE: &[Beat] = &[Beat::new(0.0).opacity(1.0), Beat::new(0.333).opacity(0.0)];

#[must_use]
pub fn arrival(t: &Tokens, el: El) -> El {
    if !on() {
        return el;
    }
    let glow = slot(
        "arrival-glow",
        GLOW,
        [pack(t.kit.c.border_focus), GLOW_INTENSITY, GLOW_REACH, 0.0],
    )
    .effect_bleed(GLOW_REACH)
    .animated_changes()
    .looping(LoopSpec::sequence(Sequence::new(ONCE).release()));
    el.child(glow)
}

// Why: S4, the drop target: while files are dragged over the window the
// composer's edge glows steadily in the accent.
#[must_use]
pub fn drop_target(t: &Tokens, el: El, over: bool) -> El {
    if !over || !on() {
        return el;
    }
    el.child(
        slot(
            "drop-glow",
            GLOW,
            [pack(t.kit.c.border_focus), GLOW_INTENSITY, GLOW_REACH, 1.0],
        )
        .effect_bleed(GLOW_REACH),
    )
}
