//! A cell's stored look, read from the engine's style JSON: bold and italic,
//! an underline or a strike, and its ink and fill as one of the theme's
//! tones. Black is the engine's default ink, so it is left to the theme and
//! stays readable on a dark page; a cell with a fill keeps its own ink. The
//! stored colour itself is never drawn: the cell reads in the product's own
//! palette, the nearest tone standing for it.

use serde_json::Value;

/// The theme tone a stored colour is drawn in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CellTone {
    Neutral,
    Red,
    Amber,
    Green,
    Blue,
}

/// The weight and slant of a cell's text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct CellFace {
    pub bold: bool,
    pub italic: bool,
}

/// The line drawn with a cell's text, if any.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum CellRule {
    #[default]
    None,
    Underline,
    Strike,
    Both,
}

/// What a cell's stored style asks the grid to draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct CellLook {
    pub fill: Option<CellTone>,
    pub ink: Option<CellTone>,
    pub face: CellFace,
    pub rule: CellRule,
}

// Why: below this spread between the strongest and the weakest channel a
// colour reads as grey, and is drawn in the neutral tone.
const GREY_SPREAD: u8 = 40;

// JSON: a colour in the engine's style JSON, a `#rrggbb` string.
fn rgb(value: Option<&Value>) -> Option<[u8; 3]> {
    let hex = value?.as_str()?.strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    let channel = |at: usize| u8::from_str_radix(hex.get(at..at + 2)?, 16).ok();
    Some([channel(0)?, channel(2)?, channel(4)?])
}

fn tone([r, g, b]: [u8; 3]) -> CellTone {
    let (top, low) = (r.max(g).max(b), r.min(g).min(b));
    let spread = top - low;
    if spread < GREY_SPREAD {
        return CellTone::Neutral;
    }
    let (rf, gf, bf, d) = (f32::from(r), f32::from(g), f32::from(b), f32::from(spread));
    let sixth = if top == r {
        ((gf - bf) / d).rem_euclid(6.0)
    } else if top == g {
        (bf - rf) / d + 2.0
    } else {
        (rf - gf) / d + 4.0
    };
    let hue = sixth * 60.0;
    if !(20.0..330.0).contains(&hue) {
        CellTone::Red
    } else if hue < 70.0 {
        CellTone::Amber
    } else if hue < 170.0 {
        CellTone::Green
    } else {
        CellTone::Blue
    }
}

impl CellLook {
    // Why: a style that does not parse, or asks for nothing the grid draws,
    // is no look at all, so the cell draws as the theme's plain text.
    #[must_use]
    pub fn parse(json: &str) -> Option<Self> {
        let style: Value = serde_json::from_str(json).ok()?;
        let font = style.get("font");
        let flag =
            |name: &str| font.and_then(|f| f.get(name)).and_then(Value::as_bool) == Some(true);
        let fill = rgb(style.get("fill").and_then(|f| f.get("color")));
        let given = rgb(font.and_then(|f| f.get("color")));
        let ink = given.filter(|c| fill.is_some() || *c != [0, 0, 0]);
        let rule = match (flag("u"), flag("strike")) {
            (false, false) => CellRule::None,
            (true, false) => CellRule::Underline,
            (false, true) => CellRule::Strike,
            (true, true) => CellRule::Both,
        };
        let look = Self {
            fill: fill.map(tone),
            ink: ink.map(tone),
            face: CellFace {
                bold: flag("b"),
                italic: flag("i"),
            },
            rule,
        };
        (look != Self::default()).then_some(look)
    }
}
