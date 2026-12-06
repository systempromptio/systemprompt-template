//! The mark drawn in its pieces, each on its own layer over the same square so
//! it turns about the mark's centre: the tile, the chevron and the slash. The
//! working line loops the build; the splash plays it once and then reveals
//! the word by a wipe and a short slide. Under reduced motion every piece is
//! drawn at rest and nothing moves.

use std::sync::OnceLock;

use crate::feedback::Tone;
use crate::surface::{WORDMARK_GRID, notch_path};
use crate::theme::Tokens;
use crate::theme::rune::{
    Anim, Beat, Color, Curve, Easing, El, LineCap, LoopSpec, Path, Sequence, Shape, Transition,
    canvas, el,
};

use super::timeline::{self, CYCLE, PIECES, Part, Pose, REST, REST_HOLD};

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

fn loop_beats(ease: Easing, part: Part) -> Vec<Beat> {
    let m = timeline::moment(part);
    let hold = f64::from(REST_HOLD);
    let flat = Easing::LINEAR;
    let mut beats = vec![
        beat(REST, 0.0, flat),
        beat(REST, hold, flat),
        beat(m.from, hold + JUMP, flat),
    ];
    if f64::from(m.start) > JUMP {
        beats.push(beat(m.from, hold + f64::from(m.start), flat));
    }
    let end = hold + f64::from(m.end);
    beats.push(beat(REST, end, ease));
    if f64::from(CYCLE) - end > JUMP {
        beats.push(beat(REST, f64::from(CYCLE), flat));
    }
    beats
}

fn once_beats(ease: Easing, part: Part) -> Vec<Beat> {
    let m = timeline::moment(part);
    let mut beats = vec![beat(m.from, 0.0, Easing::LINEAR)];
    if f64::from(m.start) > JUMP {
        beats.push(beat(m.from, f64::from(m.start), Easing::LINEAR));
    }
    beats.push(beat(REST, f64::from(m.end), ease));
    beats
}

type Beats = [Vec<Beat>; 3];

static LOOPS: OnceLock<Beats> = OnceLock::new();
static ONCE: OnceLock<Beats> = OnceLock::new();

// Why: Rune's sequences hold static beats; the curve is the theme's one
// ease-out, the same in every theme, so the beats are built from it once.
fn beats(
    store: &'static OnceLock<Beats>,
    t: &Tokens,
    build: fn(Easing, Part) -> Vec<Beat>,
    part: Part,
) -> &'static [Beat] {
    let all = store.get_or_init(|| PIECES.map(|p| build(t.motion.decelerate, p)));
    let index = match part {
        Part::Tile | Part::Name => 0,
        Part::Chevron => 1,
        Part::Slash => 2,
    };
    all.get(index).map_or(&[], Vec::as_slice)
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
            Play::Loop => Sequence::new(beats(&LOOPS, t, loop_beats, part)).repeating(),
            Play::Once | Play::Rest => Sequence::new(beats(&ONCE, t, once_beats, part)),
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
