//! A header layer drawn in the one header row: its lead controls, then its
//! tabs as the kit's chips (the glyph, the label, the selected tab checked,
//! a count where the tab has one), then its trail controls. A tab press
//! sends [`FrameIntent::SelectLayer`] with the tab's key; the host that
//! built the tabs resolves it.

use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};

use super::layers::{HeaderLayers, LayerTab};
use super::{Dispatch, FrameIntent, SizeClass};

fn tab<S: 'static>(t: &Tokens, tab: LayerTab, size: SizeClass, send: Dispatch<S>) -> El {
    let key = tab.key.clone();
    let mut chip = Chip::new(format!("layer-{}", tab.key), tab.label)
        .selected(tab.selected)
        .size_class(size)
        .on_press(move |state: &mut S| send(state, FrameIntent::SelectLayer(key.clone())));
    if let Some(glyph) = tab.glyph {
        chip = chip.glyph(glyph);
    }
    // Why: a count of nothing draws no badge, as the sidebar's foot does.
    if let Some(n) = tab.badge.filter(|n| *n > 0) {
        chip = chip.count(u32::try_from(n).unwrap_or(u32::MAX));
    }
    chip.build(t)
}

// Why: `key` names the slot (the page's or the pane's) so the two layers in
// one row stay apart in the tree; `label` names the tab group.
pub(super) fn layers<S: 'static>(
    t: &Tokens,
    key: &'static str,
    label: &'static str,
    layers: HeaderLayers,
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
        .shrink()
        .min_w(s.none)
        .focus_group()
        .children(tabs.into_iter().map(|one| tab(t, one, size, send)));
    row()
        .key(key)
        .gap(s.xxs)
        .center_y()
        .shrink()
        .min_w(s.none)
        .children(lead)
        .child(tabs)
        .children(trail)
}
