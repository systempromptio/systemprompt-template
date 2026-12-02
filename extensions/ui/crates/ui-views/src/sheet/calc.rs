//! Formulas computed with `IronCalc`, the engine core evaluates with, so a
//! value seen here is the value an agent or an export reads. The engine is a
//! cache replayed from the typed cells: only inputs that changed are
//! entered again, and a change of sheets or extent rebuilds it.

use std::collections::BTreeMap;

use ironcalc_base::Model;
use ironcalc_base::cell::CellValue;
use ironcalc_base::number_format::format_number;
use ironcalc_base::types::CellType;

use super::model::SheetPage;

const BOOK: &str = "workbook";
const LOCALE: &str = "en";
const ZONE: &str = "UTC";
const LANGUAGE: &str = "en";

/// Why the formula engine could not start, in the engine's own words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SheetCalcError {
    Engine(String),
}

impl std::fmt::Display for SheetCalcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Engine(why) => write!(f, "the formula engine refused to start: {why}"),
        }
    }
}

impl std::error::Error for SheetCalcError {}

/// What a cell shows once evaluated, and what kind of value it is.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CellShown {
    pub text: String,
    pub kind: ShownKind,
}

/// The kind of value a cell holds after evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ShownKind {
    #[default]
    Empty,
    Text,
    Number,
    Logical,
    Error,
}

type Shape = Vec<(Option<String>, usize, usize)>;

// Why: the engine and the inputs it last saw, by sheet.
pub(crate) struct Calc {
    model: Model<'static>,
    shape: Shape,
    seen: Vec<BTreeMap<(usize, usize), String>>,
}

impl std::fmt::Debug for Calc {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Calc")
            .field("shape", &self.shape)
            .finish_non_exhaustive()
    }
}

fn shape_of(pages: &[SheetPage]) -> Shape {
    pages
        .iter()
        .map(|p| (p.name.clone(), p.rows, p.cols))
        .collect()
}

fn inputs(page: &SheetPage) -> BTreeMap<(usize, usize), String> {
    page.cells
        .iter()
        .filter(|(_, c)| !c.input.is_empty())
        .map(|(k, c)| (*k, c.input.clone()))
        .collect()
}

fn at(i: usize) -> i32 {
    i32::try_from(i + 1).unwrap_or(i32::MAX)
}

fn sheet(i: usize) -> u32 {
    u32::try_from(i).unwrap_or(u32::MAX)
}

impl Calc {
    pub(crate) fn new(pages: &[SheetPage]) -> Result<Self, SheetCalcError> {
        let model =
            Model::new_empty(BOOK, LOCALE, ZONE, LANGUAGE).map_err(SheetCalcError::Engine)?;
        let mut calc = Self {
            model,
            shape: Vec::new(),
            seen: Vec::new(),
        };
        calc.rebuild(pages)?;
        Ok(calc)
    }

    fn rebuild(&mut self, pages: &[SheetPage]) -> Result<(), SheetCalcError> {
        let mut model =
            Model::new_empty(BOOK, LOCALE, ZONE, LANGUAGE).map_err(SheetCalcError::Engine)?;
        for (i, page) in pages.iter().enumerate() {
            if i > 0 {
                // Why: discard-ok: the engine names the sheet it adds; the name is set below.
                let _ = model.new_sheet();
            }
            if let Some(name) = &page.name {
                // Why: discard-ok: a name the engine refuses keeps its default; references to
                // it by that name miss, as on the web.
                model.rename_sheet_by_index(sheet(i), name).ok();
            }
            for ((row, col), input) in inputs(page) {
                // Why: discard-ok: an input the engine cannot take stays as typed and the cell
                // shows it raw.
                model.set_user_input(sheet(i), at(row), at(col), input).ok();
            }
        }
        model.evaluate();
        self.model = model;
        self.shape = shape_of(pages);
        self.seen = pages.iter().map(inputs).collect();
        Ok(())
    }

    // Why: the cells whose input changed are entered again and the rest
    // left; the engine evaluates once for the lot.
    pub(crate) fn sync(&mut self, pages: &[SheetPage]) -> Result<(), SheetCalcError> {
        if shape_of(pages) != self.shape {
            return self.rebuild(pages);
        }
        for (i, page) in pages.iter().enumerate() {
            let now = inputs(page);
            let before = std::mem::take(&mut self.seen[i]);
            for (key, input) in &now {
                if before.get(key) != Some(input) {
                    // Why: discard-ok: an input the engine cannot take stays as typed.
                    self.model
                        .set_user_input(sheet(i), at(key.0), at(key.1), input.clone())
                        .ok();
                }
            }
            for key in before.keys().filter(|k| !now.contains_key(k)) {
                // Why: discard-ok: clearing a cell the engine never held is nothing to report.
                self.model
                    .set_user_input(sheet(i), at(key.0), at(key.1), String::new())
                    .ok();
            }
            self.seen[i] = now;
        }
        self.model.evaluate();
        Ok(())
    }

    pub(crate) fn shown(
        &self,
        page: usize,
        (row, col): (usize, usize),
        fmt: Option<&str>,
    ) -> CellShown {
        let filled = self
            .seen
            .get(page)
            .is_some_and(|s| s.contains_key(&(row, col)));
        if !filled {
            return CellShown::default();
        }
        let (s, r, c) = (sheet(page), at(row), at(col));
        let kind = match self.model.get_cell_type(s, r, c) {
            Ok(CellType::Text) | Err(_) => ShownKind::Text,
            Ok(CellType::LogicalValue) => ShownKind::Logical,
            Ok(CellType::ErrorValue) => ShownKind::Error,
            Ok(_) => ShownKind::Number,
        };
        let value = self.model.get_cell_value_by_index(s, r, c);
        let text = match (fmt, value) {
            (Some(code), Ok(CellValue::Number(n))) if kind == ShownKind::Number => {
                format_number(n, code, LOCALE).text
            },
            _ => self
                .model
                .get_formatted_cell_value(s, r, c)
                .unwrap_or_else(|_| self.seen[page][&(row, col)].clone()),
        };
        CellShown { text, kind }
    }
}
