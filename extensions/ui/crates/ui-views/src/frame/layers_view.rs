//! A header layer drawn in the one header row: its lead controls, then its
//! tabs as the kit's chips (the glyph, the label where there is room, the
//! selected tab checked, a count where the tab has one), then its trail
//! controls. A tab press sends [`FrameIntent::SelectLayer`] with the tab's
//! key; the host that built the tabs resolves it. The tabs never scroll and
//! never shrink: the zone that holds them makes room instead.

use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};
use systemprompt_ui_components::typography::TextRole;

use super::layers::{HeaderLayers, LayerTab};
use super::{Dispatch, FrameIntent, SizeClass, hit_target, tip};

pub(super) const PANE_LAYERS_KEY: &str = "pane-layers";

// Why: a caption glyph's advance is at most about six tenths of its size,
// so a label estimated at that never claims less room than it draws.
const ADVANCE: f32 = 0.6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct LayerFit {
    pub history: bool,
    pub label_selected: bool,
    pub label_all: bool,
}

impl LayerFit {
    pub(super) const ROOMY: Self = Self {
        history: true,
        label_selected: true,
        label_all: true,
    };

    // The page's layer sits in the centre, which has no room check of its own.
    pub(super) const PAGE: Self = Self {
        history: true,
        label_selected: true,
        label_all: false,
    };

    const fn labels(self, selected: bool) -> bool {
        self.label_all || (self.label_selected && selected)
    }
}

fn words(t: &Tokens, size: SizeClass, chars: usize) -> f32 {
    let font = TextRole::Caption.style(t, size);
    let n = u16::try_from(chars).map_or_else(|_| f32::from(u16::MAX), f32::from);
    n * font.size * ADVANCE
}

// Why: a chip's width as the kit draws it: the pill's two insets around its
// glyph, then each part it adds a gap before, the hit target at least.
fn chip_width(t: &Tokens, tab: &LayerTab, labelled: bool, size: SizeClass) -> f32 {
    let s = &t.layout.space;
    let pill = ChipSize::Sm.height(t);
    let mut w = pill;
    let mut parts = 0;
    if tab.glyph.is_some() {
        w += t.icons.sm;
        parts += 1;
    }
    if labelled || tab.glyph.is_none() {
        w += words(t, size, tab.label.chars().count());
        parts += 1;
    }
    if let Some(n) = tab.badge.filter(|n| *n > 0) {
        w += words(t, size, n.to_string().len());
        parts += 1;
    }
    let gaps: f32 = (1..parts).map(|_| s.xxs).sum();
    (w + gaps).max(hit_target(t, size))
}

// Why: what a layer takes in its row with the given fit: its tabs with the
// gaps between them, and, with history, the lead controls and theirs; the
// trail controls are counted by the caller with the zone's own.
pub(super) fn tabs_width(t: &Tokens, tabs: &[LayerTab], fit: LayerFit, size: SizeClass) -> f32 {
    let s = &t.layout.space;
    let chips: f32 = tabs
        .iter()
        .map(|tab| chip_width(t, tab, fit.labels(tab.selected), size))
        .sum();
    let gaps: f32 = (1..tabs.len()).map(|_| s.xxs).sum();
    chips + gaps
}

fn tab<S: 'static>(
    t: &Tokens,
    tab: LayerTab,
    fit: LayerFit,
    (size, send): (SizeClass, Dispatch<S>),
) -> El {
    let key = tab.key.clone();
    let intent = FrameIntent::SelectLayer(tab.key.clone());
    let label = tab.label.clone();
    let alone = !fit.labels(tab.selected) && tab.glyph.is_some();
    let mut chip = Chip::new(format!("layer-{}", tab.key), tab.label)
        .selected(tab.selected)
        .quiet(true)
        .glyph_only(alone)
        .size_class(size)
        .on_press(move |state: &mut S| send(state, FrameIntent::SelectLayer(key.clone())));
    if let Some(glyph) = tab.glyph {
        chip = chip.glyph(glyph);
    }
    // Why: a count of nothing draws no badge, as the sidebar's foot does.
    if let Some(n) = tab.badge.filter(|n| *n > 0) {
        chip = chip.count(u32::try_from(n).unwrap_or(u32::MAX));
    }
    if alone {
        tip(chip.build(t), &label, &intent)
    } else {
        chip.build(t)
    }
}

// Why: `key` names the slot (the page's or the pane's) so the two layers in
// one row stay apart in the tree; `label` names the tab group. Nothing here
// shrinks, so a tab is never cut and never drawn under the controls after
// it; the zone gives the row its room.
pub(super) fn layers<S: 'static>(
    t: &Tokens,
    (key, label): (&'static str, &'static str),
    layers: HeaderLayers,
    fit: LayerFit,
    (size, send): (SizeClass, Dispatch<S>),
) -> El {
    let s = &t.layout.space;
    let HeaderLayers { tabs, lead, trail } = layers;
    let tabs = row()
        .key(format!("{key}-tabs"))
        .role("group")
        .label(label)
        .gap(s.xxs)
        .center_y()
        .focus_group()
        .children(tabs.into_iter().map(|one| tab(t, one, fit, (size, send))));
    let lead = if fit.history { lead } else { Vec::new() };
    row()
        .key(key)
        .gap(s.xxs)
        .center_y()
        .children(lead)
        .child(tabs)
        .children(trail)
}
