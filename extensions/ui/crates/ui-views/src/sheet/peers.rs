//! Other people's selected cells as the host hears them over the
//! document's awareness channel, drawn as a box in each person's colour with
//! their name; a cell's stored look; and the cell range a comment pins to.

use systemprompt_identifiers::DocumentNodeId;
use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, el};
use systemprompt_ui_components::typography;

use super::grid::rect;
use super::selection::{GridPos, GridRange, cell_ref};
use super::state::SheetState;
use super::style::CellLook;
use super::words::SheetWords as W;

/// Someone else with the workbook open: the key their colour is read from,
/// their name, and the cells they have selected on one sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetPeer {
    pub key: String,
    pub name: String,
    pub sheet: DocumentNodeId,
    pub range: GridRange,
    pub agent: bool,
}

/// A rectangle of cells on one sheet, written the way core anchors a
/// comment to it: `B2`, or `B2:D9` from the top-left cell.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SheetCellRange {
    pub sheet: DocumentNodeId,
    pub a1: String,
}

pub(crate) fn a1(range: GridRange) -> String {
    let from = cell_ref(GridPos {
        row: range.top,
        col: range.left,
    });
    if range.top == range.bottom && range.left == range.right {
        return from;
    }
    let to = cell_ref(GridPos {
        row: range.bottom,
        col: range.right,
    });
    format!("{from}:{to}")
}

impl SheetState {
    pub fn set_peers(&mut self, peers: Vec<SheetPeer>) {
        self.peers = peers;
    }

    #[must_use]
    pub fn peers(&self) -> &[SheetPeer] {
        &self.peers
    }

    #[must_use]
    pub fn look(&self, row: usize, col: usize) -> Option<CellLook> {
        let style = self.page()?.cells.get(&(row, col))?.style.as_deref()?;
        CellLook::parse(style)
    }

    #[must_use]
    pub fn comment_range(&self) -> Option<SheetCellRange> {
        let page = self.page()?;
        Some(SheetCellRange {
            sheet: page.id.clone(),
            a1: a1(self.selection.range()),
        })
    }

    // Why: the host cannot pin a comment to cells; the control stays and
    // the notice says so while the workbook is open.
    pub const fn withhold_comment(&mut self) {
        self.comment_withheld = true;
    }

    #[must_use]
    pub const fn comment_withheld(&self) -> bool {
        self.comment_withheld
    }
}

pub(crate) fn peer_marks(t: &Tokens, s: &SheetState) -> Vec<El> {
    let Some(page) = s.page() else {
        return Vec::new();
    };
    let edge = t.layout.edge * 2.0;
    s.peers
        .iter()
        .filter(|p| p.sheet == page.id)
        .enumerate()
        .filter_map(|(n, peer)| {
            let r = peer.range;
            let from = GridPos {
                row: r.top,
                col: r.left,
            };
            let to = GridPos {
                row: r.bottom,
                col: r.right,
            };
            let [left, top, wide, tall] = rect(s, from, to)?;
            let tint = Avatar::tint(t, &peer.key);
            let said = W::PeerAt.say(s.locale, &[("name", &peer.name), ("range", &a1(r))]);
            let flag = typography::caption(t, s.size, peer.name.clone())
                .key(format!("sheet-peer-{n}-name"))
                .fill(tint)
                .color(Avatar::ink(t, &peer.key))
                .px(t.layout.space.xxs)
                .a11y_hidden();
            Some(
                el().key(format!("sheet-peer-{n}"))
                    .label(said)
                    .absolute(left, top)
                    .w(wide)
                    .h(tall)
                    .border(edge, tint)
                    .child(flag),
            )
        })
        .collect()
}
