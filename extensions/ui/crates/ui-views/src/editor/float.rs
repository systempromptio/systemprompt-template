//! A flyout placed under or over a rectangle in the window: the bubble over
//! a selection and the menus that follow the caret.

use systemprompt_ui_components::anchored_popover::Anchor;
use systemprompt_ui_components::motion;
use systemprompt_ui_components::popover::Placement;
use systemprompt_ui_components::surface::{Material, material};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, el};
use systemprompt_ui_components::theme::rune_kit::popover;

pub(super) fn float(
    t: &Tokens,
    (key, at, placement): (&str, Anchor, Placement),
    content: El,
    layer: &mut Vec<El>,
) {
    let placed = float_in(t, (key, at, placement), content, layer);
    layer.push(placed);
}

// Why: the flyout comes back for the caller to mount where its focus stops
// belong in the reading order; only its anchor goes in the window's layer,
// as the spot is in window coordinates.
pub(super) fn float_in(
    t: &Tokens,
    (key, at, placement): (&str, Anchor, Placement),
    content: El,
    layer: &mut Vec<El>,
) -> El {
    let anchor = format!("{key}-anchor");
    layer.push(
        el().key(anchor.clone())
            .role("none")
            .absolute(at.x, at.y)
            .w(at.w)
            .h(at.h)
            .a11y_hidden(),
    );
    let surface = material(t, content.key(key.to_owned()), Material::Flyout);
    let placed = popover::anchored(
        &t.kit,
        motion::still(surface),
        &anchor,
        placement,
        t.layout.space.xs,
    );
    motion::flyout(t, placed)
}
