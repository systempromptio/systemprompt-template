// The working pane: each artifact kind drawn from the pane's model under
// its header (title, kind, version); the table's headers, cells, figure
// alignment and row count; the chart's summary that lists every value; the
// list's done marks; and the form, whose submit is held back by required
// and number checks reported per field, and otherwise sends typed values.

use systemprompt_ui_views::artifact::{
    ARTIFACT_KEY, ArtifactBody, ArtifactHost, ArtifactIntent, ArtifactKind, ArtifactView, Cell,
    ChartKind, FieldKind, FormDraft, FormField, FormValue, ListItem, Point, SUBMIT_KEY, Series,
    TableColumn, VERSION_KEY, artifact, body_key,
};
use systemprompt_ui_views::components::theme::rune::{Cx, El, ElementInfo, Env, Runtime};
use systemprompt_ui_views::components::theme::rune_kit::root;
use systemprompt_ui_views::components::theme::{Embedded, Tokens, UiTheme};
use systemprompt_ui_views::frame::SizeClass;

const PANE: (f32, f32) = (480.0, 900.0);
const STEP: f64 = 1.0 / 60.0;

struct App {
    view: ArtifactView,
    draft: FormDraft,
    intents: Vec<ArtifactIntent>,
}

fn tokens() -> &'static Tokens {
    UiTheme::embedded(Embedded::Systemprompt).tokens(false)
}

fn draft(app: &mut App) -> &mut FormDraft {
    &mut app.draft
}

fn apply(app: &mut App, intent: ArtifactIntent) {
    app.intents.push(intent);
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    let host = ArtifactHost { draft, send: apply };
    let pane = artifact(
        tokens(),
        &app.view,
        &app.draft,
        &mut layer,
        host,
        SizeClass::Regular,
    );
    root(pane, layer)
}

fn run(body: ArtifactBody) -> Runtime<App> {
    let app = App {
        view: ArtifactView {
            id: "art_1".to_owned(),
            title: "Quarterly plan".to_owned(),
            version: 3,
            body,
        },
        draft: FormDraft::default(),
        intents: Vec::new(),
    };
    let mut rt = Runtime::new(app, view, PANE, Env::new(false, 2.0));
    rt.frame(0.0);
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<App>) {
    for _ in 0..30 {
        rt.frame(STEP);
    }
}

fn find(rt: &Runtime<App>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .unwrap_or_else(|| panic!("no element keyed {key}"))
}

fn has(rt: &Runtime<App>, key: &str) -> bool {
    rt.elements()
        .iter()
        .any(|e| e.key.as_deref() == Some(key) && !e.exiting)
}

fn label(rt: &Runtime<App>, key: &str) -> String {
    find(rt, key).label.unwrap_or_default()
}

fn click(rt: &mut Runtime<App>, key: &str) {
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("{key} is not laid out"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

fn table() -> ArtifactBody {
    ArtifactBody::Table {
        columns: vec![
            TableColumn {
                key: "region".to_owned(),
                label: "Region".to_owned(),
                numeric: false,
            },
            TableColumn {
                key: "revenue".to_owned(),
                label: "Revenue".to_owned(),
                numeric: true,
            },
        ],
        rows: vec![
            vec![Cell::Text("North".to_owned()), Cell::Number(1200.0)],
            vec![Cell::Text("South".to_owned()), Cell::Number(87.5)],
            vec![Cell::Text("West".to_owned()), Cell::Empty],
        ],
    }
}

fn form() -> ArtifactBody {
    let field = |key: &str, label: &str, kind: FieldKind, required: bool| FormField {
        key: key.to_owned(),
        label: label.to_owned(),
        kind,
        required,
        placeholder: None,
    };
    ArtifactBody::Form {
        fields: vec![
            field("name", "Team name", FieldKind::Text, true),
            field("seats", "Seats", FieldKind::Number, true),
            field(
                "plan",
                "Plan",
                FieldKind::Select {
                    options: vec!["Team".to_owned(), "Enterprise".to_owned()],
                },
                true,
            ),
            field("notes", "Notes", FieldKind::Multiline, false),
            field("agree", "Accept the terms", FieldKind::Checkbox, true),
        ],
        submit_label: Some("Request seats".to_owned()),
    }
}

#[test]
fn the_header_names_the_title_kind_and_version() {
    let rt = run(table());
    assert_eq!(find(&rt, ARTIFACT_KEY).role, "region");
    assert_eq!(label(&rt, ARTIFACT_KEY), "Quarterly plan");
    assert_eq!(label(&rt, VERSION_KEY), "Version 3");
    assert!(has(&rt, &body_key(ArtifactKind::Table)));
    assert_eq!(body_key(ArtifactKind::Chart), "artifact-chart");
}

#[test]
fn a_table_has_its_headers_cells_and_row_count() {
    let rt = run(table());
    let key = body_key(ArtifactKind::Table);
    assert_eq!(find(&rt, &key).role, "table");
    let head = find(&rt, &format!("{key}-head-1"));
    assert_eq!(
        (head.role, head.label.as_deref()),
        ("columnheader", Some("Revenue"))
    );
    let cell = find(&rt, &format!("{key}-cell-0-1"));
    assert_eq!((cell.role, cell.label.as_deref()), ("cell", Some("1200")));
    assert_eq!(label(&rt, &format!("{key}-cell-1-1")), "87.5");
    assert_eq!(label(&rt, &format!("{key}-cell-2-1")), "");
    assert_eq!(find(&rt, &format!("{key}-row-0")).role, "row");
    assert_eq!(label(&rt, &format!("{key}-caption")), "3 rows");
}

#[test]
fn figures_sit_at_the_cell_end_and_words_at_its_start() {
    let rt = run(table());
    let key = body_key(ArtifactKind::Table);
    let end = |e: &ElementInfo| e.rect[0] + e.rect[2];
    let (num_cell, num_text) = (
        find(&rt, &format!("{key}-cell-1-1")),
        find(&rt, &format!("{key}-text-1-1")),
    );
    let (word_cell, word_text) = (
        find(&rt, &format!("{key}-cell-1-0")),
        find(&rt, &format!("{key}-text-1-0")),
    );
    let inset = tokens().layout.space.sm;
    assert!((end(&num_cell) - inset - end(&num_text)).abs() < 1.0);
    assert!((word_text.rect[0] - word_cell.rect[0] - inset).abs() < 1.0);
}

#[test]
fn an_empty_table_says_so() {
    let rt = run(ArtifactBody::Table {
        columns: vec![TableColumn {
            key: "a".to_owned(),
            label: "A".to_owned(),
            numeric: false,
        }],
        rows: Vec::new(),
    });
    assert!(has(&rt, "artifact-table-empty"));
    assert_eq!(label(&rt, "artifact-table-caption"), "0 rows");
}

#[test]
fn a_chart_summary_lists_every_value() {
    let rt = run(ArtifactBody::Chart {
        kind: ChartKind::Bar,
        x_label: Some("Quarter".to_owned()),
        y_label: Some("Revenue (k)".to_owned()),
        series: vec![
            Series {
                name: "2025".to_owned(),
                points: vec![
                    Point {
                        label: "Q1".to_owned(),
                        value: 120.0,
                    },
                    Point {
                        label: "Q2".to_owned(),
                        value: 135.5,
                    },
                ],
            },
            Series {
                name: "2026".to_owned(),
                points: vec![Point {
                    label: "Q1".to_owned(),
                    value: 140.0,
                }],
            },
        ],
    });
    let key = body_key(ArtifactKind::Chart);
    assert_eq!(find(&rt, &key).role, "figure");
    assert_eq!(
        label(&rt, &format!("{key}-plot")),
        "Quarterly plan. 2025: Q1 120, Q2 135.5; 2026: Q1 140"
    );
    assert!(has(&rt, &format!("{key}-legend-1")));
}

#[test]
fn a_chart_without_values_says_so() {
    for kind in [ChartKind::Bar, ChartKind::Line, ChartKind::Pie] {
        let rt = run(ArtifactBody::Chart {
            kind,
            x_label: None,
            y_label: None,
            series: Vec::new(),
        });
        assert!(has(&rt, "artifact-chart-empty"), "{kind:?}");
    }
}

#[test]
fn a_list_marks_done_items_and_says_so() {
    let item = |title: &str, done: Option<bool>| ListItem {
        title: title.to_owned(),
        detail: Some("Owner: Ada".to_owned()),
        done,
    };
    let rt = run(ArtifactBody::List {
        items: vec![
            item("Draft the brief", Some(true)),
            item("Book the room", Some(false)),
        ],
    });
    let key = body_key(ArtifactKind::List);
    assert_eq!(find(&rt, &key).role, "list");
    assert!(has(&rt, &format!("{key}-done-0")));
    assert!(!has(&rt, &format!("{key}-done-1")));
    assert!(has(&rt, &format!("{key}-open-1")));
    assert_eq!(
        label(&rt, &format!("{key}-item-0")),
        "Draft the brief, done. Owner: Ada"
    );
}

#[test]
fn required_fields_hold_back_submit_and_report_each() {
    let mut rt = run(form());
    rt.state.draft.set_text("seats", "many");
    rt.frame(STEP);
    click(&mut rt, SUBMIT_KEY);
    assert!(rt.state.intents.is_empty(), "{:?}", rt.state.intents);
    let errors: Vec<&str> = rt.state.draft.errors().keys().map(String::as_str).collect();
    assert_eq!(errors, ["agree", "name", "plan", "seats"]);
    assert_ne!(rt.state.draft.error("seats"), rt.state.draft.error("name"));
    assert!(has(&rt, "artifact-form-plan-error"));
    assert!(has(&rt, "artifact-form-agree-error"));
    assert!(!rt.state.draft.submitting());
}

#[test]
fn a_valid_form_submits_typed_values() {
    let mut rt = run(form());
    rt.state.draft.set_text("name", "Platform");
    rt.state.draft.set_text("seats", "12");
    rt.state.draft.set_choice("plan", "Team");
    rt.frame(STEP);
    click(&mut rt, "artifact-form-agree");
    assert_eq!(
        rt.state.intents.last(),
        Some(&ArtifactIntent::EditField {
            key: "agree".to_owned(),
            value: Cell::Bool(true),
        })
    );
    click(&mut rt, SUBMIT_KEY);
    let value = |key: &str, value: Cell| FormValue {
        key: key.to_owned(),
        value,
    };
    let Some(ArtifactIntent::Submit(sent)) = rt.state.intents.last() else {
        panic!("no submit in {:?}", rt.state.intents);
    };
    assert_eq!((sent.artifact_id.as_str(), sent.version), ("art_1", 3));
    assert_eq!(
        sent.values,
        vec![
            value("name", Cell::Text("Platform".to_owned())),
            value("seats", Cell::Number(12.0)),
            value("plan", Cell::Text("Team".to_owned())),
            value("notes", Cell::Empty),
            value("agree", Cell::Bool(true)),
        ]
    );
    assert!(rt.state.draft.submitting());
    assert_eq!(label(&rt, SUBMIT_KEY), "Request seats");
}

#[test]
fn a_document_draws_its_markdown() {
    let rt = run(ArtifactBody::Text {
        markdown: "# Plan\n\nShip the pane.".to_owned(),
    });
    assert_eq!(label(&rt, &body_key(ArtifactKind::Text)), "Quarterly plan");
}
