//! Surfaces, the signed-out splash's ambient moment (native bar section 4.2,
//! S2):
//!
//! the instance at the centre and the four surfaces it governs around it
//! (desktop, phone, terminal, web), joined by hairlines.
//!
//! Where the signature moments run, a request travels in along each line and a
//! decision travels back, one line after another on a fifteen second round; the
//! decision on one line is the accent, a refusal. Otherwise the figure is
//! still: the same hub, surfaces and lines with nothing travelling, drawn the
//! same on the CPU and GPU renderers.
//!
//! The figure is a fixed size, so a loop's travel is a constant: a beat list
//! is static and cannot read a token.

use crate::feedback::Tone;
use crate::glyphs;
use crate::surface::brand_mark;
use crate::theme::Tokens;
use crate::theme::rune::{Beat, Color, El, Icon, LoopSpec, Sequence, Transition, el, icon};

pub const WIDTH: f32 = 300.0;
pub const HEIGHT: f32 = 220.0;

// Why: the hub's and a surface's diameters, and the clear space between a
// disc and the end of its line, in points.
const HUB: f32 = 52.0;
const NODE: f32 = 36.0;
const CLEAR: f32 = 6.0;
// Why: a travelling mark is a small disc, large enough to follow and
// small enough to read as a signal on the line, not as a control.
const DOT: f32 = 5.0;

const CX: f32 = WIDTH / 2.0;
const CY: f32 = HEIGHT / 2.0;
// Why: how far a surface's centre sits from the hub's, across and down.
const REACH_X: f32 = 114.0;
const REACH_Y: f32 = 84.0;
// Why: a line runs from a surface's disc to the hub's, clear of both.
const RUN_X: f32 = REACH_X - HUB / 2.0 - NODE / 2.0 - CLEAR * 2.0;
const RUN_Y: f32 = REACH_Y - HUB / 2.0 - NODE / 2.0 - CLEAR * 2.0;

// Why: one round, in seconds: each line's request sets off three seconds
// after the last, fades in, travels, fades out at the hub, and its
// decision returns after a short hold; slow enough to read, never busy.
// The round outlasts the last line's return, and the first sets off a
// moment in, so every beat's time is later than the one before it.
const ROUND: f64 = 15.0;
const START: f64 = 0.2;
const STEP: f64 = 3.0;
const FADE: f64 = 0.35;
const TRAVEL: f64 = 1.6;
const HOLD: f64 = 0.3;
const BACK: f64 = FADE * 2.0 + TRAVEL + HOLD;

// Why: one trip along a line: hidden until `lead`, in, across by
// `(dx, dy)`, out, then hidden for the rest of the round.
const fn trip(lead: f64, dx: f32, dy: f32) -> [Beat; 6] {
    [
        Beat::new(0.0).opacity(0.0),
        Beat::new(lead).opacity(0.0),
        Beat::new(lead + FADE).opacity(1.0),
        Beat::new(lead + FADE + TRAVEL)
            .translate(dx, dy)
            .opacity(1.0),
        Beat::new(lead + FADE * 2.0 + TRAVEL)
            .translate(dx, dy)
            .opacity(0.0),
        Beat::new(ROUND).opacity(0.0),
    ]
}

static IN_DESKTOP: [Beat; 6] = trip(START, RUN_X, 0.0);
static OUT_DESKTOP: [Beat; 6] = trip(START + BACK, -RUN_X, 0.0);
static IN_PHONE: [Beat; 6] = trip(START + STEP, 0.0, RUN_Y);
static OUT_PHONE: [Beat; 6] = trip(START + STEP + BACK, 0.0, -RUN_Y);
static IN_TERMINAL: [Beat; 6] = trip(START + STEP * 2.0, -RUN_X, 0.0);
static OUT_TERMINAL: [Beat; 6] = trip(START + STEP * 2.0 + BACK, RUN_X, 0.0);
static IN_WEB: [Beat; 6] = trip(START + STEP * 3.0, 0.0, -RUN_Y);
static OUT_WEB: [Beat; 6] = trip(START + STEP * 3.0 + BACK, 0.0, RUN_Y);

// Why: one surface: its glyph, which way its centre lies from the hub's
// (and whether that is across or down), and its two trips. `refused` marks the
// one whose decision is the accent.
struct Spoke {
    name: &'static str,
    glyph: &'static Icon,
    side: [f32; 2],
    across: bool,
    request: &'static [Beat],
    decision: &'static [Beat],
    refused: bool,
}

static SPOKES: [Spoke; 4] = [
    Spoke {
        name: "desktop",
        glyph: &glyphs::MONITOR,
        side: [-1.0, 0.0],
        across: true,
        request: &IN_DESKTOP,
        decision: &OUT_DESKTOP,
        refused: false,
    },
    Spoke {
        name: "phone",
        glyph: &glyphs::PHONE,
        side: [0.0, -1.0],
        across: false,
        request: &IN_PHONE,
        decision: &OUT_PHONE,
        refused: false,
    },
    Spoke {
        name: "terminal",
        glyph: &glyphs::TERMINAL,
        side: [1.0, 0.0],
        across: true,
        request: &IN_TERMINAL,
        decision: &OUT_TERMINAL,
        refused: true,
    },
    Spoke {
        name: "web",
        glyph: &glyphs::GLOBE,
        side: [0.0, 1.0],
        across: false,
        request: &IN_WEB,
        decision: &OUT_WEB,
        refused: false,
    },
];

fn disc(t: &Tokens, key: String, centre: [f32; 2], side: f32, child: El) -> El {
    let c = &t.kit.c;
    el().key(key)
        .absolute(centre[0] - side / 2.0, centre[1] - side / 2.0)
        .size(side, side)
        .radius(t.layout.radius_full)
        .fill(c.layer_01)
        .border(t.layout.edge, c.border_strong)
        .center()
        .child(child)
}

fn travelling(key: String, at: [f32; 2], ink: Color, beats: &'static [Beat]) -> El {
    el().key(key)
        .absolute(at[0] - DOT / 2.0, at[1] - DOT / 2.0)
        .size(DOT, DOT)
        .radius(DOT)
        .fill(ink)
        .animated_changes()
        .transition(Transition::none())
        .looping(LoopSpec::sequence(Sequence::new(beats).repeating()))
}

fn spoke(t: &Tokens, key: &str, s: &Spoke, live: bool) -> Vec<El> {
    let c = &t.kit.c;
    let [sx, sy] = s.side;
    let centre = [f32::mul_add(sx, REACH_X, CX), f32::mul_add(sy, REACH_Y, CY)];
    let run = if s.across { RUN_X } else { RUN_Y };
    // Why: the ends of the line: `outer` beside the surface, `inner`
    // beside the hub.
    let from_hub = HUB / 2.0 + CLEAR;
    let inner = [
        f32::mul_add(sx, from_hub, CX),
        f32::mul_add(sy, from_hub, CY),
    ];
    let outer = [
        f32::mul_add(sx, run, inner[0]),
        f32::mul_add(sy, run, inner[1]),
    ];
    let weight = t.layout.hairline;
    let stroke = if s.across {
        el().absolute(inner[0].min(outer[0]), CY - weight / 2.0)
            .size(run, weight)
    } else {
        el().absolute(CX - weight / 2.0, inner[1].min(outer[1]))
            .size(weight, run)
    };
    let mut parts = vec![
        stroke
            .key(format!("{key}-stroke-{}", s.name))
            .fill(c.border_base),
        disc(
            t,
            format!("{key}-{}", s.name),
            centre,
            NODE,
            icon(s.glyph, t.icons.sm).color(c.icon_muted),
        ),
    ];
    if live {
        let decision = if s.refused {
            Tone::Accent.colors(t).solid
        } else {
            c.text_base
        };
        parts.push(travelling(
            format!("{key}-request-{}", s.name),
            outer,
            c.icon_muted,
            s.request,
        ));
        parts.push(travelling(
            format!("{key}-decision-{}", s.name),
            inner,
            decision,
            s.decision,
        ));
    }
    parts
}

// Why: the figure, keyed `key` (the splash passes the ambient moment's
// key, so the tour reads its loops as that one moment). `live` is whether
// the signature moments run on this frame and motion is not reduced; the
// caller decides it, the figure only draws.
#[must_use]
pub fn surfaces(t: &Tokens, key: &str, live: bool) -> El {
    let hub = disc(
        t,
        format!("{key}-hub"),
        [CX, CY],
        HUB,
        brand_mark(t, format!("{key}-mark"), t.icons.lg),
    );
    let spokes = SPOKES.iter().flat_map(|s| spoke(t, key, s, live));
    el().key(key.to_owned())
        .size(WIDTH, HEIGHT)
        .a11y_hidden()
        .children(spokes)
        .child(hub)
}
