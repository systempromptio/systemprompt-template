//! The document tabs beside a chat in the working pane.
//!
//! One tab per open document: its glyph, truncated name and a close that
//! shows on hover and on the selected tab; the selected one stands on the app
//! surface with an accent under it. A hairline runs under the strip, and one
//! overflow menu at its end lists the tabs it has no room for. A tab is
//! reordered by a drag, Alt with an arrow, or the palette; the selected tab
//! always stays in the strip.

mod cell;
mod overflow;
mod words;

use systemprompt_identifiers::DocumentId;
use systemprompt_ui_components::drag_list::DragState;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};

use self::cell::{TabPlace, cell, hairline};
use self::overflow::overflow;
pub(crate) use self::words::TabWords;
use crate::transcript::{Binding, IntoMake, Make, RowRef, chord, palette};

// Why: every tab is at most this wide, in body-text ems: a document name
// read whole in most cases, its glyph and its close.
const TAB_EMS: f32 = 16.0;
// Why: the width one character of the name takes on average, in ems.
const CHAR_EMS: f32 = 0.6;

fn tab_width(t: &Tokens) -> f32 {
    t.kit.ty.ui.size * TAB_EMS
}

// Why: a tab takes the width its name needs, up to the cap, so a short name
// is read whole while the strip has room.
#[expect(
    clippy::cast_precision_loss,
    reason = "a name's length in characters is small"
)]
pub(super) fn needed(t: &Tokens, title: &str) -> f32 {
    let s = &t.layout.space;
    let text = t.kit.ty.ui.size * CHAR_EMS * title.chars().count() as f32;
    let chrome = t.icons.md * 2.0 + s.sm * 2.0 + s.xs * 2.0;
    (text + chrome).min(tab_width(t))
}

/// What a tab's glyph says the document is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DocTabKind {
    #[default]
    Text,
    Sheet,
    Deck,
}

/// One open document's tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocTab {
    pub id: DocumentId,
    pub title: String,
    pub kind: DocTabKind,
}

/// The tabs beside one chat: their order, the one shown, the drag in
/// flight and whether the overflow menu is open.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DocTabs {
    pub locale: Locale,
    pub tabs: Vec<DocTab>,
    pub selected: Option<DocumentId>,
    pub drag: DragState,
    pub overflow: bool,
}

impl DocTabs {
    // Why: the tabs drawn in `width` and those the overflow lists, by
    // index; the selected one is swapped in when it would fall past.
    #[must_use]
    pub fn split(&self, t: &Tokens, (width, size): (f32, SizeClass)) -> (Vec<usize>, Vec<usize>) {
        let room = width - crate::look::control_height(t, size);
        let mut used = 0.0;
        let fit = self
            .tabs
            .iter()
            .take_while(|tab| {
                used += needed(t, &tab.title);
                used <= room
            })
            .count()
            .max(1)
            .min(self.tabs.len());
        let mut shown: Vec<usize> = (0..fit).collect();
        let mut rest: Vec<usize> = (fit..self.tabs.len()).collect();
        let chosen = self
            .tabs
            .iter()
            .position(|d| Some(&d.id) == self.selected.as_ref());
        if let (Some(at), Some(last)) = (chosen, shown.last_mut())
            && at >= fit
        {
            rest.retain(|i| *i != at);
            rest.insert(0, *last);
            *last = at;
        }
        (shown, rest)
    }
}

/// What a press or a key on the tab strip asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TabIntent {
    Select(RowRef),
    Close(RowRef),
    MoveEarlier(RowRef),
    MoveLater(RowRef),
    Next,
    Previous,
    ToggleOverflow,
}

impl IntoMake<Self> for TabIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn tab_bindings(locale: Locale) -> Vec<Binding<TabIntent>> {
    use TabWords as W;
    vec![
        palette(TabIntent::Select, W::CmdSelect.text(locale)),
        chord(TabIntent::Close, "Mod+W"),
        palette(TabIntent::Close, W::CmdClose.text(locale)),
        palette(TabIntent::MoveEarlier, W::CmdEarlier.text(locale)),
        palette(TabIntent::MoveLater, W::CmdLater.text(locale)),
        chord(TabIntent::Next, "Ctrl+Tab"),
        palette(TabIntent::Next, W::CmdNext.text(locale)),
        chord(TabIntent::Previous, "Ctrl+Shift+Tab"),
        palette(TabIntent::Previous, W::CmdPrevious.text(locale)),
        palette(TabIntent::ToggleOverflow, W::CmdOverflow.text(locale)),
    ]
}

/// The host's lens onto its tabs' drag, its reorder and its handler.
#[derive(Debug)]
pub struct TabHost<S> {
    pub drag: fn(&mut S) -> &mut DragState,
    pub moved: fn(&mut S, usize, usize),
    pub send: fn(&mut S, TabIntent),
}

impl<S> Clone for TabHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for TabHost<S> {}

#[must_use]
pub fn doc_tabs<S: 'static>(
    t: &Tokens,
    tabs: &DocTabs,
    (width, size): (f32, SizeClass),
    host: TabHost<S>,
    layer: &mut Vec<El>,
) -> El {
    let l = tabs.locale;
    let (shown, rest) = tabs.split(t, (width, size));
    let len = shown.len();
    let mut strip = row()
        .key("doc-tabs")
        .role("list")
        .label(TabWords::Strip.text(l))
        .shrink()
        .min_w(t.layout.space.none);
    for (index, i) in shown.into_iter().enumerate() {
        let place = TabPlace { index, len, size };
        strip = strip.child(cell(t, tabs, &tabs.tabs[i], (place, host)));
    }
    let mut bar = row()
        .key("doc-tab-strip")
        .role("tablist")
        .label(TabWords::Strip.text(l))
        .w_full()
        .min_h(crate::look::control_height(t, size))
        .center_y()
        .child(strip);
    if !rest.is_empty() {
        bar = bar.child(overflow(t, tabs, &rest, host.send, layer));
    }
    hairline(t, bar)
}
