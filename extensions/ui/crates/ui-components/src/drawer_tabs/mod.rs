//! A side drawer with tabs: Info, Comments, Versions, Proposals, Linked
//! chats, Sharing.
//!
//! A tab strip over one body, beside the main pane at Regular and
//! Wide behind the split's grip, its width clamped to the caller's bounds,
//! and a full page over the main pane at Compact. The chosen tab is kept in
//! the caller's state, so closing and opening the drawer, or stepping
//! between size classes, comes back to it.

mod strings;
mod view;

pub use view::DrawerTabs;

#[cfg(test)]
mod tests;

use crate::drawer::{Drawer, DrawerState};
use crate::split::PaneState;
use crate::theme::Tokens;

// Why: the widest the drawer gets against the narrowest, DynWork's 720 to
// 320, for a caller that takes the bounds from the theme.
const WIDEST: f32 = 2.25;

/// A tab the drawer can show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DrawerTab {
    #[default]
    Info,
    Comments,
    Versions,
    Proposals,
    LinkedChats,
    Sharing,
}

impl DrawerTab {
    pub const ALL: [Self; 6] = [
        Self::Info,
        Self::Comments,
        Self::Versions,
        Self::Proposals,
        Self::LinkedChats,
        Self::Sharing,
    ];
}

/// The caller's record of the drawer: the tab it shows, its width and
/// openness beside the main pane, and the page it becomes at Compact.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawerTabsState {
    tab: DrawerTab,
    pane: PaneState,
    page: DrawerState,
}

impl DrawerTabsState {
    #[must_use]
    pub fn new(width: f32, min: f32, max: f32) -> Self {
        let mut page = DrawerState::default();
        page.open();
        Self {
            tab: DrawerTab::Info,
            pane: PaneState::new(width).range(min, max),
            page,
        }
    }

    // Why: bounds from the theme: the drawer panel's own width at the
    // least, the same times `WIDEST` at the most.
    #[must_use]
    pub fn from_tokens(t: &Tokens) -> Self {
        let min = Drawer::<()>::new("", "").panel_width(t);
        Self::new(min, min, min * WIDEST)
    }

    #[must_use]
    pub const fn tab(&self) -> DrawerTab {
        self.tab
    }

    #[must_use]
    pub const fn pane(&self) -> &PaneState {
        &self.pane
    }

    #[must_use]
    pub const fn page(&self) -> &DrawerState {
        &self.page
    }

    pub const fn pane_mut(&mut self) -> &mut PaneState {
        &mut self.pane
    }

    pub const fn page_mut(&mut self) -> &mut DrawerState {
        &mut self.page
    }

    pub const fn select(&mut self, tab: DrawerTab) {
        self.tab = tab;
    }

    #[must_use]
    pub fn is_open(&self) -> bool {
        self.pane.is_open()
    }

    pub fn set_open(&mut self, open: bool) {
        self.pane.set_open(open);
        if open {
            self.page.open();
        } else {
            self.page.close();
        }
    }
}

/// Where the caller keeps the drawer's state, so the page's Escape, its
/// scrim and the grip reach it.
pub trait DrawerTabsHost {
    fn drawer_tabs(&mut self) -> &mut DrawerTabsState;
}
