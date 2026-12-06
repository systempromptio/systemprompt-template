//! The sheet's state: the workbook as last received with the edits made
//! here laid over it, the engine's values, the selection, the draft being
//! typed, the sheet tabs and the grid's scroll. Every change the reader
//! makes is applied here at once and queued as a typed [`SheetEdit`].

use systemprompt_identifiers::DocumentNodeId;
use systemprompt_ui_components::drag_list::DragState;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::TextEdit;

use super::axis::Track;
use super::calc::{Calc, CellShown, SheetCalcError};
use super::model::{SheetAccess, SheetEdit, SheetPage};
use super::selection::{GridPos, GridSelection};

// Why: a column is this many ems of the interface type wide and the row
// header this many, as the web grid's stylesheet sets them.
const COLUMN_EMS: f32 = 7.5;
const HEADER_EMS: f32 = 3.5;

// Why: the grid's sizes, from the theme: a row, a column, the row header
// and the least a resize may leave.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct GridMetrics {
    pub(crate) row: f32,
    pub(crate) col: f32,
    pub(crate) head: f32,
    pub(crate) least: f32,
}

impl GridMetrics {
    fn of(t: &Tokens) -> Self {
        let em = t.kit.ty.ui.size;
        Self {
            row: t.layout.row,
            col: em * COLUMN_EMS,
            head: em * HEADER_EMS,
            least: t.layout.space.lg,
        }
    }
}

// Why: the tool row's four menus, of which at most one is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BarMenu {
    Format,
    Rows,
    Columns,
    More,
}

/// The open spreadsheet's state, which the host keeps and lends the view.
// Why: the grid offers empty cells past the data, as a spreadsheet does, so
// an empty sheet fills its pane and a new value can go anywhere in view.
pub(crate) const SHOWN_ROWS: usize = 100;
pub(crate) const SHOWN_COLS: usize = 26;

#[derive(Debug)]
pub struct SheetState {
    pub locale: Locale,
    pub size: SizeClass,
    pub(crate) pages: Vec<SheetPage>,
    pub(crate) active: usize,
    pub(crate) selection: GridSelection,
    pub(crate) editing: Option<GridPos>,
    pub(crate) cell_field: TextEdit,
    pub(crate) bar_field: TextEdit,
    pub(crate) rename_field: TextEdit,
    pub(crate) renaming: Option<DocumentNodeId>,
    pub(crate) tab_drag: DragState,
    pub(crate) format_menu: bool,
    pub(crate) rows_menu: bool,
    pub(crate) columns_menu: bool,
    pub(crate) more_open: bool,
    pub(crate) tracks: Vec<[Track; 2]>,
    pub(crate) metrics: GridMetrics,
    pub(crate) scroll: [f32; 2],
    pub(crate) viewport: [f32; 2],
    pub(crate) access: SheetAccess,
    pub(crate) calc: Calc,
    pub(crate) rev: u64,
    pub(crate) edits: Vec<SheetEdit>,
    pub(crate) peers: Vec<super::peers::SheetPeer>,
    pub(crate) comment_withheld: bool,
}

impl SheetState {
    pub fn new(
        t: &Tokens,
        pages: Vec<SheetPage>,
        access: SheetAccess,
        locale: Locale,
    ) -> Result<Self, SheetCalcError> {
        let calc = Calc::new(&pages)?;
        let metrics = GridMetrics::of(t);
        let mut state = Self {
            locale,
            size: SizeClass::Regular,
            pages: Vec::new(),
            active: 0,
            selection: GridSelection::default(),
            editing: None,
            cell_field: TextEdit::default(),
            bar_field: TextEdit::default(),
            rename_field: TextEdit::default(),
            renaming: None,
            tab_drag: DragState::default(),
            format_menu: false,
            rows_menu: false,
            columns_menu: false,
            more_open: false,
            tracks: Vec::new(),
            metrics,
            scroll: [0.0; 2],
            viewport: [0.0; 2],
            access,
            calc,
            rev: 0,
            edits: Vec::new(),
            peers: Vec::new(),
            comment_withheld: false,
        };
        state.adopt(pages);
        Ok(state)
    }

    // Why: the workbook as the document now holds it (a remote change or
    // the echo of one made here). The draft being typed is kept, so a
    // change to the cell under the caret never overwrites it.
    pub fn receive(&mut self, pages: Vec<SheetPage>) -> Result<(), SheetCalcError> {
        self.calc.sync(&pages)?;
        self.adopt(pages);
        Ok(())
    }

    fn adopt(&mut self, pages: Vec<SheetPage>) {
        let m = self.metrics;
        self.tracks
            .resize_with(pages.len(), || [Track::new(m.row, 0), Track::new(m.col, 0)]);
        for (track, page) in self.tracks.iter_mut().zip(&pages) {
            track[0].set_count(page.rows.max(SHOWN_ROWS));
            track[1].set_count(page.cols.max(SHOWN_COLS));
        }
        self.pages = pages;
        let renamed_gone = self
            .renaming
            .as_ref()
            .is_some_and(|id| !self.pages.iter().any(|p| &p.id == id));
        if renamed_gone {
            self.renaming = None;
        }
        self.active = self.active.min(self.pages.len().saturating_sub(1));
        self.selection.clamp(self.extent());
        self.rev += 1;
        if self.editing.is_none() {
            self.show_head();
        }
    }

    pub(crate) const fn menu_open(&self, menu: BarMenu) -> bool {
        match menu {
            BarMenu::Format => self.format_menu,
            BarMenu::Rows => self.rows_menu,
            BarMenu::Columns => self.columns_menu,
            BarMenu::More => self.more_open,
        }
    }

    pub(crate) const fn close_menus(&mut self) {
        self.format_menu = false;
        self.rows_menu = false;
        self.columns_menu = false;
        self.more_open = false;
    }

    pub(crate) const fn toggle_menu(&mut self, menu: BarMenu) {
        let open = !self.menu_open(menu);
        self.close_menus();
        match menu {
            BarMenu::Format => self.format_menu = open,
            BarMenu::Rows => self.rows_menu = open,
            BarMenu::Columns => self.columns_menu = open,
            BarMenu::More => self.more_open = open,
        }
    }

    pub fn take_edits(&mut self) -> Vec<SheetEdit> {
        std::mem::take(&mut self.edits)
    }

    #[must_use]
    pub fn pages(&self) -> &[SheetPage] {
        &self.pages
    }

    #[must_use]
    pub const fn active(&self) -> usize {
        self.active
    }

    #[must_use]
    pub const fn selection(&self) -> GridSelection {
        self.selection
    }

    #[must_use]
    pub fn renaming_tab(&self) -> Option<usize> {
        let id = self.renaming.as_ref()?;
        self.pages.iter().position(|p| &p.id == id)
    }

    #[must_use]
    pub const fn editing(&self) -> Option<GridPos> {
        self.editing
    }

    #[must_use]
    pub fn draft(&self) -> &str {
        &self.bar_field.text
    }

    #[must_use]
    pub const fn access(&self) -> SheetAccess {
        self.access
    }

    pub fn set_access(&mut self, access: SheetAccess) {
        self.access = access;
        if access == SheetAccess::View {
            self.editing = None;
            self.renaming = None;
            self.show_head();
        }
        self.rev += 1;
    }

    pub(crate) fn can_edit(&self) -> bool {
        self.access == SheetAccess::Edit && !self.pages.is_empty()
    }

    #[must_use]
    pub fn shown(&self, row: usize, col: usize) -> CellShown {
        let fmt = self
            .page()
            .and_then(|p| p.cells.get(&(row, col)))
            .and_then(|c| c.fmt.as_deref());
        self.calc.shown(self.active, (row, col), fmt)
    }

    pub(crate) fn page(&self) -> Option<&SheetPage> {
        self.pages.get(self.active)
    }

    pub(crate) fn input(&self, row: usize, col: usize) -> &str {
        self.page().map_or("", |p| p.input(row, col))
    }

    pub(crate) fn extent(&self) -> (usize, usize) {
        self.tracks
            .get(self.active)
            .map_or((1, 1), |t| (t[0].count(), t[1].count()))
    }

    pub(crate) fn track(&self, axis: usize) -> Option<&Track> {
        self.tracks.get(self.active).map(|t| &t[axis])
    }

    // Why: with no draft open the formula bar shows the active cell's input.
    pub(crate) fn show_head(&mut self) {
        let head = self.selection.head;
        let text = self.input(head.row, head.col).to_owned();
        self.bar_field = TextEdit::new(text);
    }

    pub(crate) fn resync(&mut self) {
        // Why: discard-ok: the engine keeps its last values until the next workbook
        self.calc.sync(&self.pages).ok();
        self.rev += 1;
    }
}
