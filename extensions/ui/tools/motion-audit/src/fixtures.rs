//! Deliberately broken flows the self-test runs; each must fail the audit. A
//! popped overlay mounts and leaves in one frame with no transition.

use systemprompt_ui_components::theme::current;
use systemprompt_ui_components::theme::rune::{Cx, El, Transition, col};

use systemprompt_ui_tour::cell::COMPACT;

use crate::flow::{Act, Audit, Flow, Reversible};

/// Whether the broken overlay is shown.
#[derive(Debug, Default)]
pub struct Overlay {
    pub open: bool,
}

fn show(s: &mut Overlay) {
    s.open = true;
}

fn hide(s: &mut Overlay) {
    s.open = false;
}

// Why: a panel with its presence transition turned off, so it appears
// and vanishes between two frames: the pop U1 refuses.
fn popped(s: &Overlay, cx: &mut Cx<Overlay>) -> El {
    let t = current().tokens(cx.system_dark());
    let mut page = col().key("page").w_full().h_full().fill(t.kit.c.page);
    if s.open {
        let panel = col()
            .key("panel")
            .w_full()
            .h_full()
            .fill(t.kit.c.text_base)
            .transition(Transition::none());
        page = page.child(panel);
    }
    page
}

pub static POPPED_OVERLAY: Flow<Overlay> = Flow {
    id: "fixture-popped-overlay",
    purpose: "An overlay with no transition (must fail U1 and U2)",
    seed: Overlay::default,
    view: popped,
    viewport: COMPACT,
    acts: &[Act::Intent(show), Act::Intent(hide)],
    transitions: &[Reversible {
        name: "popped-overlay",
        forward: show,
        back: hide,
    }],
};

pub fn all() -> [&'static dyn Audit; 1] {
    [&POPPED_OVERLAY]
}
