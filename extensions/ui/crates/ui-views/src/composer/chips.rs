//! The chips along the composer's top: each attached file, and the model
//! chip that opens the model picker. Adding or removing one is instant.

use systemprompt_screens::run::AttachmentInput;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::state::attachment_name;
use super::{ComposerIntent, ComposerState, Dispatch, strings};
use crate::look;
use crate::transcript::RowRef;
use systemprompt_ui_components::size_class::SizeClass;

fn chip<S: 'static>(t: &Tokens, i: usize, name: String, size: SizeClass, send: Dispatch<S>) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let target = RowRef(name.clone());
    let remove = IconButtonProps::new("remove", k.glyph.close, strings::remove(&name))
        .kind(IconButtonKind::Ghost)
        .view(t, move |state: &mut S| {
            send(state, ComposerIntent::RemoveAttachment(target.clone()));
        })
        .min_w(look::hit(t, size))
        .min_h(look::hit(t, size));
    row()
        .key(format!("chip-{i}-{name}"))
        .role("group")
        .label(name.clone())
        .gap(s.xxs)
        .pl(s.sm)
        .center_y()
        .radius(t.layout.control_radius)
        .fill(k.c.layer_02)
        .child(
            icon(&glyphs::FILE, t.icons.sm)
                .color(k.c.icon_muted)
                .a11y_hidden(),
        )
        .child(
            text(name)
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_base)
                .truncate()
                .shrink()
                .a11y_hidden(),
        )
        .child(remove)
}

pub fn attachments<S: 'static>(
    t: &Tokens,
    files: &[AttachmentInput],
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    row()
        .key("composer-chips")
        .role("list")
        .label(strings::ATTACHMENTS)
        .w_full()
        .gap(t.layout.space.xs)
        .flex_wrap()
        .children(
            files
                .iter()
                .enumerate()
                .map(|(i, file)| chip(t, i, attachment_name(file), size, send)),
        )
}

// Why: The model chip's key: the model picker anchors to it by this key,
// whatever opener the host recorded.
pub const MODEL_CHIP_KEY: &str = "model-chip";

// Why: the chip opens the model picker, so it is marked expanded while
// that picker is open.
pub fn model<S: 'static>(
    t: &Tokens,
    composer: &ComposerState,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let name = composer.model.as_deref();
    let k = &t.kit;
    let s = &t.layout.space;
    let shown = name.unwrap_or(strings::NO_MODEL);
    let label = name.map_or_else(|| strings::NO_MODEL.to_owned(), strings::model);
    // Why: a desktop's chip leads with the model's mark, so the action row
    // reads as glyph, name, chevron; a phone's row has no room for it.
    let mark = (!size.is_compact()).then(|| {
        icon(&glyphs::SPARKLE, t.icons.sm)
            .key("model-mark")
            .color(k.c.icon_muted)
            .a11y_hidden()
    });
    row()
        .key(MODEL_CHIP_KEY)
        .role("button")
        .label(label)
        .expanded(composer.picking_model)
        .focusable(true)
        .min_h(crate::look::control_height(t, size))
        .px(s.sm)
        .gap(s.xxs)
        .center_y()
        .radius(t.layout.control_radius)
        .hover_fill(k.c.hover)
        .on_press(move |state: &mut S| send(state, ComposerIntent::PickModel))
        .children(mark)
        .child(
            text(shown.to_owned())
                .key("model-name")
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_muted)
                .truncate()
                .shrink()
                .a11y_hidden(),
        )
        .child(
            icon(&glyphs::CHEVRON_DOWN, t.icons.sm)
                .color(k.c.icon_muted)
                .a11y_hidden(),
        )
}
