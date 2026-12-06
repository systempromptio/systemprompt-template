//! The fixture content the working pane shows:
//!
//! a Drive with one folder and two documents, the launch plan's preview with
//! two proposed changes waiting on it, one artifact of each kind, and the open
//! session's details.
//!
//! Plain data in the ui-views models, so a seed builds its state without a
//! store.

use systemprompt_artifact_wire::{Column, ListItem};
use systemprompt_harness::client::screen::governance::{Ago, SyncLine};
use systemprompt_identifiers::DocumentProposalId;
use systemprompt_ui_views::artifact::{
    ArtifactBody, ArtifactView, Cell, ChartKind, FieldKind, FormField, Point, Series,
};
use systemprompt_ui_views::drive::{
    DriveEntry, DrivePage, DrivePreview, DriveRead, EntryKind, EntrySync, PreviewBody,
    PreviewThreads, ProposalCard, ProposalLine, ProposalLineKind, ProposalState, When,
};
use systemprompt_ui_views::frame::DetailFacts;
use systemprompt_ui_views::transcript::RowRef;

pub const DOCUMENT: &str = "doc-launch";
pub const DOCUMENT_TITLE: &str = "Launch plan.md";
pub const TABLE: &str = "art-revenue";
pub const CHART: &str = "art-revenue-chart";
pub const LIST: &str = "art-checklist";
pub const TEXT: &str = "art-summary";
pub const FORM: &str = "art-seats";

const MIN: i64 = 60_000;
const PLAN: &str = "# Launch plan\n\n## Scope\n\nThe enterprise tier opens to the first ten customers on the signed delivery queue.\n\n## Launch\n\nShips in Q3.\n\n## Owners\n\n- Dana Whitfield, product\n- Sam Okafor, engineering";

fn when(ago: i64, absolute: &str) -> When {
    When {
        ago_ms: ago,
        absolute: absolute.to_owned(),
    }
}

fn entry(id: &str, name: &str, kind: EntryKind, depth: u32, ago: i64) -> DriveEntry {
    DriveEntry {
        id: RowRef(id.to_owned()),
        name: name.to_owned(),
        kind,
        depth,
        has_children: kind.is_folder(),
        expanded: kind.is_folder(),
        access: None,
        modified: when(ago, "1 December 2026, 09:40"),
        sync: EntrySync::Synced,
    }
}

// Why: the documents first, so the first row a walk or a reader meets is
// the launch plan the proposals are on.
#[must_use]
pub fn drive() -> DrivePage {
    DrivePage {
        read: DriveRead::Ready,
        entries: vec![
            entry(DOCUMENT, DOCUMENT_TITLE, EntryKind::Markdown, 0, 40 * MIN),
            entry(
                "doc-pricing",
                "Pricing notes.md",
                EntryKind::Markdown,
                0,
                3 * 60 * MIN,
            ),
            entry(
                "contracts",
                "Contracts",
                EntryKind::Folder,
                0,
                2 * 24 * 60 * MIN,
            ),
            entry(
                "doc-msa",
                "Master services agreement.md",
                EntryKind::Markdown,
                1,
                9 * 24 * 60 * MIN,
            ),
        ],
        version: 1,
        ..DrivePage::default()
    }
}

#[must_use]
pub fn preview() -> DrivePreview {
    DrivePreview {
        locale: systemprompt_ui_views::components::locale::Locale::En,
        id: RowRef(DOCUMENT.to_owned()),
        name: DOCUMENT_TITLE.to_owned(),
        kind: EntryKind::Markdown,
        body: PreviewBody::Markdown {
            source: PLAN.to_owned(),
            truncated: false,
        },
        facts: vec![
            ("Owner".to_owned(), "Dana Whitfield".to_owned()),
            ("Your access".to_owned(), "Can edit".to_owned()),
        ],
        revisions: Vec::new(),
        threads: PreviewThreads::default(),
    }
}

fn line(kind: ProposalLineKind, text: &str) -> ProposalLine {
    ProposalLine {
        kind,
        text: text.to_owned(),
    }
}

// Why: two open proposals, so Accept all shows over them.
#[must_use]
pub fn proposals() -> Vec<ProposalCard> {
    vec![
        ProposalCard {
            id: DocumentProposalId::new("prop-summary"),
            author: "Planner".to_owned(),
            agent: true,
            message: Some("Add a one-line summary at the top".to_owned()),
            opened: "2 minutes ago".to_owned(),
            state: ProposalState::Open,
            lines: vec![
                line(ProposalLineKind::Context, "# Launch plan"),
                line(
                    ProposalLineKind::Insert,
                    "The enterprise tier opens to ten customers on 14 August.",
                ),
            ],
        },
        ProposalCard {
            id: DocumentProposalId::new("prop-date"),
            author: "Planner".to_owned(),
            agent: true,
            message: Some("Tighten the launch date".to_owned()),
            opened: "1 minute ago".to_owned(),
            state: ProposalState::Open,
            lines: vec![
                line(ProposalLineKind::Context, "## Launch"),
                line(ProposalLineKind::Delete, "Ships in Q3."),
                line(ProposalLineKind::Insert, "Ships on 14 August."),
            ],
        },
    ]
}

fn column(key: &str, label: &str, numeric: bool) -> Column {
    Column {
        key: key.to_owned(),
        label: label.to_owned(),
        numeric,
    }
}

const REGIONS: [(&str, f64); 3] = [("North", 1_240.0), ("South", 875.5), ("West", 1_032.0)];

fn view(id: &str, title: &str, version: u32, body: ArtifactBody) -> ArtifactView {
    ArtifactView {
        locale: systemprompt_ui_views::components::locale::Locale::En,
        id: id.to_owned(),
        title: title.to_owned(),
        version,
        body,
    }
}

fn table() -> ArtifactView {
    let rows = REGIONS
        .iter()
        .map(|(region, revenue)| vec![Cell::Text((*region).to_owned()), Cell::Number(*revenue)])
        .collect();
    let columns = vec![
        column("region", "Region", false),
        column("revenue", "Revenue (k)", true),
    ];
    view(
        TABLE,
        "Revenue by region",
        1,
        ArtifactBody::Table { columns, rows },
    )
}

fn chart() -> ArtifactView {
    let points = REGIONS
        .iter()
        .map(|(region, revenue)| Point {
            label: (*region).to_owned(),
            value: *revenue,
        })
        .collect();
    let body = ArtifactBody::Chart {
        kind: ChartKind::Bar,
        x_label: Some("Region".to_owned()),
        y_label: Some("Revenue (k)".to_owned()),
        series: vec![Series {
            name: "Q3".to_owned(),
            points,
        }],
    };
    view(CHART, "Revenue by region", 2, body)
}

fn item(title: &str, detail: Option<&str>, done: bool) -> ListItem {
    ListItem {
        title: title.to_owned(),
        detail: detail.map(str::to_owned),
        done: Some(done),
    }
}

fn list() -> ArtifactView {
    let items = vec![
        item(
            "Sign the order form",
            Some("Legal has the final copy"),
            true,
        ),
        item("Provision the tenant", None, true),
        item(
            "Run the upgrade ladder",
            Some("Every rung from 0.61.0"),
            false,
        ),
        item("Send the welcome note", None, false),
    ];
    view(LIST, "Launch checklist", 1, ArtifactBody::List { items })
}

fn text() -> ArtifactView {
    let markdown = "## Summary\n\nThe enterprise tier opens to **ten customers** on 14 August. Revenue for the quarter stands at 3.1 million, led by the North region.\n\n- Pricing is final.\n- The upgrade ladder runs green.".to_owned();
    view(TEXT, "Launch summary", 3, ArtifactBody::Text { markdown })
}

fn field(key: &str, label: &str, kind: FieldKind, required: bool) -> FormField {
    FormField {
        key: key.to_owned(),
        label: label.to_owned(),
        kind,
        required,
        placeholder: None,
    }
}

fn form() -> ArtifactView {
    let plans = vec!["Team".to_owned(), "Enterprise".to_owned()];
    let body = ArtifactBody::Form {
        fields: vec![
            field("team", "Team name", FieldKind::Text, true),
            field("seats", "Seats", FieldKind::Number, true),
            field("plan", "Plan", FieldKind::Select { options: plans }, true),
            field("notes", "Notes", FieldKind::Multiline, false),
            field("terms", "Accept the terms", FieldKind::Checkbox, true),
        ],
        submit_label: Some("Request seats".to_owned()),
    };
    view(FORM, "Seat request", 1, body)
}

#[must_use]
pub fn artifacts() -> Vec<ArtifactView> {
    vec![table(), chart(), list(), text(), form()]
}

#[must_use]
pub fn details(project: Option<String>) -> DetailFacts {
    DetailFacts {
        locale: systemprompt_ui_views::components::locale::Locale::En,
        project,
        model: Some("Sonnet 4.5".to_owned()),
        mode: Some("Build".to_owned()),
        tokens: Some(48_210),
        cost_microdollars: Some(412_000),
        todos: Vec::new(),
        governance: SyncLine::Synced {
            ago: Ago::Minutes(5),
        },
        record: None,
    }
}
