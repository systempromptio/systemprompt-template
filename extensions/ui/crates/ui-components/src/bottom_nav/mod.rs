//! The bottom navigation bar for the compact size class: one destination per
//! item, each at least the theme's minimum hit target on both sides, the bar
//! padded clear of the screen's bottom safe area.

use std::rc::Rc;

use crate::theme::Tokens;
use crate::theme::rune::{El, Icon, col, icon, row, text};

/// One destination.
pub struct NavItem {
    key: String,
    label: String,
    glyph: &'static Icon,
}

impl NavItem {
    pub fn new(key: impl Into<String>, label: impl Into<String>, glyph: &'static Icon) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            glyph,
        }
    }
}

/// A row of destinations, one selected. Arrow keys rove between items and
/// Return or Space picks one; which is selected is the caller's.
pub struct BottomNav {
    key: String,
    label: String,
    items: Vec<NavItem>,
    selected: usize,
    safe_bottom: f32,
}

impl BottomNav {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            items: Vec::new(),
            selected: 0,
            safe_bottom: 0.0,
        }
    }

    #[must_use]
    pub fn item(mut self, item: NavItem) -> Self {
        self.items.push(item);
        self
    }

    #[must_use]
    pub const fn selected(mut self, index: usize) -> Self {
        self.selected = index;
        self
    }

    // Why: the bottom inset is the host's (`Cx::safe_area()[2]`); the bar
    // draws its fill under it and keeps its targets above it.
    #[must_use]
    pub const fn safe_bottom(mut self, inset: f32) -> Self {
        self.safe_bottom = inset;
        self
    }

    pub fn build<S: 'static>(self, t: &Tokens, on_select: impl Fn(&mut S, usize) + 'static) -> El {
        let k = &t.kit;
        let s = &t.layout.space;
        let target = t.layout.min_hit_target;
        let on_select = Rc::new(on_select);
        let items = self.items.into_iter().enumerate().map(|(i, item)| {
            let chosen = i == self.selected;
            let ink = if chosen {
                k.c.text_accent
            } else {
                k.c.text_muted
            };
            let pick = on_select.clone();
            let el = col()
                .key(item.key)
                .role("tab")
                .label(item.label.clone())
                .focus_selected(chosen)
                .focusable(true)
                .grow(1.0)
                .min_w(target)
                .min_h(target)
                .gap(s.xxs)
                .center()
                .radius(k.radius.md)
                .child(icon(item.glyph, t.icons.md).color(ink).a11y_hidden())
                .child(
                    text(item.label)
                        .font(k.ty.small)
                        .color(ink)
                        .truncate()
                        .a11y_hidden(),
                )
                .on_press(move |state: &mut S| pick(state, i));
            crate::motion::pressable(t, k.interactive(el))
        });
        let bar = row()
            .key(self.key)
            .role("tablist")
            .label(self.label)
            .focus_group()
            .w_full()
            .px(s.xs)
            .pt(s.xxs)
            .pb(s.xxs + self.safe_bottom)
            .gap(s.xxs)
            .fill(k.c.layer_01)
            .children(items);
        // Why: the bar sits over scrolling content, so it takes the raised
        // shadow; on a light page its fill alone would not separate it.
        k.elevate(bar, &k.elevation.raised)
    }
}
