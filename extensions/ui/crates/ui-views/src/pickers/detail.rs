//! The detail of the active item. Beside an anchored picker at Wide it is a
//! column inside the panel; beside the model modal it is a card on the
//! overlay layer, a flyout anchored to the active row's trailing edge, and
//! it is left out when the window has no room for it beside the dialog.

use systemprompt_ui_components::layout::hairline;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{self, Material};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Align, El, Side, col};
use systemprompt_ui_components::typography::{self, TextRole};

use super::row::option_key;
use super::strings::PickWords;
use super::view::PickerParts;
use super::{PickerItem, PickerKind};

// Why: the detail's width in body-text ems, about 250 points.
pub(crate) const DETAIL_EMS: f32 = 18.0;
// Why: the panel's width in body-text ems, the command palette's measure;
// the model modal's list is narrower, its detail card standing beside it.
const MEASURE: f32 = 46.0;
const MODEL_MEASURE: f32 = 30.0;

fn width(t: &Tokens, size: SizeClass) -> f32 {
    TextRole::Body.style(t, size).size * DETAIL_EMS
}

fn facts((t, l): (&Tokens, Locale), item: &PickerItem, size: SizeClass) -> El {
    let s = &t.layout.space;
    col()
        .key("picker-detail")
        .role("group")
        .label(PickWords::Details.text(l))
        .w(width(t, size))
        .padding(s.md)
        .gap(s.sm)
        .child(
            typography::item_title(t, size, item.label.clone())
                .wrap()
                .w_full(),
        )
        .children(item.facts.iter().map(|f| {
            col()
                .w_full()
                .gap(s.none)
                .child(typography::meta(t, size, f.name.clone()))
                .child(typography::body(t, size, f.value.clone()).wrap().w_full())
        }))
}

pub(crate) fn column((t, l): (&Tokens, Locale), item: &PickerItem, size: SizeClass) -> El {
    let s = &t.layout.space;
    facts((t, l), item, size)
        .h_full()
        .border_sides([s.none, s.none, s.none, hairline(t)], t.kit.c.border_base)
}

pub(crate) fn card(
    (t, l): (&Tokens, Locale),
    item: &PickerItem,
    size: SizeClass,
    picker: &str,
) -> El {
    let s = &t.layout.space;
    let body = surface::material(t, facts((t, l), item, size), Material::Flyout);
    body.anchored_fit(
        option_key(picker, item.id.as_str()),
        Side::Right,
        Align::Start,
        s.md,
    )
}

pub(crate) fn panel_width(
    t: &Tokens,
    parts: &PickerParts<'_>,
    kind: PickerKind,
    detail: bool,
) -> f32 {
    let s = &t.layout.space;
    if parts.size.is_compact() {
        return parts.width;
    }
    let room = s.md.mul_add(-2.0, parts.width).max(s.none);
    let measure = match kind {
        PickerKind::Model => MODEL_MEASURE,
        _ => MEASURE,
    };
    let base = TextRole::Body.style(t, parts.size).size
        * (measure + if detail { DETAIL_EMS } else { s.none });
    if room > s.none && room < base {
        room
    } else {
        base
    }
}

// Why: the card fits when the room between the centred dialog's edge and
// the window's, less the window margin and the card's gap, takes its width.
pub(crate) fn card_fits(t: &Tokens, parts: &PickerParts<'_>, panel: f32) -> bool {
    let s = &t.layout.space;
    let side = s.md.mul_add(-2.0, (parts.width - panel) / 2.0);
    side >= width(t, parts.size)
}
