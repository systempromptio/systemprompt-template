//! The mark drawn in its pieces, each on its own layer over the same square so
//! it turns about the mark's centre: the tile, the chevron and the slash. The
//! working line loops the build; the splash plays it once and then reveals
//! the word by a wipe and a short slide. Under reduced motion every piece is
//! drawn at rest and nothing moves.

use crate::feedback::Tone;
use crate::surface::{WORDMARK_GRID, notch_path};
use crate::theme::rune::{
    Anim, Beat, Color, Curve, Easing, El, LineCap, LoopSpec, Path, Sequence, Shape, Transition,
    canvas, el,
};
use crate::theme::{Motion, Tokens};

use super::timeline::{self, CYCLE, MOMENTS, Moment, PIECES, Part, Pose, REST, REST_HOLD};

// Why: the brand icon's grid and strokes, as surface/path.rs traces them
// from storage/files/images/icon.svg; the build needs each stroke apart.
const MARK_GRID: f32 = 32.0;
const CHEVRON: [[f32; 2]; 3] = [[14.0, 10.0], [8.0, 16.0], [14.0, 22.0]];
const SLASH: [[f32; 2]; 2] = [[24.0, 10.0], [18.0, 22.0]];
const STROKE: f32 = 2.5;
// Why: a loop starts on the built mark, so Rune's calm first pose (what a
// repeating sequence holds under the system's reduced motion) is the mark at
// rest; the pieces then jump to their first pose over this sliver.
const JUMP: f64 = 0.001;

/// How the mark moves: the working line's loop, the splash's single build,
/// or not at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Play {
    Loop,
    Once,
    Rest,
}

#[must_use]
pub fn piece_key(key: &str, part: Part) -> String {
    let name = match part {
        Part::Tile => "tile",
        Part::Chevron => "chevron",
        Part::Slash => "slash",
        Part::Name => "name",
    };
    format!("{key}-{name}")
}

fn piece(t: &Tokens, part: Part, side: f32) -> Shape {
    let unit = side / MARK_GRID;
    let tone = Tone::Accent.colors(t);
    let at = |p: [f32; 2]| [p[0] * unit, p[1] * unit];
    let width = STROKE * unit;
    match part {
        Part::Chevron => {
            let path = Path::new()
                .move_to(at(CHEVRON[0]))
                .line_to(at(CHEVRON[1]))
                .line_to(at(CHEVRON[2]));
            Shape::new().stroke_path(&path, width, LineCap::Round, tone.on_solid)
        },
        Part::Slash => {
            let path = Path::new().move_to(at(SLASH[0])).line_to(at(SLASH[1]));
            Shape::new().stroke_path(&path, width, LineCap::Round, tone.on_solid)
        },
        Part::Tile | Part::Name => {
            let radii = t.shapes.brand_mark.map(|r| r * unit);
            Shape::new().fill_path(&notch_path(side, side, radii), tone.solid)
        },
    }
}

const fn beat(pose: Pose, at: f64, easing: Easing) -> Beat {
    Beat::new(at)
        .opacity(pose.opacity)
        .scale(pose.scale)
        .rotate(pose.rotate.to_radians())
        .easing(easing)
}

const EASE: Easing = Motion::DECELERATE;
const FLAT: Easing = Easing::LINEAR;
const HOLD: f64 = REST_HOLD as f64;
const TILE: Moment = MOMENTS[0];
const CHEVRON_AT: Moment = MOMENTS[1];
const SLASH_AT: Moment = MOMENTS[2];

static LOOP_TILE: [Beat; 5] = [
    beat(REST, 0.0, FLAT),
    beat(REST, HOLD, FLAT),
    beat(TILE.from, HOLD + JUMP, FLAT),
    beat(REST, HOLD + TILE.end as f64, EASE),
    beat(REST, CYCLE as f64, FLAT),
];
static LOOP_CHEVRON: [Beat; 6] = [
    beat(REST, 0.0, FLAT),
    beat(REST, HOLD, FLAT),
    beat(CHEVRON_AT.from, HOLD + JUMP, FLAT),
    beat(CHEVRON_AT.from, HOLD + CHEVRON_AT.start as f64, FLAT),
    beat(REST, HOLD + CHEVRON_AT.end as f64, EASE),
    beat(REST, CYCLE as f64, FLAT),
];
static LOOP_SLASH: [Beat; 5] = [
    beat(REST, 0.0, FLAT),
    beat(REST, HOLD, FLAT),
    beat(SLASH_AT.from, HOLD + JUMP, FLAT),
    beat(SLASH_AT.from, HOLD + SLASH_AT.start as f64, FLAT),
    beat(REST, HOLD + SLASH_AT.end as f64, EASE),
];
static ONCE_TILE: [Beat; 2] = [
    beat(TILE.from, 0.0, FLAT),
    beat(REST, TILE.end as f64, EASE),
];
static ONCE_CHEVRON: [Beat; 3] = [
    beat(CHEVRON_AT.from, 0.0, FLAT),
    beat(CHEVRON_AT.from, CHEVRON_AT.start as f64, FLAT),
    beat(REST, CHEVRON_AT.end as f64, EASE),
];
static ONCE_SLASH: [Beat; 3] = [
    beat(SLASH_AT.from, 0.0, FLAT),
    beat(SLASH_AT.from, SLASH_AT.start as f64, FLAT),
    beat(REST, SLASH_AT.end as f64, EASE),
];

const fn beats(play: Play, part: Part) -> &'static [Beat] {
    match (play, part) {
        (Play::Loop, Part::Tile | Part::Name) => &LOOP_TILE,
        (Play::Loop, Part::Chevron) => &LOOP_CHEVRON,
        (Play::Loop, Part::Slash) => &LOOP_SLASH,
        (Play::Once | Play::Rest, Part::Tile | Part::Name) => &ONCE_TILE,
        (Play::Once | Play::Rest, Part::Chevron) => &ONCE_CHEVRON,
        (Play::Once | Play::Rest, Part::Slash) => &ONCE_SLASH,
    }
}

fn reduced() -> bool {
    crate::environment::get().reduced_motion
}

// Why: The mark `side` points square in its pieces; decoration, hidden from
// readers, since the line beside it says what is happening.
#[must_use]
pub fn mark(t: &Tokens, key: impl Into<String>, side: f32, play: Play) -> El {
    let key = key.into();
    let none = t.layout.space.none;
    let still = play == Play::Rest || reduced();
    let pieces = PIECES.map(|part| {
        let layer = canvas(piece(t, part, side))
            .key(piece_key(&key, part))
            .absolute(none, none)
            .size(side, side)
            .a11y_hidden();
        if still {
            return layer;
        }
        let frames = match play {
            Play::Loop => Sequence::new(beats(play, part)).repeating(),
            Play::Once | Play::Rest => Sequence::new(beats(play, part)),
        };
        layer
            .animated_changes()
            .transition(Transition::none())
            .looping(LoopSpec::sequence(frames))
    });
    el().key(key)
        .size(side, side)
        .a11y_hidden()
        .children(pieces)
}

// Why: The word revealed as DynWork's name is: from its moment, a cover in
// `ground` wipes off it from the leading edge while it slides in a short
// way, both on the theme's ease-out.
#[must_use]
pub fn name_reveal(
    t: &Tokens,
    key: &str,
    word: El,
    (width, height): (f32, f32),
    ground: Color,
) -> El {
    let none = t.layout.space.none;
    let frame = el()
        .key(key.to_owned())
        .size(width, height)
        .clip_rounded(t.layout.radius_none);
    if reduced() {
        return frame.child(word);
    }
    let m = timeline::moment(Part::Name);
    let tween = Anim::from(Curve::tween(m.end - m.start, t.motion.decelerate));
    let slide = |part: El, dx: f32| {
        crate::motion::entering_after(
            part.animated_changes()
                .transition(Transition::asymmetric(
                    Transition::offset(dx, none),
                    Transition::none(),
                ))
                .transition_motion(tween, Anim::INSTANT),
            m.start,
        )
    };
    let cover = el()
        .key(format!("{key}-cover"))
        .absolute(width, none)
        .size(width, height)
        .fill(ground)
        .a11y_hidden();
    frame
        .child(slide(word, m.from.x * height))
        .child(slide(cover, -width * m.from.clip))
}

// Why: The splash's opening: the wordmark `width` wide with its mark built
// once in its pieces over the word's own mark (on a patch of `ground`), then
// the word revealed. `logo` is the caller's wordmark at that width.
#[must_use]
pub fn opening(t: &Tokens, key: &str, logo: El, width: f32, ground: Color) -> El {
    let none = t.layout.space.none;
    let height = WORDMARK_GRID[1] * width / WORDMARK_GRID[0];
    el().key(key.to_owned())
        .size(width, height)
        .a11y_hidden()
        .child(name_reveal(
            t,
            &format!("{key}-name"),
            logo,
            (width, height),
            ground,
        ))
        .child(
            el().key(format!("{key}-patch"))
                .absolute(none, none)
                .size(height, height)
                .fill(ground),
        )
        .child(mark(t, format!("{key}-mark"), height, Play::Once).absolute(none, none))
}
