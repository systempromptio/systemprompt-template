//! Brain switched on with a dozen facts listed, with one fact open over
//! them, and with its queue of proposals waiting.

use serde_json::{Value, json};
use systemprompt_harness::members::brain::{BrainFeed, BrainStatus};
use systemprompt_ui_desktop::live::destinations::brain::{self, BrainEffect, BrainEvent};
use systemprompt_ui_desktop::live::{Effect, Event, LiveApp, work};
use systemprompt_ui_views::frame::work::DestinationView;
use systemprompt_ui_views::transcript::RowRef;

use super::super::states::decode;
use super::super::{Observed, SceneError, settled, signed_in};

pub(super) const WHEN: &str = "2026-11-20T09:30:00Z";
const OWNER: &str = "2f6e8d4a-91b3-4c5e-8f07-6a1d3b9e2c45";

pub(super) const FACTS: [(&str, &str, &str); 12] = [
    ("decision", "launch", "The launch moved to Thursday"),
    ("owner", "billing", "Sam owns the billing service"),
    ("preference", "copy", "Product copy never says platform"),
    (
        "decision",
        "warehouse",
        "The nightly export to the data warehouse runs at 01:00 UTC and must finish before the European operations team starts at 07:00",
    ),
    (
        "fact",
        "release",
        "Release notes go out on the first Monday",
    ),
    (
        "owner",
        "security",
        "Ada reviews every change to the permission rules",
    ),
    ("fact", "q3", "Q3"),
    (
        "decision",
        "pricing",
        "The pricing page leads with the self-hosted plan",
    ),
    (
        "preference",
        "tests",
        "Flaky tests are quarantined, never deleted",
    ),
    (
        "fact",
        "rotterdam",
        "Customer interviews in Rotterdam are on the 14th",
    ),
    ("owner", "onboarding", "Priya owns the onboarding checklist"),
    ("fact", "retro", "Retros happen every second Friday"),
];

const PROPOSALS: [&str; 4] = [
    "Record that the launch moved to Thursday",
    "Retire the fact that the export runs at 02:00",
    "Merge two facts about who owns billing into one fact naming Sam as the owner of the service and its queue",
    "Pin the copy rule",
];

pub(super) fn fact_id(n: usize) -> String {
    format!("m_00000000-0000-4000-9000-{n:012x}")
}

pub(super) fn fact(n: usize, (kind, subject, statement): (&str, &str, &str)) -> Value {
    json!({
        "id": fact_id(n),
        "kind": kind,
        "subject": { "kind": "topic", "id": subject },
        "scope": { "level": "org" },
        "statement": statement,
        "fields": {},
        "source": { "type": "entered_by", "user_id": OWNER },
        "topics": [],
        "status": if n % 5 == 3 { "proposed" } else { "confirmed" },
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
        "pinned": n == 2,
        "owner_user_id": null,
        "created_at": WHEN,
        "updated_at": WHEN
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
    let facts: Vec<Value> = FACTS.iter().enumerate().map(|(n, f)| fact(n, *f)).collect();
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

pub(super) fn brain_fact(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = listed(o)?;
    let at = RowRef(fact_id(3));
    brain::show_fact(&mut app, &at);
    let id = app
        .brain
        .listing
        .selected
        .clone()
        .ok_or(SceneError::Unmet("the fact did not open"))?;
    let body = decode(fact(3, FACTS[3]))?;
    app.on(Event::Brain(BrainEvent::Fact {
        id,
        fact: Box::new(Ok(body)),
        timeline: Ok(Vec::new()),
    }));
    Ok(settled(app))
}

pub(super) fn brain_proposals(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = switched_on(o)?;
    let queued = PROPOSALS
        .iter()
        .enumerate()
        .map(|(n, summary)| {
            decode(json!({
                "id": format!("0b6f2d4e-1a3c-4e5f-8a7b-{n:012x}"),
                "analysis": "coverage",
                "kind": "fact_actions",
                "status": "open",
                "summary": summary,
                "body": {},
                "created_at": WHEN,
                "decided_by": null,
                "decided_at": null
            }))
        })
        .collect::<Result<Vec<_>, _>>()?;
    app.on(Event::Brain(BrainEvent::Proposals(Ok(queued))));
    Ok(settled(app))
}
