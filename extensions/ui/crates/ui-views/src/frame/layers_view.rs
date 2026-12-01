//! A header layer drawn in the one header row: its lead controls, then its
//! tabs as the kit's chips (the glyph, the label, the selected tab checked,
//! a count where the tab has one), then its trail controls. A tab press
//! sends [`FrameIntent::SelectLayer`] with the tab's key; the host that
//! built the tabs resolves it.

use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};

use super::layers::{HeaderLayers, LayerTab};
use super::{Dispatch, FrameIntent, SizeClass, tip};

// Why: the pane's tabs share the trail zone with Back, Forward, Close,
// search, the status and the pane toggle, and Settings' nine sections share
// the centre with the project chip, so in either layer a tab that is not
// selected draws its glyph alone and names itself in its tooltip.
pub(super) const PANE_LAYERS_KEY: &str = "pane-layers";

fn tab<S: 'static>(
    t: &Tokens,
    tab: LayerTab,
    (size, send): (SizeClass, Dispatch<S>),
) -> El {
    let key = tab.key.clone();
    let intent = FrameIntent::SelectLayer(tab.key.clone());
    let label = tab.label.clone();
    let alone = !tab.selected && tab.glyph.is_some();
    let mut chip = Chip::new(format!("layer-{}", tab.key), tab.label)
        .selected(tab.selected)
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
        .focus_group()
        .children(
            tabs.into_iter()
                .map(|one| tab(t, one, (size, send))),
        );
    // Why: the tabs scroll sideways inside their zone when it is narrower
    // than they are, so a tab never draws under the zone's other controls.
    let tabs = row()
        .key(format!("{key}-strip"))
        .shrink()
        .min_w(s.none)
        .scroll_x()
        .child(tabs);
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
