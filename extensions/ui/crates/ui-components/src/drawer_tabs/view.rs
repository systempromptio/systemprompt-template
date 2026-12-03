//! The tabbed drawer drawn: the kit's tabs over the caller's body, inside
//! the split's inspector at Regular and Wide and inside a full-width drawer
//! at Compact.

use super::strings::DrawerWords;
use super::{DrawerTab, DrawerTabsHost, DrawerTabsState};
use crate::drawer::{Drawer, DrawerSide, DrawerState};
use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;
use crate::split::{PaneState, SplitPane};
use crate::tabs::TabsProps;
use crate::theme::Tokens;
use crate::theme::rune::{El, col};

/// A main pane with the tabbed drawer beside it or over it.
pub struct DrawerTabs {
    key: String,
    tabs: Vec<DrawerTab>,
    locale: Locale,
    class: SizeClass,
    page_width: f32,
    reduced: bool,
    opener: Option<String>,
    main: El,
    body: El,
}

impl DrawerTabs {
    // Why: `page_width` is the window's width, the drawer's at Compact.
    pub fn new(key: impl Into<String>, page_width: f32) -> Self {
        Self {
            key: key.into(),
            tabs: DrawerTab::ALL.to_vec(),
            locale: Locale::En,
            class: SizeClass::Regular,
            page_width,
            reduced: false,
            opener: None,
            main: crate::theme::rune::el(),
            body: crate::theme::rune::el(),
        }
    }

    // Why: the tabs this document has, in order; a document with no
    // proposals leaves that tab out.
    #[must_use]
    pub fn tabs(mut self, tabs: Vec<DrawerTab>) -> Self {
        self.tabs = tabs;
        self
    }

    // Why: the main pane the drawer sits beside, and the chosen tab's
    // content.
    #[must_use]
    pub fn panes(mut self, main: El, body: El) -> Self {
        self.main = main;
        self.body = body;
        self
    }

    #[must_use]
    pub const fn locale(mut self, locale: Locale) -> Self {
        self.locale = locale;
        self
    }

    #[must_use]
    pub const fn size_class(mut self, class: SizeClass) -> Self {
        self.class = class;
        self
    }

    // Why: pass `Cx::is_reduced_motion`: the page then opens and closes at
    // once; the pane's width already lands at once under it.
    #[must_use]
    pub const fn reduced_motion(mut self, reduced: bool) -> Self {
        self.reduced = reduced;
        self
    }

    // Why: the control that opens the drawer, where focus returns when the
    // page closes.
    #[must_use]
    pub fn opener(mut self, key: impl Into<String>) -> Self {
        self.opener = Some(key.into());
        self
    }

    const fn word(tab: DrawerTab) -> DrawerWords {
        match tab {
            DrawerTab::Info => DrawerWords::Info,
            DrawerTab::Comments => DrawerWords::Comments,
            DrawerTab::Versions => DrawerWords::Versions,
            DrawerTab::Proposals => DrawerWords::Proposals,
            DrawerTab::LinkedChats => DrawerWords::LinkedChats,
            DrawerTab::Sharing => DrawerWords::Sharing,
        }
    }

    fn content<S: DrawerTabsHost + 'static>(&mut self, t: &Tokens, state: &DrawerTabsState) -> El {
        let body = std::mem::replace(&mut self.body, crate::theme::rune::el());
        let names = self
            .tabs
            .iter()
            .map(|tab| Self::word(*tab).text(self.locale).to_owned())
            .collect();
        let at = self
            .tabs
            .iter()
            .position(|tab| *tab == state.tab())
            .unwrap_or(0);
        let tabs = self.tabs.clone();
        let panel = format!("{}-body", self.key);
        let strip = TabsProps::new(
            format!("{}-tabs", self.key),
            DrawerWords::Tabs.text(self.locale),
            names,
        )
        .selected(at)
        .panel(panel.clone())
        .view(t, move |s: &mut S, index: usize| {
            if let Some(tab) = tabs.get(index) {
                s.drawer_tabs().select(*tab);
            }
        });
        col()
            .key(format!("{}-content", self.key))
            .w_full()
            .h_full()
            .gap(t.layout.space.sm)
            .child(strip)
            .child(
                col()
                    .key(panel)
                    .role("tab-panel")
                    .label(Self::word(state.tab()).text(self.locale))
                    .w_full()
                    .grow(1.0)
                    .child(body),
            )
    }

    // Why: the page mounts in `layer`, the overlay the view places at its
    // root.
    pub fn build<S: DrawerTabsHost + 'static>(
        mut self,
        t: &Tokens,
        state: &DrawerTabsState,
        layer: &mut Vec<El>,
    ) -> El {
        let content = self.content::<S>(t, state);
        let main = std::mem::replace(&mut self.main, crate::theme::rune::el());
        if !self.class.is_compact() {
            return SplitPane::new(self.key.clone(), main)
                .inspector(state.pane(), pane::<S>, content)
                .build(t);
        }
        let mut page = Drawer::new(self.key.clone(), DrawerWords::Drawer.text(self.locale))
            .side(DrawerSide::Trailing)
            .width(self.page_width)
            .reduced_motion(self.reduced)
            .bind(page::<S>)
            .child(content);
        if let Some(opener) = &self.opener {
            page = page.opener(opener.clone());
        }
        page.build(t, state.page(), layer);
        main
    }
}

fn pane<S: DrawerTabsHost>(s: &mut S) -> &mut PaneState {
    s.drawer_tabs().pane_mut()
}

fn page<S: DrawerTabsHost>(s: &mut S) -> &mut DrawerState {
    s.drawer_tabs().page_mut()
}

impl std::fmt::Debug for DrawerTabs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DrawerTabs")
            .field("key", &self.key)
            .field("locale", &self.locale)
            .field("opener", &self.opener)
            .finish_non_exhaustive()
    }
}
