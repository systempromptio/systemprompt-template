// The spreadsheet's test host: the sheet state, a clipboard the host keeps,
// and workbooks of any size built from typed cells.

use std::collections::BTreeMap;

use systemprompt_identifiers::DocumentNodeId;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Env, Runtime};
use systemprompt_ui_views::components::theme::rune_kit::root;
use systemprompt_ui_views::components::theme::{Embedded, Tokens, UiTheme};
use systemprompt_ui_views::sheet::{
    SheetAccess, SheetCellInput, SheetEffect, SheetHost, SheetIntent, SheetPage, SheetReport,
    SheetState, sheet_view,
};

pub(crate) const VIEWPORT: (f32, f32) = (1280.0, 800.0);
pub(crate) const DT: f64 = 1.0 / 60.0;

pub(crate) fn tokens() -> &'static Tokens {
    UiTheme::embedded(Embedded::Systemprompt).tokens(false)
}

pub(crate) struct SheetApp {
    pub sheet: SheetState,
    pub clipboard: Option<String>,
}

impl SheetHost for SheetApp {
    fn sheet(&mut self) -> &mut SheetState {
        &mut self.sheet
    }

    fn sheet_intent(&mut self, intent: SheetIntent) {
        match self.sheet.apply(intent) {
            SheetEffect::CopyText(text) => self.clipboard = Some(text),
            SheetEffect::ReadClipboard => {
                if let Some(text) = self.clipboard.clone() {
                    self.sheet.paste(&text);
                }
            },
            SheetEffect::CommentCells(_) => self.sheet.withhold_comment(),
            SheetEffect::Nothing => {},
        }
    }

    fn sheet_report(&mut self, report: SheetReport) {
        self.sheet.report(report);
    }
}

pub(crate) fn page(
    id: &str,
    (rows, cols): (usize, usize),
    cells: &[((usize, usize), &str)],
) -> SheetPage {
    let cells: BTreeMap<(usize, usize), SheetCellInput> = cells
        .iter()
        .map(|(k, v)| {
            (
                *k,
                SheetCellInput {
                    input: (*v).to_owned(),
                    ..SheetCellInput::default()
                },
            )
        })
        .collect();
    SheetPage {
        id: DocumentNodeId::try_new(id).expect("a node id"),
        name: None,
        rows,
        cols,
        cells,
    }
}

pub(crate) fn state(pages: Vec<SheetPage>, access: SheetAccess) -> SheetState {
    SheetState::new(tokens(), pages, access, Locale::En).expect("the engine starts")
}

pub(crate) fn app(pages: Vec<SheetPage>, access: SheetAccess) -> SheetApp {
    SheetApp {
        sheet: state(pages, access),
        clipboard: None,
    }
}

// Why: a sheet as wide and long as asked, its first columns filled with
// numbers and a running sum, the load a large sheet puts on the engine.
pub(crate) fn large(rows: usize, cols: usize, filled: usize) -> SheetPage {
    let mut cells = BTreeMap::new();
    for r in 0..rows {
        for c in 0..filled.min(cols) {
            let input = if c + 1 == filled && r > 0 {
                format!("=A{}+B{}", r + 1, r)
            } else {
                ((r * 7 + c) % 1000).to_string()
            };
            cells.insert(
                (r, c),
                SheetCellInput {
                    input,
                    ..SheetCellInput::default()
                },
            );
        }
    }
    SheetPage {
        id: DocumentNodeId::try_new("large").expect("a node id"),
        name: Some("Large".to_owned()),
        rows,
        cols,
        cells,
    }
}

fn view(app: &SheetApp, _: &mut Cx<SheetApp>) -> El {
    let mut layer = Vec::new();
    let page = sheet_view::<SheetApp>(tokens(), &app.sheet, &mut layer);
    root(page, layer)
}

pub(crate) fn run(app: SheetApp) -> Runtime<SheetApp> {
    let mut rt = Runtime::new(app, view, VIEWPORT, Env::new(false, 2.0));
    rt.check_live_only(false);
    rt.frame(0.0);
    settle(&mut rt);
    rt
}

pub(crate) fn settle(rt: &mut Runtime<SheetApp>) {
    for _ in 0..20 {
        rt.frame(DT);
    }
}
