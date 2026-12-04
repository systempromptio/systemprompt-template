//! A toolbar: a row of icon tools in groups parted by thin dividers, the
//! native counterpart of the web document toolbar.
//!
//! A tool is a ghost icon button whose label is its tooltip and its name; a
//! toggled tool takes the selected fill. A group may also hold a text menu
//! trigger (a paragraph style menu), and the row may end in a trailing slot
//! (a segmented mode switch) pushed to its far end. Given the width and size
//! class it is drawn at, low priority tools leave the row for a trailing More
//! menu, last first, until the rest fit.

mod fit;
mod strings;
mod view;

pub use fit::{Slot, hidden};
pub use strings::ToolbarWords;
pub(crate) use view::{badged, labelled};

use crate::locale::Locale;
use crate::menu::Menu;
use crate::size_class::SizeClass;
use crate::theme::rune::{El, Icon};

/// Whether a tool may leave the row for the More menu when space runs out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Priority {
    #[default]
    High,
    Low,
}

/// One icon tool and the intent its press sends.
#[derive(Debug, Clone)]
pub struct Tool<I> {
    pub(crate) key: String,
    pub(crate) icon: &'static Icon,
    pub(crate) label: String,
    pub(crate) intent: I,
    pub(crate) toggled: Option<bool>,
    pub(crate) disabled: bool,
    pub(crate) priority: Priority,
    pub(crate) shortcut: Option<String>,
    // Why: a count the tool carries beside its icon (the open threads).
    pub(crate) badge: Option<String>,
}

impl<I> Tool<I> {
    pub fn icon(
        key: impl Into<String>,
        icon: &'static Icon,
        label: impl Into<String>,
        intent: I,
    ) -> Self {
        Self {
            key: key.into(),
            icon,
            label: label.into(),
            intent,
            toggled: None,
            disabled: false,
            priority: Priority::High,
            shortcut: None,
            badge: None,
        }
    }

    #[must_use]
    pub fn badge(mut self, count: impl Into<String>) -> Self {
        self.badge = Some(count.into());
        self
    }

    #[must_use]
    pub const fn toggled(mut self, on: bool) -> Self {
        self.toggled = Some(on);
        self
    }

    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub const fn priority(mut self, priority: Priority) -> Self {
        self.priority = priority;
        self
    }

    #[must_use]
    pub const fn low(self) -> Self {
        self.priority(Priority::Low)
    }

    #[must_use]
    pub fn shortcut(mut self, binding: impl Into<String>) -> Self {
        self.shortcut = Some(binding.into());
        self
    }

    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }
}

crate::opaque_debug!(ToolItem<I>; I);

/// One entry of a group: a tool, or a text menu trigger that never overflows.
pub enum ToolItem<I> {
    Tool(Tool<I>),
    Menu(Box<Menu>),
}

crate::opaque_debug!(ToolGroup<I>; I);

/// Tools that belong together, parted from the next group by a divider.
pub struct ToolGroup<I> {
    items: Vec<ToolItem<I>>,
}

impl<I> Default for ToolGroup<I> {
    fn default() -> Self {
        Self { items: Vec::new() }
    }
}

impl<I> ToolGroup<I> {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn tool(mut self, tool: Tool<I>) -> Self {
        self.items.push(ToolItem::Tool(tool));
        self
    }

    #[must_use]
    pub fn menu(mut self, menu: Menu) -> Self {
        self.items.push(ToolItem::Menu(Box::new(menu)));
        self
    }
}

crate::opaque_debug!(ToolbarProps<I>; I);

/// What a toolbar shows. The caller owns the intents and the More menu's
/// open state.
pub struct ToolbarProps<I> {
    key: String,
    label: String,
    locale: Locale,
    groups: Vec<ToolGroup<I>>,
    trailing: Option<El>,
    fit: Option<(f32, SizeClass)>,
    more_open: bool,
}

impl<I: Clone + 'static> ToolbarProps<I> {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            locale: Locale::default(),
            groups: Vec::new(),
            trailing: None,
            fit: None,
            more_open: false,
        }
    }

    #[must_use]
    pub const fn locale(mut self, locale: Locale) -> Self {
        self.locale = locale;
        self
    }

    #[must_use]
    pub fn group(mut self, group: ToolGroup<I>) -> Self {
        self.groups.push(group);
        self
    }

    #[must_use]
    pub fn trailing(mut self, element: El) -> Self {
        self.trailing = Some(element);
        self
    }

    // Why: the width left for the groups once the trailing slot is laid
    // out; without it every tool stays in the row.
    #[must_use]
    pub const fn fit(mut self, width: f32, size: SizeClass) -> Self {
        self.fit = Some((width, size));
        self
    }

    #[must_use]
    pub const fn more_open(mut self, open: bool) -> Self {
        self.more_open = open;
        self
    }
}
