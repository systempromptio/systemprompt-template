//! The table view: a header row of column titles, then one row per record
//! whose cells are text or any element, with a leading selection column, a
//! whole-row activation separate from selection, and a compact layout that
//! drops the secondary columns.

use std::rc::Rc;

use super::column::{ColumnWidth, ViewColumn, ViewRow};
use super::head::head;
use super::row::{Nav, RowCx, body};
use super::strings::TableWords;
use crate::empty_state::EmptyState;
use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, col, row};

pub(super) type Pick<S> = Rc<dyn Fn(&mut S, &str)>;

// Why: Page Up and Page Down move focus about a window of the densest list.
const PAGE_ROWS: usize = 10;
pub(super) type Whole<S> = Rc<dyn Fn(&mut S)>;

/// A table of records the caller owns, with the intents it answers.
pub struct TableView<S> {
    key: String,
    label: String,
    columns: Vec<ViewColumn>,
    rows: Vec<ViewRow>,
    class: SizeClass,
    locale: Locale,
    empty: Option<String>,
    select: Option<Pick<S>>,
    select_all: Option<Whole<S>>,
    activate: Option<Pick<S>>,
    sort: Option<Pick<S>>,
}

impl<S: 'static> TableView<S> {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            columns: Vec::new(),
            rows: Vec::new(),
            class: SizeClass::Regular,
            locale: Locale::En,
            empty: None,
            select: None,
            select_all: None,
            activate: None,
            sort: None,
        }
    }

    #[must_use]
    pub fn columns(mut self, columns: Vec<ViewColumn>) -> Self {
        self.columns = columns;
        self
    }

    #[must_use]
    pub fn rows(mut self, rows: Vec<ViewRow>) -> Self {
        self.rows = rows;
        self
    }

    #[must_use]
    pub fn row(mut self, row: ViewRow) -> Self {
        self.rows.push(row);
        self
    }

    #[must_use]
    pub const fn size_class(mut self, class: SizeClass) -> Self {
        self.class = class;
        self
    }

    #[must_use]
    pub const fn locale(mut self, locale: Locale) -> Self {
        self.locale = locale;
        self
    }

    #[must_use]
    pub fn empty(mut self, line: impl Into<String>) -> Self {
        self.empty = Some(line.into());
        self
    }

    // Why: with a select intent each row leads with a checkbox, and a press
    // on the row or its checkbox hands the row's id to the caller.
    #[must_use]
    pub fn on_select(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.select = Some(Rc::new(f));
        self
    }

    #[must_use]
    pub fn on_select_all(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.select_all = Some(Rc::new(f));
        self
    }

    // Why: opening a record is a double press or Enter, never a single press,
    // so selecting a row does not open it.
    #[must_use]
    pub fn on_activate(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.activate = Some(Rc::new(f));
        self
    }

    #[must_use]
    pub fn on_sort(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.sort = Some(Rc::new(f));
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let compact = self.class.is_compact();
        let shown: Vec<(usize, &ViewColumn)> = self
            .columns
            .iter()
            .enumerate()
            .filter(|(_, c)| c.shown(compact))
            .collect();
        let selecting = self.select.is_some();
        let picked = self.rows.iter().filter(|r| r.selected).count();
        let all = (
            !self.rows.is_empty() && picked == self.rows.len(),
            picked > 0,
        );
        let mut grid = col().key(format!("{}-grid", self.key)).w_full().child(head(
            t,
            (self.key.as_str(), self.class, self.locale),
            &shown,
            (selecting, self.select_all.clone(), all),
            self.sort.as_ref(),
        ));
        let cx = RowCx {
            t,
            key: &self.key,
            columns: &shown,
            class: self.class,
            locale: self.locale,
            select: self.select.clone(),
            activate: self.activate.clone(),
        };
        let count = self.rows.len();
        let ids: Vec<String> = self.rows.iter().map(|r| r.id.clone()).collect();
        let last = count.saturating_sub(1);
        for (index, line) in self.rows.into_iter().enumerate() {
            let nav = Nav {
                up: index.checked_sub(1).and_then(|at| ids.get(at)).cloned(),
                down: ids.get(index + 1).cloned(),
                page_up: (index > 0)
                    .then(|| ids.get(index.saturating_sub(PAGE_ROWS)))
                    .flatten()
                    .cloned(),
                page_down: (index < last)
                    .then(|| ids.get((index + PAGE_ROWS).min(last)))
                    .flatten()
                    .cloned(),
            };
            grid = grid.child(body(&cx, index, line, nav));
        }
        let mut root = col()
            .key(self.key.clone())
            .role("table")
            .label(self.label.clone())
            .row_count(count + 1)
            .column_count(shown.len() + usize::from(selecting))
            .w_full()
            .child(grid);
        if count == 0 {
            let line = self
                .empty
                .clone()
                .unwrap_or_else(|| TableWords::Empty.text(self.locale).to_owned());
            root = root.child(EmptyState::new(format!("{}-empty", self.key), line).build(t));
        }
        root
    }
}

// Why: one box per cell at its column's width, so the header and the rows
// line up; a figure column puts its content at the trailing edge.
pub(super) fn sized(t: &Tokens, key: String, width: ColumnWidth, numeric: bool) -> El {
    let s = &t.layout.space;
    let el = row().key(key).px(s.sm).gap(s.xs).center_y();
    let el = match width {
        ColumnWidth::Fixed(w) => el.w(w),
        ColumnWidth::Flex(share) => el.grow(share).shrink().min_w(s.none),
    };
    if numeric { el.justify_end() } else { el }
}

// Why: the selection column is as wide as the target a pointer or a finger
// needs to reach its checkbox.
pub(super) const fn selection_width(t: &Tokens, class: SizeClass) -> ColumnWidth {
    ColumnWidth::Fixed(class.hit_target(t))
}

impl<S> std::fmt::Debug for TableView<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TableView")
            .field("key", &self.key)
            .field("label", &self.label)
            .field("columns", &self.columns)
            .finish_non_exhaustive()
    }
}
