//! Seeds for the artifacts drawn inline in the conversation.
//!
//! The first session with one more turn in which the agent made a table, a
//! chart or a form, each held in the transcript's artifact section as the store
//! would have returned it, and the header's count with its list open.

use systemprompt_identifiers::ArtifactId;
use systemprompt_models::session::{ArtifactKind, PartBody};
use systemprompt_ui_sections::artifact::{
    ArtifactBody, ArtifactColumn, ArtifactIntent, ArtifactListItem, ArtifactLook, ArtifactPort,
    ArtifactRequest, ArtifactState, Field, FieldControl, Load, Plot, Point, Series, SortDir,
    Sorting, Value, dispatch,
};
use systemprompt_ui_sections::row::RowRef;

use super::history::Answer;
use super::parts::text;
use super::{FrameApp, seed_talk, talks};

const TABLE: &str = "art-revenue";
const CHART: &str = "art-revenue-chart";
const FORM: &str = "art-seats";
const LIST: &str = "art-checklist";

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

// Why: one artifact the agent made: the reference its message carries and
// the body the store holds under it.
struct Made {
    id: &'static str,
    title: &'static str,
    kind: ArtifactKind,
    version: u32,
    body: ArtifactBody,
}

fn column(key: &str, label: &str, numeric: bool) -> ArtifactColumn {
    ArtifactColumn {
        key: key.to_owned(),
        heading: label.to_owned(),
        numeric,
    }
}

fn table() -> Made {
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
    let columns = vec![
        column("market", "Market", false),
        column("region", "Region", false),
        column("revenue", "Revenue (USD k)", true),
        column("growth", "Growth (%)", true),
    ];
    Made {
        id: TABLE,
        title: "Revenue by market",
        kind: ArtifactKind::Table,
        version: 2,
        body: ArtifactBody::Table { columns, rows },
    }
}

fn chart() -> Made {
    let points = [
        ("Halden Logistics", 640.0),
        ("Castellan Freight", 520.0),
        ("Orbis Packaging", 410.0),
        ("Merrow Energy", 330.0),
    ]
    .iter()
    .map(|(label, value)| Point {
        label: (*label).to_owned(),
        value: *value,
    })
    .collect();
    Made {
        id: CHART,
        title: "Contract value by supplier",
        kind: ArtifactKind::Chart,
        version: 1,
        body: ArtifactBody::Chart {
            plot: Plot::Bar,
            x_label: Some("Supplier".to_owned()),
            y_label: Some("Annual value (k)".to_owned()),
            series: vec![Series {
                name: "2027".to_owned(),
                points,
            }],
        },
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

fn form() -> Made {
    let plans = vec!["Team".to_owned(), "Enterprise".to_owned()];
    Made {
        id: FORM,
        title: "Seat request",
        kind: ArtifactKind::Form,
        version: 1,
        body: ArtifactBody::Form {
            fields: vec![
                field("team", "Team name", FieldControl::Text, true),
                field("seats", "Seats", FieldControl::Number, true),
                field(
                    "plan",
                    "Plan",
                    FieldControl::Select { options: plans },
                    true,
                ),
                field("terms", "Accept the terms", FieldControl::Checkbox, true),
            ],
            submit_label: Some("Request seats".to_owned()),
        },
    }
}

fn list() -> Made {
    let item = |title: &str, done: bool| ArtifactListItem {
        title: title.to_owned(),
        note: None,
        done: Some(done),
    };
    Made {
        id: LIST,
        title: "Renewal checklist",
        kind: ArtifactKind::List,
        version: 3,
        body: ArtifactBody::List {
            items: vec![
                item("Confirm notice dates", true),
                item("Agree the negotiating position", false),
                item("Send the notice letters", false),
            ],
        },
    }
}

fn reference(made: &Made) -> PartBody {
    PartBody::Artifact {
        artifact_id: ArtifactId::new(made.id),
        kind: made.kind,
        title: made.title.to_owned(),
        version: made.version,
    }
}

// Why: the reply's parts are the references the engine stores; the bodies
// are what the host's read of the store put in the section, so both are
// seeded the way a session that was just opened would hold them.
fn session(made: &[Made]) -> FrameApp {
    let mut history = talks::convo();
    history.user(
        "Break the renewals down and give me something I can work with.",
        &[],
    );
    let mut parts = vec![text(
        "I made these from the contract register. Open any of them here.",
    )];
    parts.extend(made.iter().map(reference));
    history.reply(Answer::done(parts, 5_200));
    let mut app = seed_talk::open(&history);
    let held = &mut app.talk.transcript.artifacts;
    held.load = Load::Ready;
    for m in made {
        held.hold(
            RowRef(m.id.to_owned()),
            m.title.to_owned(),
            m.version,
            m.body.clone(),
        );
    }
    app
}

fn look(app: &mut FrameApp, id: &str, set: impl FnOnce(&mut ArtifactLook)) {
    if let Some(art) = app
        .talk
        .transcript
        .artifacts
        .items
        .get_mut(&RowRef(id.to_owned()))
    {
        set(&mut art.look);
    }
}

pub fn table_folded() -> FrameApp {
    session(&[table()])
}

pub fn table_sorted() -> FrameApp {
    let mut app = session(&[table()]);
    look(&mut app, TABLE, |look| {
        look.expanded = true;
        look.sort = Some(Sorting {
            column: "revenue".to_owned(),
            dir: SortDir::Descending,
        });
    });
    app
}

pub fn form_draft() -> FrameApp {
    let mut app = session(&[form()]);
    look(&mut app, FORM, |look| {
        look.expanded = true;
        look.draft = vec![
            ("team".to_owned(), Value::Text("Platform".to_owned())),
            ("seats".to_owned(), Value::Number(25.0)),
        ];
    });
    app
}

pub fn chart_folded() -> FrameApp {
    session(&[chart()])
}

// Why: the chat made four artifacts, so the header counts four and its list
// names each; the table is the last, as the transcript ends on it.
pub fn count_list() -> FrameApp {
    let mut app = session(&[chart(), list(), form(), table()]);
    app.talk.transcript.artifacts.list_open = true;
    app
}

// Why: the tour has no instance to carry a request out, so a press on the
// header's count moves the section and every request is let go.
struct Offline<'a>(&'a mut ArtifactState);

impl ArtifactPort for Offline<'_> {
    fn artifacts(&mut self) -> &mut ArtifactState {
        self.0
    }

    fn request(&mut self, _request: ArtifactRequest) {}
}

pub fn apply_artifact(app: &mut FrameApp, intent: ArtifactIntent) {
    dispatch(&mut Offline(&mut app.talk.transcript.artifacts), intent);
}
