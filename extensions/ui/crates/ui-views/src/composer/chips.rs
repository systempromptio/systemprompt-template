//! The chips along the composer's top: each attached file, entering and
//! leaving on the reflow token while the others move aside, and the model
//! chip that opens the model picker.

use systemprompt_engine::run::AttachmentInput;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::motion;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::state::attachment_name;
use super::{ComposerIntent, Dispatch, strings};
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
    let el = row()
        .key(format!("chip-{i}-{name}"))
        .role("group")
        .label(name.clone())
        .gap(s.xxs)
        .pl(s.sm)
        .center_y()
        .radius(k.radius.sm)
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
        .child(remove);
    motion::reflow(t, el)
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
        .token_motion(t.motion.reflow)
        .children(
            files
                .iter()
                .enumerate()
                .map(|(i, file)| chip(t, i, attachment_name(file), size, send)),
        )
}

// Why: the chosen model's name carries the id its picker row carries, so
// choosing a model flies the row's label into the chip; only the docked
// composer carries it, so the first send is one flight of the surface.
fn name_text(t: &Tokens, size: SizeClass, name: Option<&str>, shown: &str, docked: bool) -> El {
    let k = &t.kit;
    let el = text(shown.to_owned())
        .key(format!("model-name-{shown}"))
        .font(TextRole::Meta.style(t, size))
        .color(k.c.text_muted)
        .truncate()
        .shrink()
        .a11y_hidden();
    let id = name
        .filter(|_| docked)
        .and_then(|id| crate::pickers::chip_match(crate::pickers::PickerKind::Model, id));
    match id {
        Some(id) => el.matched(id).matched_motion(t.motion.morph),
        None => el,
    }
}

pub fn model<S: 'static>(
    t: &Tokens,
    name: Option<&str>,
    size: SizeClass,
    docked: bool,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let shown = name.unwrap_or(strings::NO_MODEL);
    let label = name.map_or_else(|| strings::NO_MODEL.to_owned(), strings::model);
    let el = row()
        .key("model-chip")
        .role("button")
        .label(label)
        .focusable(true)
        .min_h(crate::look::control_height(t, size))
        .px(s.sm)
        .gap(s.xxs)
        .center_y()
        .radius(k.radius.sm)
        .hover_fill(k.c.hover)
        .on_press(move |state: &mut S| send(state, ComposerIntent::PickModel))
        .child(name_text(t, size, name, shown, docked))
        .child(
            icon(&glyphs::CHEVRON_DOWN, t.icons.sm)
                .color(k.c.icon_muted)
                .a11y_hidden(),
        );
    motion::pressable(t, el)
}
