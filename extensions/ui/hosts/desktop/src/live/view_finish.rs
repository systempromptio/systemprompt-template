//! The parts every shell shares, finished: the sign-in gate, the drawers,
//! motion, the safe area and the caption.

use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::Cx;
use systemprompt_ui_views::frame::{FrameParts, SizeClass};
use systemprompt_ui_views::signin::{Insets, SignInModel, sign_in};

use super::super::{LiveApp, gate};
use super::address;

// Why: what every shell shares: the sign-in gate, the drawers, motion, the safe
// area and the caption; `edges` is the width and the trailing buttons' share.
pub(super) fn finish(
    app: &LiveApp,
    cx: &Cx<LiveApp>,
    (t, size): (&'static Tokens, SizeClass),
    mut parts: FrameParts,
    edges: [f32; 2],
) -> FrameParts {
    let [width, caption_trailing] = edges;
    let safe = cx.safe_area();
    let known = gate::known(&app.accounts);
    if let Some(g) = &app.gate {
        let signin = SignInModel {
            locale: app.locale,
            stage: g.shown(&app.address.text),
            address: &app.address,
            default_instance: app.default_instance.as_deref(),
            known: &known,
            insets: Insets {
                keyboard: cx.keyboard_inset(),
                safe_bottom: safe[2],
                caption_trailing,
                reduced_motion: cx.is_reduced_motion(),
            },
        };
        parts.gate = Some(sign_in(t, &signin, address, size, gate::apply));
    }
    parts.drawer = app.drawer;
    parts.reduced_motion = cx.is_reduced_motion();
    // Why: the frame keeps its contents above the keyboard as well as the
    // system's safe area.
    parts.safe_area = [safe[0], safe[1], safe[2] + cx.keyboard_inset(), safe[3]];
    parts.width = width;
    parts.caption_trailing = caption_trailing;
    parts
}
