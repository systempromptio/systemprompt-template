//! Deliberately broken flows the self-test runs; each must fail the audit:
//!
//! a list whose rows fade in one after another past Fluent's bound (a stagger)
//! and a card that flies between two places outside a connected animation (a
//! shared-element flight).
//!
//! The Fluent table's own breaches are in `fixtures_fluent`.

use systemprompt_ui_components::theme::current;
use systemprompt_ui_components::theme::rune::{Cx, El, Transition, col, el, row};

use systemprompt_ui_tour::cell::COMPACT;

use crate::flow::{Act, Audit, Flow, Reversible};

/// Whether the broken fixture has been toggled.
#[derive(Debug, Default, Clone, Copy)]
pub struct Toggle {
    pub on: bool,
}

pub(crate) const fn on(s: &mut Toggle) {
    s.on = true;
}

pub(crate) const fn off(s: &mut Toggle) {
    s.on = false;
}

// Why: rows sliding up and fading in, each held back further than the one
// before, 100 ms apart where Fluent allows 20: the stagger N1 refuses.
fn staggered(s: &Toggle, cx: &mut Cx<Toggle>) -> El {
    let t = current().tokens(cx.system_dark());
    let mut list = col().key("list").w_full().fill(t.kit.c.page);
    if s.on {
        list = list.children((0..4u8).map(|i| {
            el().key(format!("row{i}"))
                .h(t.layout.row)
                .w_full()
                .fill(t.kit.c.layer_01)
                .transition(Transition::offset(0.0, 12.0).combined(Transition::opacity()))
                .enter_delay(0.1 * f32::from(i))
        }));
    }
    list
}

pub static STAGGERED_LIST: Flow<Toggle> = Flow {
    id: "fixture-staggered-list",
    purpose: "Rows fade in one after another (must fail: stagger)",
    seed: Toggle::default,
    view: staggered,
    viewport: COMPACT,
    acts: &[Act::Intent(on), Act::Intent(off)],
    transitions: &[],
};

// Why: the same matched card in the top row, then in the bottom one, so
// Rune flies it across: the flight N1 refuses.
fn flown(s: &Toggle, cx: &mut Cx<Toggle>) -> El {
    let t = current().tokens(cx.system_dark());
    let card = |key: &str| {
        el().key(key.to_owned())
            .w(t.layout.row_tall * 3.0)
            .h(t.layout.row_tall)
            .fill(t.kit.c.layer_01)
            .matched("card")
    };
    let mut top = row().key("top").h(t.layout.row_tall * 3.0).w_full();
    let mut bottom = row()
        .key("bottom")
        .h(t.layout.row_tall * 3.0)
        .w_full()
        .justify_end();
    if s.on {
        bottom = bottom.child(card("there"));
    } else {
        top = top.child(card("here"));
    }
    col()
        .key("page")
        .w_full()
        .h_full()
        .fill(t.kit.c.page)
        .child(top)
        .child(bottom)
}

pub static FLOWN_CARD: Flow<Toggle> = Flow {
    id: "fixture-flown-card",
    purpose: "A card flies from one row to another (must fail: flight)",
    seed: Toggle::default,
    view: flown,
    viewport: COMPACT,
    acts: &[Act::Intent(on), Act::Intent(off)],
    transitions: &[Reversible {
        name: "flown-card",
        forward: on,
        back: off,
    }],
};

pub fn all() -> [&'static dyn Audit; 5] {
    [
        &STAGGERED_LIST,
        &FLOWN_CARD,
        &crate::fixtures_fluent::OFF_TOKEN_MENU,
        &crate::fixtures_fluent::SCALED_MENU,
        &crate::fixtures_fluent::SIGNATURE_OFF,
    ]
}
