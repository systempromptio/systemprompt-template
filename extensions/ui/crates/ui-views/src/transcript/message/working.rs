//! The assistant's working line, alive while its turn works: the
//! systemprompt.io mark building over and over beside the word, and three
//! dots pulsing in turn once a reply has started with no words yet. Under
//! reduced motion the mark is drawn built and the dots rest at three fixed
//! strengths. A finished reply carries a quiet check where its agent's name
//! sits.

use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::dot_ink;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::mark_build::{self, Play};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LoopSpec, Transition, el, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::super::strings::TranscriptWords as W;

const MARK_KEY: &str = "working-mark";
const DOTS_KEY: &str = "working-dots";
const DONE_KEY: &str = "reply-done";

// Why: DynWork's dots (chat-parts.ts): each pulses from a quarter to full
// strength, a sixth of the period after the one before; still, they rest
// at 40, 70 and 100 percent.
const DOT_LOW: f32 = 0.25;
const DOT_LAG: [f64; 3] = [0.0, 1.0 / 6.0, 1.0 / 3.0];
const DOT_STILL: [f32; 3] = [0.4, 0.7, 1.0];

fn reduced() -> bool {
    systemprompt_ui_components::environment::get().reduced_motion
}

fn dots(t: &Tokens) -> El {
    let side = t.layout.space.xs;
    let period = f64::from(t.motion.pulse_period);
    let still = reduced();
    let each = DOT_LAG
        .into_iter()
        .zip(DOT_STILL)
        .enumerate()
        .map(|(i, (lag, rest))| {
            let dot = el()
                .key(format!("working-dot-{i}"))
                .size(side, side)
                .radius(t.layout.radius_full)
                .fill(dot_ink(t, Tone::Neutral));
            if still {
                dot.opacity(rest)
            } else {
                dot.animated_changes()
                    .transition(Transition::none())
                    .looping(LoopSpec::opacity(period, period * lag, DOT_LOW, 1.0))
            }
        });
    row()
        .key(DOTS_KEY)
        .gap(t.layout.space.xxs)
        .center_y()
        .a11y_hidden()
        .children(each)
}

// Why: The line a reply shows while its turn works and before its first
// word: the building mark, the word, and with `started` the dots that say
// the reply is under way.
pub(crate) fn line(
    t: &Tokens,
    (l, size): (Locale, SizeClass),
    key: &'static str,
    started: bool,
) -> El {
    let body = TextRole::Body.style(t, size);
    let mut line = row()
        .key(key)
        .role("status")
        .label(W::Working.text(l))
        .h(body.line_height)
        .gap(t.layout.space.xs)
        .center_y()
        .child(mark_build::mark(t, MARK_KEY, t.icons.md, Play::Loop))
        .child(
            text(W::Working.text(l))
                .font(body)
                .color(t.kit.c.text_muted)
                .a11y_hidden(),
        );
    if started {
        line = line.child(dots(t));
    }
    line
}

// Why: a finished reply's quiet check, in the success ink at the meta size,
// so a glance down the column finds where each turn ended.
pub(crate) fn done(t: &Tokens) -> El {
    icon(&glyphs::CHECK, t.icons.sm)
        .key(DONE_KEY)
        .color(dot_ink(t, Tone::Success))
        .a11y_hidden()
}
