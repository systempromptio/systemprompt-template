//! The model modal's head: its title leading and a quiet close button
//! (no fill at rest) trailing,
//! the one way out a pointer has besides a press outside the panel.

use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::rune::{El, Tx, row};
use systemprompt_ui_components::typography;

use super::body::PickerCtx;
use super::strings::PickWords;
use super::view::dismiss;

pub(crate) fn head<S: 'static>(ctx: &PickerCtx<S>) -> El {
    let t = &*ctx.t;
    let s = &t.layout.space;
    let host = ctx.host;
    let close = IconButtonProps::new(
        format!("{}-close", ctx.key),
        t.kit.glyph.close,
        PickWords::Close.text(ctx.locale),
    )
    .kind(IconButtonKind::Ghost)
    .view(t, |_: &mut S| {})
    .on_press_tx(move |st: &mut S, tx: &mut Tx| dismiss(host, st, tx));
    row()
        .key(format!("{}-head", ctx.key))
        .w_full()
        .px(s.md)
        .pt(s.md)
        .pb(s.xs)
        .gap(s.sm)
        .center_y()
        .child(
            typography::item_title(t, ctx.size, PickWords::ModelTitle.text(ctx.locale))
                .key(format!("{}-title", ctx.key))
                .role("heading")
                .level(2)
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .truncate(),
        )
        .child(close)
}
