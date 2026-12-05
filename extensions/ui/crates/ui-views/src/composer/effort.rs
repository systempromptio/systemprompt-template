//! The effort chip beside the model chip and the levels it opens.
//!
//! As `DynWork`'s patch 9 has it: shown only for a model whose card lists
//! effort levels, always led by its word (Effort, Esfuerzo, Effort,
//! Inspanning) and naming the chosen level in the window's language
//! (Automatic for the model's own default); a press opens the levels as a
//! segmented control under the draft, and a choice closes them.

use systemprompt_models::session::run::EffortLevel;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::strings::ComposerWords as W;
use super::{ComposerIntent, ComposerState, Dispatch};
use crate::look;
use crate::transcript::RowRef;

// Why: the chip's key, so a host's test and focus find it.
pub const EFFORT_CHIP_KEY: &str = "effort-chip";

const EFFORT_LEVELS_KEY: &str = "effort-levels";

// Why: a level the catalogue knows is named in the window's language; one it
// does not know keeps its id, as upstream's `effortLabel` does.
fn level_name(l: Locale, level: Option<&EffortLevel>) -> String {
    let id = match level {
        Some(level) if !level.is_default() => level.as_str(),
        _ => EffortLevel::DEFAULT,
    };
    let key = match id {
        EffortLevel::DEFAULT => Some(W::EffortDefault),
        "low" => Some(W::EffortLow),
        "medium" => Some(W::EffortMedium),
        "high" => Some(W::EffortHigh),
        "max" => Some(W::EffortMax),
        _ => None,
    };
    key.map_or_else(|| id.to_owned(), |key| key.text(l).to_owned())
}

pub(super) fn chip<S: 'static>(
    t: &Tokens,
    composer: &ComposerState,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let lang = composer.locale;
    let level = level_name(lang, composer.effort.as_ref());
    row()
        .key(EFFORT_CHIP_KEY)
        .role("button")
        .label(W::EffortLabel.say(lang, &[("level", &level)]))
        .expanded(composer.picking_effort)
        .focusable(true)
        .min_h(look::control_height(t, size))
        .px(s.sm)
        .gap(s.xxs)
        .center_y()
        .radius(t.layout.control_radius)
        .hover_fill(k.c.hover)
        .on_press(move |state: &mut S| send(state, ComposerIntent::PickEffort))
        .child(
            text(W::EffortChip.say(lang, &[("level", &level)]))
                .key("effort-name")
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

// Why: the model's default leads, then the levels in the card's order; the
// chosen one is selected, the default while none is.
pub(super) fn levels<S: 'static>(t: &Tokens, composer: &ComposerState, send: Dispatch<S>) -> El {
    let lang = composer.locale;
    let ids: Vec<String> = std::iter::once(EffortLevel::DEFAULT.to_owned())
        .chain(
            composer
                .efforts
                .iter()
                .filter(|level| !level.is_default())
                .map(|level| level.as_str().to_owned()),
        )
        .collect();
    let names = ids
        .iter()
        .map(|id| level_name(lang, Some(&EffortLevel::new(id.as_str()))))
        .collect();
    let chosen = composer
        .effort
        .as_ref()
        .and_then(|level| ids.iter().position(|id| id == level.as_str()))
        .unwrap_or(0);
    SegmentedProps::new(EFFORT_LEVELS_KEY, W::EffortLevels.text(lang), names)
        .selected(Some(chosen))
        .view(t, move |state: &mut S, at: usize| {
            if let Some(id) = ids.get(at) {
                send(state, ComposerIntent::Effort(RowRef(id.clone())));
            }
        })
}
