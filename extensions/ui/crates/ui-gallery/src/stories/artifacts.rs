//! The working pane's renderers: a data table, bar, line and pie charts, a
//! form and a data list, each with the data an agent would hand back.

use systemprompt_artifact_wire::{Column, ListItem};
use systemprompt_ui_components::chart::{Chart, ChartKind, ChartPoint, ChartSeries};
use systemprompt_ui_components::data_list::DataList;
use systemprompt_ui_components::form::{
    FieldKind, FormDraft, FormEvents, FormField, FormView, FormWords,
};
use systemprompt_ui_components::table::DataTable;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use crate::story::{Gallery, Story, page, page_with};

const REGIONS: [(&str, &str, f64, f64); 5] = [
    ("North America", "Ada Okafor", 1_284_500.0, 12.4),
    ("Europe", "Lena Fischer", 968_250.75, 8.1),
    ("Asia Pacific", "Kenji Sato", 1_102_000.0, 15.9),
    ("Latin America", "Sofia Reyes", 312_480.5, -2.3),
    ("Middle East and Africa", "Omar Haddad", 205_900.0, 4.7),
];

fn table(t: &Tokens, rows: bool) -> El {
    let columns = vec![
        Column::new("region", "Region", false),
        Column::new("owner", "Owner", false),
        Column::new("revenue", "Revenue (USD)", true),
        Column::new("growth", "Growth (%)", true),
    ];
    let body: Vec<Vec<String>> = if rows {
        REGIONS
            .iter()
            .map(|(r, o, v, g)| {
                vec![
                    (*r).to_owned(),
                    (*o).to_owned(),
                    systemprompt_ui_components::table::figure(*v),
                    systemprompt_ui_components::table::figure(*g),
                ]
            })
            .collect()
    } else {
        Vec::new()
    };
    let caption = format!("{} rows", body.len());
    page(
        t,
        DataTable::new("table", "Revenue by region")
            .columns(columns)
            .rows(body)
            .caption(caption)
            .empty("No rows yet.")
            .build(t),
    )
}

fn point(label: &str, value: f64) -> ChartPoint {
    ChartPoint {
        label: label.to_owned(),
        value,
    }
}

fn quarters(name: &str, values: [f64; 4]) -> ChartSeries {
    ChartSeries {
        name: name.to_owned(),
        points: ["Q1", "Q2", "Q3", "Q4"]
            .iter()
            .zip(values)
            .map(|(q, v)| point(q, v))
            .collect(),
    }
}

fn chart(t: &Tokens, kind: ChartKind, series: Vec<ChartSeries>) -> El {
    page(
        t,
        Chart::new("chart", "Revenue by quarter", kind)
            .series(series)
            .x_label(Some("Quarter".to_owned()))
            .y_label(Some("Revenue (USD thousands)".to_owned()))
            .empty("No values to chart yet.")
            .build(t),
    )
}

fn yearly() -> Vec<ChartSeries> {
    vec![
        quarters("2025", [820.0, 905.5, 990.0, 1_140.0]),
        quarters("2026", [1_010.0, 1_150.0, 1_210.5, 1_380.0]),
    ]
}

fn mix() -> Vec<ChartSeries> {
    vec![ChartSeries {
        name: "Seats by plan".to_owned(),
        points: vec![
            point("Team", 420.0),
            point("Business", 310.0),
            point("Enterprise", 180.0),
            point("Trial", 90.0),
        ],
    }]
}

fn field(key: &str, label: &str, kind: FieldKind, required: bool, hint: Option<&str>) -> FormField {
    FormField {
        key: key.to_owned(),
        label: label.to_owned(),
        kind,
        required,
        placeholder: hint.map(str::to_owned),
    }
}

const fn draft(g: &mut Gallery) -> &mut FormDraft {
    &mut g.form
}

fn form(t: &Tokens, g: &Gallery) -> El {
    let words = FormWords {
        submit: "Submit".to_owned(),
        required: "Fill in this field.".to_owned(),
        not_a_number: "Enter a number, such as 42 or 3.5.".to_owned(),
    };
    let fields = vec![
        field("team", "Team name", FieldKind::Text, true, Some("Platform")),
        field("seats", "Seats", FieldKind::Number, true, Some("25")),
        field(
            "plan",
            "Plan",
            FieldKind::Select {
                options: vec![
                    "Team".to_owned(),
                    "Business".to_owned(),
                    "Enterprise".to_owned(),
                ],
            },
            true,
            Some("Choose a plan"),
        ),
        field(
            "notes",
            "Notes for the admin",
            FieldKind::Multiline,
            false,
            None,
        ),
        field(
            "terms",
            "Accept the order terms",
            FieldKind::Checkbox,
            true,
            None,
        ),
    ];
    let mut layer = Vec::new();
    let view = FormView::new("form", "Seat request", words)
        .fields(fields)
        .submit_label(Some("Request seats".to_owned()))
        .view(
            t,
            &g.form,
            &mut layer,
            FormEvents {
                access: draft,
                submit: std::rc::Rc::new(|_: &mut Gallery, _| {}),
                change: None,
            },
        );
    page_with(t, view, layer)
}

fn list(t: &Tokens) -> El {
    let item = |title: &str, detail: &str, done: bool| ListItem {
        title: title.to_owned(),
        detail: Some(detail.to_owned()),
        done: Some(done),
    };
    page(
        t,
        DataList::new("list", "Launch checklist")
            .items(vec![
                item("Draft the release notes", "Owner: Lena, due Monday", true),
                item("Record the demo", "Owner: Kenji, 4 minutes", true),
                item("Brief the support team", "Owner: Sofia", false),
                item(
                    "Schedule the announcement",
                    "Owner: Omar, after legal review",
                    false,
                ),
            ])
            .marks("done", "not done")
            .empty("No items yet.")
            .build(t),
    )
}

pub(super) const STORIES: &[Story] = &[
    story!(
        "table/regions",
        "Data table",
        "table",
        "Five regions with words at the start and figures at the end of their cells, alternate rows on the first layer and the row count under it.",
        |t, _| table(t, true)
    ),
    story!(
        "table/empty",
        "Data table, empty",
        "table",
        "A table with its header and no rows says so in one line.",
        |t, _| table(t, false)
    ),
    story!(
        "chart/bar",
        "Chart, bars",
        "chart",
        "Two years of quarterly revenue as grouped bars on round-number ticks, with a legend.",
        |t, _| chart(t, ChartKind::Bar, yearly())
    ),
    story!(
        "chart/line",
        "Chart, lines",
        "chart",
        "The same two years as lines across the pane's width.",
        |t, _| chart(t, ChartKind::Line, yearly())
    ),
    story!(
        "chart/pie",
        "Chart, pie",
        "chart",
        "Seats by plan as a pie with a legend per slice.",
        |t, _| chart(t, ChartKind::Pie, mix())
    ),
    story!(
        "chart/single",
        "Chart, one point",
        "chart",
        "A line with one value draws a dot rather than nothing.",
        |t, _| chart(
            t,
            ChartKind::Line,
            vec![quarters("2026", [1_010.0, f64::NAN, f64::NAN, f64::NAN])]
        )
    ),
    story!(
        "form/request",
        "Form",
        "form",
        "A seat request with text, number, select, multiline and checkbox fields, required marks and the agent's submit label.",
        form
    ),
    story!(
        "data-list/checklist",
        "Data list",
        "list",
        "A launch checklist at compact density with done marks and details.",
        |t, _| list(t)
    ),
];
