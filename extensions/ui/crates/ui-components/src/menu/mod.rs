//! A menu of commands on rune-kit's menu:
//!
//! a trigger that reads as expanded and has a menu popup, and a
//! keyboard-navigable list in the overlay layer, anchored to the trigger, kept
//! inside the window and faded in and out.

use crate::popover::Placement;
use crate::theme::Tokens;
use crate::theme::rune::{El, Icon};
use crate::theme::rune_kit::{
    Menu as KitMenu, MenuEntry as KitMenuEntry, MenuItem as KitMenuItem, PopupRowMetrics,
};

type Attach<T> = Box<dyn FnOnce(T) -> T>;

/// A command in a [`Menu`]. `checked` makes it a checkable item.
#[expect(
    missing_debug_implementations,
    reason = "Rune elements and callbacks have no Debug"
)]
pub struct MenuItem {
    key: String,
    label: String,
    icon: Option<&'static Icon>,
    lead: Option<El>,
    description: Option<String>,
    shortcut: Option<String>,
    checked: Option<bool>,
    disabled: bool,
    danger: bool,
    select: Option<Attach<KitMenuItem>>,
    cascade: Option<Box<Cascade>>,
}

// Why: a submenu's entries, whether it is open and how it stores that,
// boxed so a plain item stays small.
struct Cascade {
    entries: Vec<MenuEntry>,
    open: bool,
    toggle: Option<Attach<KitMenuItem>>,
}

impl MenuItem {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            icon: None,
            lead: None,
            description: None,
            shortcut: None,
            checked: None,
            disabled: false,
            danger: false,
            select: None,
            cascade: None,
        }
    }

    #[must_use]
    pub const fn icon(mut self, glyph: &'static Icon) -> Self {
        self.icon = Some(glyph);
        self
    }

    // Why: a mark before the icon, such as the dot of something waiting.
    #[must_use]
    pub fn lead(mut self, lead: El) -> Self {
        self.lead = Some(lead);
        self
    }

    // Why: a second line under the label, such as why the item is disabled.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    #[must_use]
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    #[must_use]
    pub const fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub const fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    #[must_use]
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.select = Some(Box::new(move |i: KitMenuItem| i.on_select(f)));
        self
    }

    // Why: a cascading item: `entries` open beside it while `open`, and
    // `toggle` stores whether it is open, so hover and the arrow keys
    // open and close it as a menu bar's submenu does.
    #[must_use]
    pub fn submenu(mut self, entries: Vec<MenuEntry>, open: bool) -> Self {
        let toggle = self.cascade.take().and_then(|c| c.toggle);
        self.cascade = Some(Box::new(Cascade {
            entries,
            open,
            toggle,
        }));
        self
    }

    #[must_use]
    pub fn on_submenu<S: 'static>(mut self, toggle: impl Fn(&mut S, bool) + 'static) -> Self {
        let toggle: Attach<KitMenuItem> = Box::new(move |i: KitMenuItem| i.on_submenu(toggle));
        match self.cascade.as_mut() {
            Some(cascade) => cascade.toggle = Some(toggle),
            None => {
                self.cascade = Some(Box::new(Cascade {
                    entries: Vec::new(),
                    open: false,
                    toggle: Some(toggle),
                }));
            },
        }
        self
    }

    fn into_kit(self) -> KitMenuItem {
        let mut item = KitMenuItem::new(self.label)
            .key(self.key)
            .disabled(self.disabled)
            .danger(self.danger);
        if let Some(glyph) = self.icon {
            item = item.icon(glyph);
        }
        if let Some(lead) = self.lead {
            item = item.lead(lead);
        }
        if let Some(description) = self.description {
            item = item.description(description);
        }
        if let Some(shortcut) = self.shortcut {
            item = item.shortcut(shortcut);
        }
        if let Some(checked) = self.checked {
            item = item.checked(checked);
        }
        if let Some(cascade) = self.cascade {
            let Cascade {
                entries,
                open,
                toggle,
            } = *cascade;
            let entries = entries.into_iter().map(MenuEntry::into_kit).collect();
            item = item.submenu(entries, open);
            if let Some(toggle) = toggle {
                item = toggle(item);
            }
        }
        match self.select {
            Some(select) if !self.disabled => select(item),
            _ => item,
        }
    }
}

/// One line of a [`Menu`]. A separator carries its own key so a reader
/// and a test can find it.
#[expect(
    missing_debug_implementations,
    reason = "Rune elements and callbacks have no Debug"
)]
pub enum MenuEntry {
    Item(Box<MenuItem>),
    Separator(String),
}

impl MenuEntry {
    fn into_kit(self) -> KitMenuEntry {
        match self {
            Self::Item(item) => KitMenuEntry::item((*item).into_kit()),
            Self::Separator(_) => KitMenuEntry::Separator,
        }
    }
}

/// A trigger and the commands it opens.
#[expect(
    missing_debug_implementations,
    reason = "Rune elements and callbacks have no Debug"
)]
pub struct Menu {
    key: String,
    label: String,
    trigger: El,
    entries: Vec<MenuEntry>,
    open: bool,
    placement: Placement,
    row: Option<f32>,
    close: Option<Attach<KitMenu>>,
}

impl Menu {
    pub fn new(key: impl Into<String>, label: impl Into<String>, trigger: El) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            trigger,
            entries: Vec::new(),
            open: false,
            placement: Placement::BottomStart,
            row: None,
            close: None,
        }
    }

    #[must_use]
    pub fn item(mut self, item: MenuItem) -> Self {
        self.entries.push(MenuEntry::Item(Box::new(item)));
        self
    }

    #[must_use]
    pub fn separator(mut self, key: impl Into<String>) -> Self {
        self.entries.push(MenuEntry::Separator(key.into()));
        self
    }

    #[must_use]
    pub const fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    #[must_use]
    pub const fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    // Why: on a touch size class a row is a touch target, so the caller
    // passes its hit height and every row is at least that tall.
    #[must_use]
    pub const fn row_height(mut self, height: Option<f32>) -> Self {
        self.row = height;
        self
    }

    #[must_use]
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.close = Some(Box::new(move |m: KitMenu| m.on_close(f)));
        self
    }

    pub fn build(self, t: &Tokens, layer: &mut Vec<El>) -> El {
        let mut menu = KitMenu::new(self.key)
            .label(self.label)
            .trigger(self.trigger)
            .open(self.open)
            .placement(self.placement)
            .gutter(t.layout.space.xs);
        for entry in self.entries {
            menu = match entry {
                MenuEntry::Item(item) => menu.item((*item).into_kit()),
                MenuEntry::Separator(key) => menu.separator_keyed(key),
            };
        }
        if let Some(close) = self.close {
            menu = close(menu);
        }
        let from = layer.len();
        let trigger = match self.row {
            Some(height) => {
                let mut kit = t.kit.clone();
                let mut row = kit.metrics.popup_row.unwrap_or(PopupRowMetrics {
                    height,
                    radius: t.layout.control_radius,
                });
                row.height = row.height.max(height);
                kit.metrics.popup_row = Some(row);
                menu.build(&kit, layer)
            },
            None => menu.build(&t.kit, layer),
        };
        crate::popover::fade_from(t, layer, from);
        trigger
    }
}
