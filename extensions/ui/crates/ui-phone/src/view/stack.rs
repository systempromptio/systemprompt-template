//! The page area: the screen on top of the route stack, and at Compact the
//! page it covers drawn under it, so a push slides the new page in from the
//! trailing edge over the old one, which drifts toward the leading side and
//! dims, and a pop reverses it. A drag from the leading edge pulls the top
//! page off with the finger; its release completes or cancels from position
//! and velocity. Under reduced motion all of it lands at once. At Regular a
//! pushed page sits beside its list, with no slide.

use systemprompt_ui_components::layout::hairline;
use systemprompt_ui_components::motion;
use systemprompt_ui_components::theme::rune::{Drag, El, Phase, Transition, Tx, col, row};

use super::{
    Ctx, approvals, brain, chat, governance, home, knowledge, library, notices, remote, runs,
    scheduled, signin,
};
use crate::route::Screen;
use crate::state::PhoneState;

// Why: The key of [`super::keyboard_lift`]'s wrapper.
pub const KEYBOARD_LIFT_KEY: &str = "keyboard-lift";

// Why: The key of the layer a screen's page is drawn in at Compact.
#[must_use]
pub fn layer_key(screen: &Screen) -> String {
    format!("layer-{}", screen.key())
}

// Why: The page for one screen.
fn screen_view(c: &Ctx<'_>, s: &PhoneState, screen: &Screen) -> El {
    match screen {
        Screen::SignIn => signin::sign_in(c, s),
        Screen::Home => home::home(c, s),
        Screen::Approvals => approvals::queue(c, s),
        Screen::Approval(id) => approvals::request(c, s, id),
        Screen::Runs => runs::list(c, s),
        Screen::Run(_) => runs::detail(c, s),
        Screen::StartRun => runs::start(c, s),
        Screen::Schedules
        | Screen::NewSchedule
        | Screen::Schedule(_)
        | Screen::ScheduleCredentials => scheduled::page(c, s, screen),
        Screen::Chat => chat::chat(c, s),
        Screen::Inbox => notices::inbox(c, s),
        Screen::Notice(id) => notices::notice(c, s, id),
        Screen::Governance => governance::decisions(c, s),
        Screen::Decision(id) => governance::decision(c, s, id),
        Screen::Brain => brain::brain(c, s),
        Screen::Fact(_) => brain::fact(c, s),
        Screen::Documents => library::documents(c, s),
        Screen::Document(_) => library::document(c, s),
        Screen::Library => library::library(c, s),
        Screen::LibraryDocument(_) => library::reader(c, s),
        Screen::Knowledge => knowledge::knowledge(c, s),
        Screen::KnowledgeDocument(_) => knowledge::reader(c, s),
        Screen::Preferences => library::preferences(c, s),
        Screen::Setting(section) => library::setting(c, s, *section),
        Screen::Remote => remote::remote::<PhoneState>(c, &s.remote),
    }
}

fn layer(c: &Ctx<'_>, s: &PhoneState, screen: &Screen) -> El {
    let sp = &c.t.layout.space;
    col()
        .key(layer_key(screen))
        .absolute(sp.none, sp.none)
        .w_full()
        .h_full()
        .fill(c.t.phone.canvas)
        .child(motion::still(screen_view(c, s, screen).key(screen.key())))
}

// Why: the width a pushed page travels: the viewport's, so it starts and
// ends just past the trailing edge.
const fn travel(s: &PhoneState) -> f32 {
    s.viewport.0.max(1.0)
}

fn compact(c: &Ctx<'_>, s: &PhoneState, top: &Screen) -> El {
    let sp = &c.t.layout.space;
    let width = travel(s);
    let cover = motion::Cover {
        shown: s.routes.shown(),
        width,
        dragging: s.routes.is_dragging_back(),
        settle: motion::nav(c.t, c.reduced),
    };
    let stack = col().key("nav-stack").w_full().h_full();
    let Some(below) = s.routes.below() else {
        // Why: a root's layer is moving too, so when a push covers it (or a
        // pop uncovers it) its drift runs on the same curve.
        let root = motion::moving(layer(c, s, top))
            .offset(sp.none, sp.none)
            .offset_motion(cover.curve())
            .transition(Transition::none());
        return stack.child(root);
    };
    let under = motion::moving(layer(c, s, below))
        .offset(motion::drift_offset(c.t, cover.shown, width), sp.none)
        .offset_motion(cover.curve())
        .transition(Transition::none())
        .a11y_hidden()
        .child(motion::dim(c.t, "nav-dim", c.t.phone.scrim, cover));
    stack
        .child(under)
        .child(motion::push(c.t, layer(c, s, top), cover))
}

// Why: The page area for the screen on top of the stack.
pub(super) fn page(c: &Ctx<'_>, s: &PhoneState, screen: &Screen) -> El {
    if c.size.is_compact() {
        return compact(c, s, screen);
    }
    let detail = screen_view(c, s, screen).key(screen.key());
    if !screen.beside_its_list() {
        return detail;
    }
    let root = s.routes.root();
    let sp = &c.t.layout.space;
    row()
        .key("split")
        .w_full()
        .h_full()
        .child(
            col()
                .key("split-list")
                .w_frac(0.5)
                .h_full()
                .border_sides(
                    [sp.none, hairline(c.t), sp.none, sp.none],
                    c.t.kit.c.border_base,
                )
                .child(screen_view(c, s, root).key(root.key())),
        )
        .child(col().key("split-detail").grow(1.0).h_full().child(detail))
}

// Why: The back drag on a pushed page at Compact: the top page follows the
// finger across `width`, and the release pops it or puts it back.
pub(super) fn back_drag(
    width: f32,
    lookahead: f32,
) -> impl Fn(&mut PhoneState, &mut Drag, &mut Tx) {
    move |s: &mut PhoneState, d: &mut Drag, tx: &mut Tx| {
        let pulled = d.dx / width.max(1.0);
        if d.phase != Phase::Up {
            s.routes.drag_back(pulled, tx.clock());
        } else if d.cancelled() {
            s.routes.cancel_back();
        } else if s.routes.release_back(pulled, tx.clock(), lookahead) {
            s.back();
        }
    }
}
