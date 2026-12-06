//! The Brain the pictures draw: kinds, topics, facts, an overview and one
//! fact's body and fields.

use crate::brain::{
    BrainOverview, FactBody, FactFieldKind, FactRow, FactState, FieldInput, FieldsForm, FilterChip,
    KindField, KindHealth, KindInfo, TimelineLine, TopicInfo,
};
use crate::drive::When;
use crate::transcript::RowRef;
use systemprompt_screens::brain::Load;

const MIN: i64 = 60_000;

const NOW: i64 = 9 * 60 + 54;
const DAY: i64 = 24 * 60;

fn when(ago: i64) -> When {
    let at = NOW - ago / MIN;
    let day = 3 + at.div_euclid(DAY);
    let minute = at.rem_euclid(DAY);
    When {
        ago_ms: ago,
        absolute: format!("{day} Dec 2026, {:02}:{:02}", minute / 60, minute % 60),
    }
}

fn r(id: &str) -> RowRef {
    RowRef(id.to_owned())
}

fn field(name: &str, label: &str, kind: FactFieldKind, required: bool) -> KindField {
    KindField {
        name: name.to_owned(),
        label: label.to_owned(),
        kind,
        required,
        fixed: kind == FactFieldKind::Entity,
    }
}

#[must_use]
pub fn kinds() -> Vec<KindInfo> {
    let k = |id: &str, name: &str, subject: &str, fields| KindInfo {
        id: id.to_owned(),
        name: name.to_owned(),
        description: format!("A {} the team holds about a {subject}", name.to_lowercase()),
        subject: subject.to_owned(),
        fields,
    };
    vec![
        k(
            "decision",
            "Decision",
            "client",
            vec![
                field("client", "Client", FactFieldKind::Entity, true),
                field("summary", "Summary", FactFieldKind::Text, true),
                field("decided_on", "Decided on", FactFieldKind::Date, false),
            ],
        ),
        k(
            "preference",
            "Preference",
            "person",
            vec![
                field("person", "Person", FactFieldKind::Entity, true),
                field("preference", "Preference", FactFieldKind::Text, true),
                field("strong", "Strong", FactFieldKind::Bool, false),
            ],
        ),
        k(
            "price_point",
            "Price point",
            "client",
            vec![
                field("client", "Client", FactFieldKind::Entity, true),
                field("amount", "Amount", FactFieldKind::Number, true),
            ],
        ),
    ]
}

#[must_use]
pub fn topics() -> Vec<TopicInfo> {
    [
        ("billing", "Billing"),
        ("renewals", "Renewals"),
        ("writing", "Writing"),
    ]
    .iter()
    .map(|(id, name)| TopicInfo {
        id: (*id).to_owned(),
        name: (*name).to_owned(),
        description: String::new(),
    })
    .collect()
}

fn fact(
    (id, statement): (&str, &str),
    (kind, name): (&str, &str),
    subject: &str,
    (state, ago): (FactState, i64),
    topics: &[&str],
) -> FactRow {
    FactRow {
        id: r(id),
        statement: statement.to_owned(),
        kind: kind.to_owned(),
        kind_name: name.to_owned(),
        subject: subject.to_owned(),
        source: "the renewal call".to_owned(),
        status: state,
        pinned: id == "f1",
        when: when(ago),
        topics: topics.iter().map(|t| (*t).to_owned()).collect(),
        source_key: None,
        can_confirm: state != FactState::Confirmed,
        can_remove: true,
        can_govern: true,
        review: None,
    }
}

#[must_use]
pub fn facts() -> Vec<FactRow> {
    let d = ("decision", "Decision");
    let p = ("preference", "Preference");
    let c = ("price_point", "Price point");
    vec![
        fact(
            (
                "f1",
                "Acme renews on the enterprise tier each March, with the price fixed for the first year",
            ),
            d,
            "client:acme",
            (FactState::Confirmed, 2 * 60 * MIN),
            &["renewals"],
        ),
        fact(
            (
                "f2",
                "Zenith moved its billing contact to the finance inbox in October",
            ),
            d,
            "client:zenith",
            (FactState::Proposed, 26 * 60 * MIN),
            &["billing"],
        ),
        fact(
            (
                "f3",
                "Invoices go to the finance inbox, never to the account owner",
            ),
            p,
            "person:dana",
            (FactState::Confirmed, 3 * 24 * 60 * MIN),
            &["billing"],
        ),
        fact(
            (
                "f4",
                "Release notes are written in plain English with no marketing phrasing",
            ),
            p,
            "person:ada",
            (FactState::Candidate, 8 * 24 * 60 * MIN),
            &["writing"],
        ),
        fact(
            ("f5", "Acme pays 48,000 a year on the enterprise tier"),
            c,
            "client:acme",
            (FactState::Disputed, 40 * MIN),
            &["billing"],
        ),
        fact(
            ("f6", "Northwind asked for net 60 payment terms"),
            d,
            "client:northwind",
            (FactState::Stale, 45 * 24 * 60 * MIN),
            &["billing"],
        ),
    ]
}

#[must_use]
pub fn filters(on: Option<FactState>) -> Vec<FilterChip> {
    FactState::ALL
        .iter()
        .map(|s| FilterChip {
            id: r(s.key()),
            label: s.key().to_owned(),
            on: on == Some(*s),
        })
        .collect()
}

#[must_use]
pub fn overview() -> BrainOverview {
    let k = |kind: &str, name: &str, facts, recalled, cited, corrected, due| KindHealth {
        kind: kind.to_owned(),
        name: name.to_owned(),
        facts,
        recalled,
        cited,
        corrected,
        review_due: due,
        disputes: 0,
    };
    BrainOverview {
        live: 1_284,
        recalled: 3_912,
        recalls: 640,
        awaiting: 7,
        disputed: 2,
        kinds: vec![
            k(
                "decision",
                "Decision",
                812,
                2_904,
                Some(0.42),
                Some(0.03),
                4,
            ),
            k("preference", "Preference", 391, 1_008, Some(0.18), None, 1),
            k("price_point", "Price point", 81, 0, None, None, 2),
        ],
    }
}

#[must_use]
pub fn body() -> FactBody {
    FactBody {
        statement: "Acme renews on the enterprise tier each March, with the price fixed for the first year.".to_owned(),
        source: "The renewal call on 12 November, confirmed by Dana Whitfield".to_owned(),
        entered: None,
        when: when(2 * 60 * MIN),
        fields: vec![
            ("Kind".to_owned(), "Decision".to_owned()),
            ("Subject".to_owned(), "client:acme".to_owned()),
            ("Summary".to_owned(), "Renews each March on the enterprise tier".to_owned()),
        ],
        timeline: vec![
            TimelineLine { id: r("t2"), change: "Confirmed".to_owned(), by: "Dana Whitfield".to_owned(), when: when(2 * 60 * MIN) },
            TimelineLine { id: r("t1"), change: "Created".to_owned(), by: "Agent".to_owned(), when: when(26 * 60 * MIN) },
        ],
    }
}

#[must_use]
pub fn editing() -> FieldsForm {
    let kinds = kinds();
    let texts = [
        "acme",
        "Renews each March on the enterprise tier",
        "2026-03-01",
    ];
    FieldsForm {
        fields: kinds[0]
            .fields
            .iter()
            .zip(texts)
            .map(|(f, t)| FieldInput::of(f, t))
            .collect(),
        ..FieldsForm::default()
    }
}

#[must_use]
pub const fn ready<T>(value: T) -> Load<T> {
    Load::Ready(value)
}
