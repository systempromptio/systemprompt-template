//! The Fluent table's broken fixtures;
//!
//! each must fail the audit: a menu that fades in over 120 ms (between `fast`
//! and `normal`, no token), a menu that grows from 0.9 of its size (only a
//! dialog grows, from 0.98), and a thinking shimmer drawn while the environment
//! says effects are off (the CPU renderer, reduced transparency).

use systemprompt_ui_components::environment;
use systemprompt_ui_components::theme::rune::{Anim, Curve, Cx, El, Transition, col, el};
use systemprompt_ui_components::theme::{Tokens, current};
use systemprompt_ui_tour::cell::{COMPACT, OPAQUE};

use crate::fixtures::{Toggle, off, on};
use crate::flow::{Act, Flow};

// Why: a fade between two tokens, which no Fluent surface uses.
const OFF_TOKEN_S: f32 = 0.12;
// Why: a growth far past a dialog's 0.98, on a surface that is no dialog.
const GROWN_FROM: f32 = 0.9;
const SHIMMER: &str = "shimmer";

fn page(t: &Tokens, s: &Toggle, part: El) -> El {
    let mut page = col().key("page").w_full().h_full().fill(t.kit.c.page);
    if s.on {
        page = page.child(part);
    }
    page
}

fn menu(t: &Tokens) -> El {
    el().key("menu")
        .role("menu")
        .w(t.layout.row_tall * 4.0)
        .h(t.layout.row_tall * 3.0)
        .fill(t.kit.c.layer_01)
        .animated_changes()
}

fn leave(t: &Tokens) -> Anim {
    Anim::from(Curve::tween(t.motion.fast, t.motion.decelerate))
}

fn off_token(s: &Toggle, cx: &mut Cx<Toggle>) -> El {
    let t = current().tokens(cx.system_dark());
    let enter = Anim::from(Curve::tween(OFF_TOKEN_S, t.motion.decelerate));
    let part = menu(t)
        .transition(Transition::opacity())
        .transition_motion(enter, leave(t));
    page(t, s, part)
}

pub static OFF_TOKEN_MENU: Flow<Toggle> = Flow {
    id: "fixture-off-token-menu",
    purpose: "A menu fades in over 120 ms (must fail: off-token)",
    seed: Toggle::default,
    view: off_token,
    viewport: COMPACT,
    acts: &[Act::Intent(on), Act::Intent(off)],
    transitions: &[],
};

fn scaled(s: &Toggle, cx: &mut Cx<Toggle>) -> El {
    let t = current().tokens(cx.system_dark());
    let enter = Anim::from(Curve::tween(t.motion.normal, t.motion.decelerate));
    let grow = Transition::scale(GROWN_FROM).combined(Transition::opacity());
    let part = menu(t)
        .transition(Transition::asymmetric(grow, Transition::opacity()))
        .transition_motion(enter, leave(t));
    page(t, s, part)
}

pub static SCALED_MENU: Flow<Toggle> = Flow {
    id: "fixture-scaled-menu",
    purpose: "A menu grows from 0.9 of its size (must fail: scale)",
    seed: Toggle::default,
    view: scaled,
    viewport: COMPACT,
    acts: &[Act::Intent(on), Act::Intent(off)],
    transitions: &[],
};

// Why: the view says, as the host does, that effects are off, and draws
// the shimmer anyway.
fn signature(s: &Toggle, cx: &mut Cx<Toggle>) -> El {
    environment::set(OPAQUE);
    let t = current().tokens(cx.system_dark());
    let part = el().key(SHIMMER).w(t.layout.row_tall * 4.0).h(t.layout.row);
    page(t, s, part)
}

pub static SIGNATURE_OFF: Flow<Toggle> = Flow {
    id: "fixture-signature-off",
    purpose: "A shimmer drawn with effects off (must fail: signature)",
    seed: Toggle::default,
    view: signature,
    viewport: COMPACT,
    acts: &[Act::Intent(on), Act::Intent(off)],
    transitions: &[],
};
