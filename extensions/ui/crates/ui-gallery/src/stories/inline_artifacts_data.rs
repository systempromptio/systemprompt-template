//! The fixtures of the inline artifact stories: the artifacts the agent made
//! (a table, a chart, a list, long text, a form), each held in the section's
//! state as the story needs it looked at.

use systemprompt_ui_sections::artifact::{
    ArtifactBody, ArtifactColumn, ArtifactListItem, ArtifactLook, ArtifactProblem, ArtifactState,
    BodyKind, Field, FieldControl, Load, Plot, Point, Series, SortDir, Sorting, Submit, Value,
};
use systemprompt_ui_sections::row::RowRef;

pub(super) const TABLE: &str = "art-revenue";
pub(super) const CHART: &str = "art-revenue-chart";
pub(super) const LIST: &str = "art-checklist";
pub(super) const TEXT: &str = "art-summary";
pub(super) const FORM: &str = "art-seats";
pub(super) const PENDING: &str = "art-pending";

const MARKETS: [(&str, &str, f64, f64); 12] = [
    ("United States", "North America", 1_284.5, 12.4),
    ("Canada", "North America", 412.0, 9.8),
    ("Brazil", "Latin America", 312.5, -2.3),
    ("Mexico", "Latin America", 205.9, 4.1),
    ("Germany", "Europe", 968.3, 8.1),
    ("France", "Europe", 702.4, 6.3),
    ("United Kingdom", "Europe", 861.0, 7.5),
    ("Spain", "Europe", 301.8, 3.2),
    ("Japan", "Asia Pacific", 1_102.0, 15.9),
    ("India", "Asia Pacific", 640.2, 21.4),
    ("Australia", "Asia Pacific", 488.7, 5.6),
    ("South Africa", "Middle East and Africa", 190.4, 4.7),
];

const SUMMARY: &str = "## Renewal summary\n\nFour supplier contracts worth **1.9 million** a year renew before 31 March. Halden Logistics is the largest at 640k, and its notice is due by 14 January.\n\n- Notice dates are confirmed with legal.\n- Finance sets the negotiating ceiling on Friday.\n- Castellan Freight renews on its own unless notice is given by 2 February.\n\n### What happens next\n\nThe agent drafts the four notice letters, the owners review them, and each goes out by courier on the dates above. Anything that changes a date comes back to this thread.\n\n> A missed notice date renews the contract for another full term.\n\nThe figures come from the signed copies in the Drive, not from the summaries in the contract register.";

fn column(key: &str, label: &str, numeric: bool) -> ArtifactColumn {
    ArtifactColumn {
        key: key.to_owned(),
        heading: label.to_owned(),
        numeric,
    }
}

fn table() -> ArtifactBody {
    let rows = MARKETS
        .iter()
        .map(|(market, region, revenue, growth)| {
            vec![
                Value::Text((*market).to_owned()),
                Value::Text((*region).to_owned()),
                Value::Number(*revenue),
                Value::Number(*growth),
            ]
        })
        .collect();
    ArtifactBody::Table {
        columns: vec![
            column("market", "Market", false),
            column("region", "Region", false),
            column("revenue", "Revenue (USD k)", true),
            column("growth", "Growth (%)", true),
        ],
        rows,
    }
}

fn quarter(label: &str, value: f64) -> Point {
    Point {
        label: label.to_owned(),
        value,
    }
}

fn chart() -> ArtifactBody {
    let series = |name: &str, values: [f64; 4]| Series {
        name: name.to_owned(),
        points: ["Q1", "Q2", "Q3", "Q4"]
            .iter()
            .zip(values)
            .map(|(q, v)| quarter(q, v))
            .collect(),
    };
    ArtifactBody::Chart {
        plot: Plot::Bar,
        x_label: Some("Quarter".to_owned()),
        y_label: Some("Revenue (USD thousands)".to_owned()),
        series: vec![
            series("2025", [820.0, 905.5, 990.0, 1_140.0]),
            series("2026", [1_010.0, 1_150.0, 1_210.5, 1_380.0]),
        ],
    }
}

fn list() -> ArtifactBody {
    let item = |title: &str, detail: &str, done: bool| ArtifactListItem {
        title: title.to_owned(),
        note: Some(detail.to_owned()),
        done: Some(done),
    };
    ArtifactBody::List {
        items: vec![
            item("Confirm notice dates", "Legal has the signed copies", true),
            item("Collect usage figures", "From the billing export", true),
            item(
                "Agree the negotiating position",
                "Finance sets the ceiling",
                false,
            ),
            item("Send the notice letters", "By courier, after review", false),
        ],
    }
}

fn field(key: &str, label: &str, control: FieldControl, required: bool) -> Field {
    Field {
        key: key.to_owned(),
        label: label.to_owned(),
        control,
        required,
        placeholder: None,
    }
}

fn form() -> ArtifactBody {
    let plans = vec![
        "Team".to_owned(),
        "Business".to_owned(),
        "Enterprise".to_owned(),
    ];
    ArtifactBody::Form {
        fields: vec![
            field("team", "Team name", FieldControl::Text, true),
            field("seats", "Seats", FieldControl::Number, true),
            field(
                "plan",
                "Plan",
                FieldControl::Select { options: plans },
                true,
            ),
            field(
                "notes",
                "Notes for the admin",
                FieldControl::Multiline,
                false,
            ),
            field(
                "terms",
                "Accept the order terms",
                FieldControl::Checkbox,
                true,
            ),
        ],
        submit_label: Some("Request seats".to_owned()),
    }
}

pub(super) fn id(key: &str) -> RowRef {
    RowRef(key.to_owned())
}

fn held(items: &[(&str, &str, u32, ArtifactBody)]) -> ArtifactState {
    let mut state = ArtifactState {
        load: Load::Ready,
        ..ArtifactState::default()
    };
    for (key, title, version, body) in items {
        state.hold(id(key), (*title).to_owned(), *version, body.clone());
    }
    state
}

fn one(
    key: &str,
    title: &str,
    version: u32,
    body: ArtifactBody,
    look: impl FnOnce(&mut ArtifactLook),
) -> ArtifactState {
    let mut state = held(&[(key, title, version, body)]);
    if let Some(art) = state.items.get_mut(&id(key)) {
        look(&mut art.look);
    }
    state
}

pub(super) fn everything() -> ArtifactState {
    held(&[
        (TABLE, "Revenue by market", 2, table()),
        (CHART, "Revenue by quarter", 1, chart()),
        (LIST, "Renewal checklist", 3, list()),
        (
            TEXT,
            "Renewal summary",
            1,
            ArtifactBody::Text {
                markdown: SUMMARY.to_owned(),
            },
        ),
        (FORM, "Seat request", 1, form()),
    ])
}

pub(super) fn collapsed() -> ArtifactState {
    one(TABLE, "Revenue by market", 2, table(), |_| {})
}

pub(super) fn sorted() -> ArtifactState {
    one(TABLE, "Revenue by market", 2, table(), |look| {
        look.expanded = true;
        look.sort = Some(Sorting {
            column: "revenue".to_owned(),
            dir: SortDir::Descending,
        });
    })
}

pub(super) fn filtered(text: &str) -> ArtifactState {
    one(TABLE, "Revenue by market", 2, table(), |look| {
        look.expanded = true;
        text.clone_into(&mut look.filter);
    })
}

pub(super) fn chart_state() -> ArtifactState {
    one(CHART, "Revenue by quarter", 1, chart(), |_| {})
}

pub(super) fn list_state() -> ArtifactState {
    one(LIST, "Renewal checklist", 3, list(), |_| {})
}

pub(super) fn text_state() -> ArtifactState {
    let body = ArtifactBody::Text {
        markdown: SUMMARY.to_owned(),
    };
    one(TEXT, "Renewal summary", 1, body, |_| {})
}

fn drafted(look: &mut ArtifactLook) {
    look.expanded = true;
    look.draft = vec![
        ("team".to_owned(), Value::Text("Platform".to_owned())),
        ("seats".to_owned(), Value::Number(25.0)),
        ("plan".to_owned(), Value::Text("Business".to_owned())),
        ("terms".to_owned(), Value::Bool(true)),
    ];
}

pub(super) fn form_draft() -> ArtifactState {
    one(FORM, "Seat request", 1, form(), drafted)
}

pub(super) fn form_sending() -> ArtifactState {
    one(FORM, "Seat request", 1, form(), |look| {
        drafted(look);
        look.submit = Submit::Sending;
    })
}

pub(super) fn form_failed() -> ArtifactState {
    let mut state = one(FORM, "Seat request", 1, form(), |look| {
        drafted(look);
        look.submit = Submit::Failed;
    });
    state.problem = Some(ArtifactProblem::NotSent);
    state
}

pub(super) fn skeleton() -> ArtifactState {
    let mut state = ArtifactState {
        load: Load::Loading,
        ..ArtifactState::default()
    };
    state.note(
        id(PENDING),
        "Revenue by market".to_owned(),
        BodyKind::Table,
        2,
    );
    state
}

pub(super) fn unreadable() -> ArtifactState {
    let mut state = skeleton();
    state.load = Load::Failed(ArtifactProblem::Unreadable);
    state.problem = Some(ArtifactProblem::Unreadable);
    state
}

pub(super) fn listed() -> ArtifactState {
    ArtifactState {
        list_open: true,
        ..everything()
    }
}
