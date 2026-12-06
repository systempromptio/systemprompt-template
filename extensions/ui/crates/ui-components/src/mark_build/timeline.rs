//! The systemprompt.io mark building itself, as data: each piece's moment
//! (when it starts and comes to rest, in seconds from the first frame) and the
//! pose it starts from, and the pose of any piece at any time. The splash
//! plays it once; the working line loops it with a rest between builds. The
//! timing is the partner app's splash (`splash.ts` and `chat-parts.ts`), ported
//! onto this product's mark: the tile is the body, the chevron and the slash
//! are the two blades, and the name is the word beside the mark.

use crate::theme::Tokens;
use crate::theme::rune::Easing;

/// A piece of the mark, in the order it builds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Part {
    Tile,
    Chevron,
    Slash,
    Name,
}

/// Where a piece is: turned `rotate` degrees clockwise about the mark's
/// centre, scaled, faded, moved `x` shares of the mark's side, and with
/// `clip` of it hidden from the trailing edge (1 hides it whole).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub rotate: f32,
    pub scale: f32,
    pub opacity: f32,
    pub x: f32,
    pub clip: f32,
}

/// Every piece at rest: the built mark.
pub const REST: Pose = Pose {
    rotate: 0.0,
    scale: 1.0,
    opacity: 1.0,
    x: 0.0,
    clip: 0.0,
};

/// When a piece moves, and the pose it moves from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moment {
    pub part: Part,
    pub start: f32,
    pub end: f32,
    pub from: Pose,
}

// Why: the two strokes start smaller and less turned than the tile, so the
// tile lands first and the strokes settle into it (DynWork's blades).
const STROKE_FROM: Pose = Pose {
    rotate: -80.0,
    scale: 0.7,
    opacity: 0.0,
    x: 0.0,
    clip: 0.0,
};

// Why: DynWork's moments in seconds from the first frame; the name moves
// 8 points at a 44 point mark, kept here as that share of the side.
pub const MOMENTS: [Moment; 4] = [
    Moment {
        part: Part::Tile,
        start: 0.0,
        end: 0.83,
        from: Pose {
            rotate: -120.0,
            scale: 0.55,
            opacity: 0.0,
            x: 0.0,
            clip: 0.0,
        },
    },
    Moment {
        part: Part::Chevron,
        start: 0.52,
        end: 1.25,
        from: STROKE_FROM,
    },
    Moment {
        part: Part::Slash,
        start: 0.83,
        end: 1.56,
        from: STROKE_FROM,
    },
    Moment {
        part: Part::Name,
        start: 1.66,
        end: 2.4,
        from: Pose {
            rotate: 0.0,
            scale: 1.0,
            opacity: 1.0,
            x: -0.18,
            clip: 1.0,
        },
    },
];

/// The mark's three pieces, without the name.
pub const PIECES: [Part; 3] = [Part::Tile, Part::Chevron, Part::Slash];

/// When the mark's last piece comes to rest.
pub const BUILT: f32 = 1.56;
/// When the name comes to rest: the splash's whole length.
pub const TOTAL: f32 = 2.4;
// Why: how long the built mark rests before it builds again (chat-parts.ts).
pub const REST_HOLD: f32 = 0.4;
/// One loop of the working mark: the build, then the rest.
pub const CYCLE: f32 = BUILT + REST_HOLD;

#[must_use]
pub fn moment(part: Part) -> Moment {
    MOMENTS
        .into_iter()
        .find(|m| m.part == part)
        .unwrap_or(MOMENTS[0])
}

fn mix(from: Pose, eased: f32) -> Pose {
    let at = |a: f32, b: f32| (b - a).mul_add(eased, a);
    Pose {
        rotate: at(from.rotate, REST.rotate),
        scale: at(from.scale, REST.scale),
        opacity: at(from.opacity, REST.opacity),
        x: at(from.x, REST.x),
        clip: at(from.clip, REST.clip),
    }
}

// Why: A piece's pose `seconds` after the first frame on `ease`: its first
// pose before its moment, rest after it, the curve in between.
#[must_use]
pub fn frame_on(ease: Easing, part: Part, seconds: f32) -> Pose {
    let m = moment(part);
    let progress = (seconds - m.start) / (m.end - m.start);
    if progress <= 0.0 {
        return m.from;
    }
    if progress >= 1.0 {
        return REST;
    }
    mix(m.from, ease.eval(progress))
}

// Why: every piece moves on the theme's one ease-out curve, never its own.
#[must_use]
pub fn frame(t: &Tokens, part: Part, seconds: f32) -> Pose {
    frame_on(t.motion.decelerate, part, seconds)
}

// Why: The working mark's pose: the build over and over, CYCLE apart. Under
// reduced motion it is the built mark.
#[must_use]
pub fn looped(t: &Tokens, part: Part, seconds: f32, reduced: bool) -> Pose {
    if reduced {
        return REST;
    }
    frame(t, part, seconds.rem_euclid(CYCLE))
}

/// One key of a loop: its place as a share of the cycle, its pose, and
/// whether the theme's curve carries the move into it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Key {
    pub at: f32,
    pub pose: Pose,
    pub eased: bool,
}

// Why: A piece's keys over one loop, as chat-parts.ts's loop(): its first
// pose until its moment, the curve to rest, rest to the end.
#[must_use]
pub fn loop_keys(part: Part) -> [Key; 4] {
    let m = moment(part);
    [
        Key {
            at: 0.0,
            pose: m.from,
            eased: false,
        },
        Key {
            at: m.start / CYCLE,
            pose: m.from,
            eased: false,
        },
        Key {
            at: m.end / CYCLE,
            pose: REST,
            eased: true,
        },
        Key {
            at: 1.0,
            pose: REST,
            eased: false,
        },
    ]
}
