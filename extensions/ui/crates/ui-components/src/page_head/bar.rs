//! The single top bar of a document workspace.

use super::PageHeadWords;
use super::actions::{action_button, more_menu};
use crate::button::{ButtonKind, ButtonProps};
use crate::chip::Chip;
use crate::icon_button::{IconButtonKind, IconButtonProps};
use crate::layout::edge;
use crate::locale::{Catalogue, Locale};
use crate::menu::{Menu, MenuItem};
use crate::size_class::SizeClass;
use crate::surface::{Elevation, fill};
use crate::theme::Tokens;
use crate::theme::rune::{El, Icon, el, row};
use crate::toolbar::Tool;

/// Which parts a bar draws at a size class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BarParts {
    pub badge: bool,
    pub status: bool,
    pub inline_actions: bool,
}

impl BarParts {
    #[must_use]
    pub const fn at(size: SizeClass) -> Self {
        let roomy = !size.is_compact();
        Self {
            badge: roomy,
            status: roomy,
            inline_actions: roomy,
        }
    }
}

/// The element keys of the bar's own parts, so a caller keeps the anchors
/// its scripted walks and tests address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PartKeys {
    back: String,
    name: String,
    primary: String,
}

impl Default for PartKeys {
    fn default() -> Self {
        Self {
            back: "back".to_owned(),
            name: "name".to_owned(),
            primary: "primary".to_owned(),
        }
    }
}

crate::opaque_debug!(WorkspaceBar<I>; I);

/// What a workspace bar shows. The caller owns the intents and both menus'
/// open state.
pub struct WorkspaceBar<I> {
    key: String,
    locale: Locale,
    size: SizeClass,
    back: Option<(&'static Icon, I)>,
    name: String,
    name_menu: Vec<MenuItem>,
    name_open: bool,
    badge: Option<String>,
    status: Option<El>,
    faces: Option<El>,
    actions: Vec<Tool<I>>,
    primary: Option<(String, I)>,
    primary_disabled: bool,
    more_open: bool,
    keys: PartKeys,
}

impl<I: Clone + 'static> WorkspaceBar<I> {
    pub fn new(key: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            locale: Locale::default(),
            size: SizeClass::Regular,
            back: None,
            name: name.into(),
            name_menu: Vec::new(),
            name_open: false,
            badge: None,
            status: None,
            faces: None,
            actions: Vec::new(),
            primary: None,
            primary_disabled: false,
            more_open: false,
            keys: PartKeys::default(),
        }
    }

    #[must_use]
    pub const fn locale(mut self, locale: Locale) -> Self {
        self.locale = locale;
        self
    }

    #[must_use]
    pub const fn size_class(mut self, size: SizeClass) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub fn back(mut self, icon: &'static Icon, intent: I) -> Self {
        self.back = Some((icon, intent));
        self
    }

    #[must_use]
    pub fn name_menu(mut self, items: Vec<MenuItem>, open: bool) -> Self {
        self.name_menu = items;
        self.name_open = open;
        self
    }

    #[must_use]
    pub fn badge(mut self, label: impl Into<String>) -> Self {
        self.badge = Some(label.into());
        self
    }

    #[must_use]
    pub fn status(mut self, status: El) -> Self {
        self.status = Some(status);
        self
    }

    #[must_use]
    pub fn faces(mut self, faces: El) -> Self {
        self.faces = Some(faces);
        self
    }

    #[must_use]
    pub fn action(mut self, tool: Tool<I>) -> Self {
        self.actions.push(tool);
        self
    }

    #[must_use]
    pub fn primary(mut self, label: impl Into<String>, intent: I) -> Self {
        self.primary = Some((label.into(), intent));
        self
    }

    #[must_use]
    pub const fn primary_disabled(mut self, disabled: bool) -> Self {
        self.primary_disabled = disabled;
        self
    }

    #[must_use]
    pub fn part_keys(
        mut self,
        back: impl Into<String>,
        name: impl Into<String>,
        primary: impl Into<String>,
    ) -> Self {
        self.keys = PartKeys {
            back: back.into(),
            name: name.into(),
            primary: primary.into(),
        };
        self
    }

    #[must_use]
    pub const fn more_open(mut self, open: bool) -> Self {
        self.more_open = open;
        self
    }

    pub fn build<S: 'static>(
        mut self,
        t: &Tokens,
        layer: &mut Vec<El>,
        on_intent: impl Fn(&mut S, I) + Clone + 'static,
        on_name: impl Fn(&mut S, bool) + Clone + 'static,
        on_more: impl Fn(&mut S, bool) + Clone + 'static,
    ) -> El {
        let s = &t.layout.space;
        let parts = BarParts::at(self.size);
        let mut bar = row()
            .key(self.key.clone())
            .role("toolbar")
            .w_full()
            .h(self.size.bar_height(t))
            .px(s.sm)
            .gap(s.xs)
            .center_y()
            .fill(fill(t, Elevation::Flat))
            .border_sides([s.none, s.none, edge(t), s.none], t.kit.c.border_base);
        if let Some((icon, intent)) = self.back.clone() {
            let send = on_intent.clone();
            let label = PageHeadWords::Back.text(self.locale);
            bar = bar.child(
                IconButtonProps::new(self.keys.back.clone(), icon, label)
                    .kind(IconButtonKind::Ghost)
                    .view(t, move |st: &mut S| send(st, intent.clone())),
            );
        }
        bar = bar.child(self.name_button(t, layer, on_name));
        if parts.badge
            && let Some(badge) = &self.badge
        {
            bar = bar.child(
                Chip::new("badge", badge.clone())
                    .size_class(self.size)
                    .build(t),
            );
        }
        if parts.status
            && let Some(status) = self.status
        {
            bar = bar.child(row().key("status").min_w(s.none).shrink().child(status));
        }
        bar = bar.child(el().key("spacer").grow(1.0));
        if let Some(faces) = self.faces {
            bar = bar.child(faces);
        }
        if parts.inline_actions {
            for tool in &self.actions {
                bar = bar.child(action_button(t, tool, on_intent.clone()));
            }
        } else if !self.actions.is_empty() {
            let shape = (self.locale, self.size, self.more_open);
            let more = more_menu(t, layer, shape, &self.actions, on_intent.clone(), on_more);
            bar = bar.child(more);
        }
        if let Some((label, intent)) = self.primary {
            bar = bar.child(
                ButtonProps::new(self.keys.primary.clone(), label)
                    .kind(ButtonKind::Primary)
                    .disabled(self.primary_disabled)
                    .view(t, move |st: &mut S| on_intent(st, intent.clone())),
            );
        }
        bar
    }

    fn name_button<S: 'static>(
        &mut self,
        t: &Tokens,
        layer: &mut Vec<El>,
        on_name: impl Fn(&mut S, bool) + Clone + 'static,
    ) -> El {
        let open = self.name_open;
        let toggle = on_name.clone();
        let trigger = ButtonProps::new(self.keys.name.clone(), self.name.clone())
            .kind(ButtonKind::Ghost)
            .view(t, move |st: &mut S| toggle(st, !open));
        let items = std::mem::take(&mut self.name_menu);
        if items.is_empty() {
            return row()
                .key("name-slot")
                .min_w(t.layout.space.none)
                .shrink()
                .child(trigger);
        }
        let mut menu = Menu::new("name-menu", self.name.clone(), trigger)
            .open(open)
            .on_close(move |st: &mut S| on_name(st, false));
        for item in items {
            menu = menu.item(item);
        }
        row()
            .key("name-slot")
            .min_w(t.layout.space.none)
            .shrink()
            .child(menu.build(t, layer))
    }
}

#[cfg(test)]
mod tests {
    use super::BarParts;
    use crate::size_class::SizeClass;

    #[test]
    fn compact_drops_the_badge_and_status_and_folds_the_actions() {
        let compact = BarParts::at(SizeClass::Compact);
        assert!(!compact.badge && !compact.status && !compact.inline_actions);
        for size in [SizeClass::Regular, SizeClass::Wide] {
            let roomy = BarParts::at(size);
            assert!(roomy.badge && roomy.status && roomy.inline_actions);
        }
    }
}
