//! The chips along the composer's top: each attached file, and the model
//! chip that opens the model picker. Adding or removing one is instant.

use systemprompt_models::session::run::AttachmentInput;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::held::{Refusal, attachment_words};
use super::state::attachment_name;
use super::strings::ComposerWords as W;
use super::{ComposerIntent, ComposerState, Dispatch};
use crate::look;
use crate::transcript::RowRef;
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;

// Why: `words` is the file's kind and size, or why it was refused, in one
// line after its name; a refused file's words are in the danger ink. `name`
// is the key the host removes by, `shown` what the chip says.
fn chip<S: 'static>(
    t: &Tokens,
    i: usize,
    (name, shown): (String, String),
    words: Option<(String, bool)>,
    (lang, size, send): (Locale, SizeClass, Dispatch<S>),
) -> El {
    let k = &t.kit;
    let label = match &words {
        Some((said, _)) => format!("{shown}, {said}"),
        None => shown.clone(),
    };
    let note = words.map(|(said, refused)| {
        let ink = if refused {
            Tone::Danger.colors(t).fg
        } else {
            k.c.text_muted
        };
        text(said)
            .key("chip-note")
            .font(TextRole::Meta.style(t, size))
            .color(ink)
            .truncate()
            .shrink()
            .a11y_hidden()
    });
    let s = &t.layout.space;
    let target = RowRef(name.clone());
    let remove = IconButtonProps::new(
        "remove",
        k.glyph.close,
        W::Remove.say(lang, &[("name", &shown)]),
    )
    .kind(IconButtonKind::Ghost)
    .view(t, move |state: &mut S| {
        send(state, ComposerIntent::RemoveAttachment(target.clone()));
    })
    .min_w(look::hit(t, size))
    .min_h(look::hit(t, size));
    row()
        .key(format!("chip-{i}-{name}"))
        .role("group")
        .label(label)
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
            text(shown)
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_base)
                .truncate()
                .shrink()
                .a11y_hidden(),
        )
        .children(note)
        .child(remove)
}

pub(crate) fn attachments<S: 'static>(
    t: &Tokens,
    composer: &ComposerState,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let held = composer.attachments.iter().map(|file| {
        let name = attachment_name(file);
        let shown = match file {
            AttachmentInput::DataUrl { name: None, .. } => {
                W::PastedFile.text(composer.locale).to_owned()
            },
            _ => name.clone(),
        };
        let words = composer
            .details
            .get(&name)
            .map(|detail| (attachment_words(composer.locale, *detail), false));
        ((name, shown), words)
    });
    let refused = composer
        .refused
        .iter()
        .map(|Refusal { name, cause }| ((name.clone(), name.clone()), Some((cause.clone(), true))));
    row()
        .key("composer-chips")
        .role("list")
        .label(W::Attachments.text(composer.locale))
        .w_full()
        .gap(t.layout.space.xs)
        .flex_wrap()
        .children(
            held.chain(refused)
                .enumerate()
                .map(|(i, (name, words))| chip(t, i, name, words, (composer.locale, size, send))),
        )
}

// Why: The model chip's key: the model picker anchors to it by this key,
// whatever opener the host recorded.
pub const MODEL_CHIP_KEY: &str = "model-chip";

// Why: the chip opens the model picker, so it is marked expanded while
// that picker is open.
pub(crate) fn model<S: 'static>(
    t: &Tokens,
    composer: &ComposerState,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let name = composer.model.as_deref();
    let k = &t.kit;
    let s = &t.layout.space;
    let lang = composer.locale;
    let shown = name.unwrap_or_else(|| W::NoModel.text(lang));
    let label = name.map_or_else(
        || W::NoModel.text(lang).to_owned(),
        |name| W::Model.say(lang, &[("name", name)]),
    );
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
        .min_h(look::control_height(t, size))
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
