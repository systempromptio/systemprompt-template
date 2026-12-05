//! Brain switched on with the example facts and kinds listed, and one fact
//! open in the working pane over them.

use serde_json::{Value, json};
use systemprompt_device_members::brain::{BrainFeed, BrainStatus};
use systemprompt_ui_desktop::live::destinations::brain::{self, BrainEffect, BrainEvent};
use systemprompt_ui_desktop::live::{Effect, Event, LiveApp, work};
use systemprompt_ui_views::brain::fixtures::data;
use systemprompt_ui_views::brain::{BrainIntent, FactFieldKind, FactRow, KindInfo};
use systemprompt_ui_views::frame::work::DestinationView;
use systemprompt_ui_views::transcript::RowRef;

use super::super::states::decode;
use super::super::{Observed, SceneError, settled, signed_in};

pub(super) const WHEN: &str = "2026-11-20T09:30:00Z";
const OWNER: &str = "2f6e8d4a-91b3-4c5e-8f07-6a1d3b9e2c45";

pub(super) const OPEN: usize = 0;

pub(super) fn fact_id(n: usize) -> String {
    format!("m_00000000-0000-4000-9000-{n:012x}")
}

pub(super) fn fixture_index(id: &str) -> usize {
    data::facts()
        .iter()
        .position(|f| f.id.0 == id)
        .unwrap_or_default()
}

pub(super) fn statement(n: usize) -> String {
    data::facts()
        .get(n)
        .map(|f| f.statement.clone())
        .unwrap_or_default()
}

const fn field_type(kind: FactFieldKind) -> &'static str {
    match kind {
        FactFieldKind::Text => "text",
        FactFieldKind::Entity => "entity",
        FactFieldKind::Date => "date",
        FactFieldKind::Number => "number",
        FactFieldKind::Bool => "bool",
        FactFieldKind::Choice => "enum",
    }
}

// JSON: a scene fixture is the instance's wire payload.
fn kind(info: &KindInfo) -> Value {
    let fields: Vec<Value> = info
        .fields
        .iter()
        .map(|f| json!({ "name": f.name, "type": field_type(f.kind), "required": f.required }))
        .collect();
    json!({
        "kind": info.id,
        "subject": info.subject,
        "description": info.name,
        "fields": fields,
        "topics": [],
        "review_after_days": null
    })
}

// JSON: a scene fixture is the instance's wire payload.
pub(super) fn kinds() -> Value {
    Value::Array(data::kinds().iter().map(kind).collect())
}

// JSON: a scene fixture is the instance's wire payload.
pub(super) fn fact(n: usize, row: &FactRow) -> Value {
    let (subject_kind, subject_id) = row
        .subject
        .split_once(':')
        .unwrap_or(("topic", row.subject.as_str()));
    json!({
        "id": fact_id(n),
        "kind": row.kind,
        "subject": { "kind": subject_kind, "id": subject_id },
        "scope": { "level": "org" },
        "statement": row.statement,
        "fields": {},
        "source": { "type": "entered_by", "user_id": OWNER },
        "topics": row.topics,
        "status": row.status.key(),
        "confirmed_by": null,
        "confirmed_at": null,
        "importance_base": 0.5,
        "observed_at": WHEN,
        "valid_from": null,
        "valid_to": null,
        "review_after": null,
        "retention_until": null,
        "legal_hold": false,
        "identity_hash": format!("identity-{n}"),
        "statement_hash": format!("statement-{n}"),
        "revision": 1,
        "pinned": row.pinned,
        "owner_user_id": null,
        "created_at": WHEN,
        "updated_at": WHEN,
        "can_govern": row.can_govern
    })
}

pub(super) fn switched_on(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = signed_in(o)?;
    if !brain::admitted(&app) {
        return Err(SceneError::NotAdmitted(brain::ID));
    }
    let feed = BrainFeed {
        status: BrainStatus::Enabled,
        ..BrainFeed::default()
    };
    app.on(Event::Brain(BrainEvent::Feed(feed)));
    work::open_destination(&mut app, DestinationView::Brain);
    Ok(app)
}

// Why: the listing answers only the read it began, so the facts are given
// under the generation of the read the page's opening asked for.
pub(super) fn listed(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = switched_on(o)?;
    brain::read(&mut app);
    let generation = app
        .take_effects()
        .into_iter()
        .rev()
        .find_map(|effect| match effect {
            Effect::Brain(BrainEffect::Facts { generation, .. }) => Some(generation),
            _ => None,
        })
        .ok_or(SceneError::Unmet("the Brain asked for no facts"))?;
    app.on(Event::Brain(BrainEvent::Kinds(Ok(decode(kinds())?))));
    let facts: Vec<Value> = data::facts()
        .iter()
        .enumerate()
        .map(|(n, f)| fact(n, f))
        .collect();
    let page = decode(json!({ "facts": facts, "next": null }))?;
    app.on(Event::Brain(BrainEvent::Facts {
        generation,
        result: Ok(page),
    }));
    Ok(app)
}

pub(super) fn brain_facts(o: &Observed) -> Result<LiveApp, SceneError> {
    listed(o).map(settled)
}

pub(super) fn opened(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = listed(o)?;
    let at = RowRef(fact_id(OPEN));
    brain::show_fact(&mut app, &at);
    brain::intent(&mut app, BrainIntent::OpenFact(at));
    let id = app
        .brain
        .listing
        .selected
        .clone()
        .ok_or(SceneError::Unmet("the fact did not open"))?;
    let rows = data::facts();
    let row = rows.get(OPEN).ok_or(SceneError::Unmet("no fact to open"))?;
    let mut body = fact(OPEN, row);
    body["statement"] = json!(data::body().statement);
    let body = decode(body)?;
    app.on(Event::Brain(BrainEvent::Fact {
        id,
        fact: Box::new(Ok(body)),
        timeline: Ok(Vec::new()),
    }));
    if app.brain.detail.is_none() {
        return Err(SceneError::Unmet("the fact is not in the working pane"));
    }
    Ok(app)
}

pub(super) fn brain_fact(o: &Observed) -> Result<LiveApp, SceneError> {
    opened(o).map(settled)
}
