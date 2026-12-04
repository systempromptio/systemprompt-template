//! The share panel when the instance refuses this session its share reads:
//! the panel says so with the reason, the invite and Create link are shut,
//! no people search is sent and a refused link is told in place; while
//! sharing is allowed, typing in the invite field reads the people.

use systemprompt_harness::client::screen::drive::DriveFailure;
use systemprompt_models::documents::client::DrivePerson;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::drive::share::{ShareIntent, ShareOffer};

use super::super::destinations::drive::DriveProblem;
use super::super::drive::actions::{DriveAnswer, DriveRequest};
use super::super::drive::ui::{follow_share, part_keys, share_intent, share_panel};
use super::super::{Effect, Event, LiveApp};
use super::drive_join::{DOC, browsing, open_document};

const REFUSED: DriveProblem = DriveProblem::Failed(DriveFailure::Forbidden);
const USER: &str = "3e4f5a6b-7c8d-4e9f-8a1b-2c3d4e5f6a7b";

fn requests(app: &mut LiveApp) -> Vec<DriveRequest> {
    app.take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::DriveAction(request) => Some(request),
            _ => None,
        })
        .collect()
}

fn doc(app: &LiveApp) -> systemprompt_identifiers::DocumentId {
    app.drive
        .open
        .as_ref()
        .map_or_else(|| panic!("open"), |o| o.id.clone())
}

fn shared() -> LiveApp {
    let mut app = browsing("markdown", "text/markdown");
    open_document(&mut app, DOC);
    share_intent(&mut app, ShareIntent::Open);
    let _asked = requests(&mut app);
    app
}

fn typed(app: &mut LiveApp, text: &str) -> Vec<DriveRequest> {
    app.drive.ui.share.invite.edit = TextEdit::new(text);
    follow_share(app);
    requests(app)
}

fn searched(asked: &[DriveRequest]) -> Vec<String> {
    asked
        .iter()
        .filter_map(|r| match r {
            DriveRequest::FindPeople { query, .. } => Some(query.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_refused_share_read_shuts_the_panel_with_the_reason_and_sends_no_search() {
    let mut app = shared();
    let id = doc(&app);
    app.on(Event::DriveAction(DriveAnswer::Grants {
        id: id.clone(),
        result: Err(REFUSED),
    }));
    let panel = share_panel(&app, &id, "Plan.md");
    assert_eq!(panel.offer, ShareOffer::Refused);
    assert!(!panel.live());
    assert!(panel.links_offered, "Create link is drawn, shut");
    let reason = panel.reason();
    assert!(
        reason.starts_with("Sharing is not available from this session: "),
        "{reason}"
    );
    assert!(
        panel
            .refusal
            .as_deref()
            .is_some_and(|r| reason.ends_with(r))
    );
    assert_eq!(searched(&typed(&mut app, "@Gra")).len(), 0);
    share_intent(&mut app, ShareIntent::CreateLink);
    assert!(requests(&mut app).is_empty(), "a shut panel makes no link");
}

#[test]
fn a_refused_link_is_told_in_place() {
    let mut app = shared();
    let id = doc(&app);
    share_intent(&mut app, ShareIntent::CreateLink);
    assert!(
        requests(&mut app)
            .iter()
            .any(|r| matches!(r, DriveRequest::CreatePublicLink { .. }))
    );
    app.on(Event::DriveAction(DriveAnswer::LinkMade {
        id: id.clone(),
        result: Err(REFUSED),
    }));
    let panel = share_panel(&app, &id, "Plan.md");
    assert!(panel.link_refused.is_some());
    assert_eq!(panel.new_link, None);
    share_intent(&mut app, ShareIntent::CreateLink);
    assert!(share_panel(&app, &id, "Plan.md").link_refused.is_none());
}

#[test]
fn typing_two_characters_in_the_invite_reads_the_people_and_offers_them() {
    let mut app = shared();
    assert_eq!(
        share_panel(&app, &doc(&app), "Plan.md").offer,
        ShareOffer::Live
    );
    assert!(searched(&typed(&mut app, "@G")).is_empty(), "one character");
    assert_eq!(searched(&typed(&mut app, "@Gr")), ["Gr"]);
    assert!(searched(&typed(&mut app, "@Gr")).is_empty(), "asked once");
    assert_eq!(searched(&typed(&mut app, "Gra")), ["Gra"]);
    let grace: DrivePerson = serde_json::from_value(serde_json::json!({
        "user_id": USER, "name": "Grace"
    }))
    .unwrap_or_else(|e| panic!("{e}"));
    app.on(Event::DriveAction(DriveAnswer::PeopleFound {
        query: "Gra".to_owned(),
        result: Ok(vec![grace]),
    }));
    assert!(part_keys(&app).contains(&"share-invite-option-0".to_owned()));
}
