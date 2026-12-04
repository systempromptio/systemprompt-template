//! The live tour's destination states over a reading made by hand: each
//! reaches the state it names (the Drive empty, as a tree and with a
//! document open; a proposal waiting and accepted; a denial read and a
//! decision open; the pane empty; a replayed `drive_create` opening its
//! document), a destination the instance does not admit stops its state,
//! and every state keeps the native rules in the brand's cells.

use systemprompt_device::view::AccountStatus;
use systemprompt_harness::client::screen::destinations::DestinationsModel;
use systemprompt_harness::client::screen::governance::Ruling;
use systemprompt_ui_desktop::live::destinations::notice_rows::{Lead, lead};
use systemprompt_ui_desktop::live::destinations::{governance, unread_count};
use systemprompt_ui_desktop::live::effect::Listed;
use systemprompt_ui_desktop::live::{LiveApp, Page, work};
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::drive::DriveRead;
use systemprompt_ui_views::frame::work::{DestinationView, WorkSubject};
use systemprompt_ui_views::transcript::RowRef;

use super::states::{DOCUMENT, PROPOSAL, SCENES};
use super::tests::{account, model, row};
use super::{Observed, hold_scenes};

const ADMITTED: [&str; 4] = ["notifications", "brain", "governance", "drive"];

fn reading(enabled: &[&str]) -> Observed {
    Observed {
        accounts: account(AccountStatus::SignedIn),
        default_instance: Some("https://systemprompt.io".to_owned()),
        project: "/work/acme/project".into(),
        sync: None,
        enabled: Some(enabled.iter().map(|id| (*id).to_owned()).collect()),
        offer: DestinationsModel::unstated(),
        listed: Listed {
            roots: vec![row(1), row(2)],
            children: Vec::new(),
        },
        models: vec![model()],
        session: row(1),
    }
}

fn scene(name: &str) -> LiveApp {
    let found = SCENES
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("no {name} scene"));
    (found.build)(&reading(&ADMITTED)).unwrap_or_else(|cause| panic!("{name}: {cause}"))
}

fn shows_document(app: &LiveApp) -> bool {
    matches!(app.work.pane.current(), Some(WorkSubject::Document { id, .. }) if id == DOCUMENT)
}

#[test]
fn every_destination_state_is_registered() {
    for name in [
        "drive empty",
        "drive tree",
        "drive document",
        "brain proposals",
        "brain accepted",
        "governance denial",
        "governance decision",
        "pane empty",
        "drive_create replayed",
        "inbox unread",
        "inbox read",
        "inbox empty",
        "drive chat",
        "brain chat",
        "governance chat",
        "inbox chat",
        "brain graph",
        "drive document drawer",
        "drive document chat",
        "governance denied only",
    ] {
        assert!(SCENES.iter().any(|s| s.name == name), "{name}");
    }
}

#[test]
fn the_drive_reads_empty_then_as_a_tree_then_with_a_document_open() {
    let empty = scene("drive empty");
    assert_eq!(empty.drive.page.read, DriveRead::Ready);
    assert_eq!(empty.drive.page.entries.len(), 0);
    let tree = scene("drive tree");
    assert_eq!(tree.drive.page.read, DriveRead::Ready);
    assert_ne!(tree.drive.page.entries.len(), 0);
    let open = scene("drive document");
    assert!(work::centre::document(&open).is_some_and(|d| d.id.as_str() == DOCUMENT));
    assert!(open.work.pane.is_empty(), "the document is the centre's");
    assert!(
        open.drive
            .open
            .as_ref()
            .is_some_and(|o| o.id.as_str() == DOCUMENT),
        "the Drive holds it as its open document"
    );
}

#[test]
fn the_brain_holds_the_proposal_then_draws_it_accepted() {
    let waiting = scene("brain proposals");
    assert!(waiting.brain.decided.is_none());
    assert_eq!(waiting.brain.inbox.open().count(), 1);
    let accepted = scene("brain accepted");
    assert_eq!(accepted.brain.decided, Some(RowRef(PROPOSAL.to_owned())));
}

#[test]
fn governance_reads_a_denial_and_opens_one_decision() {
    let read = scene("governance denial");
    let decisions = read
        .governance
        .read
        .as_ref()
        .map(|r| r.decisions.clone())
        .unwrap_or_default();
    assert_eq!(decisions.len(), 2);
    assert!(
        decisions
            .iter()
            .any(|d| matches!(d.ruling, Ruling::Deny { .. }))
    );
    let open = scene("governance decision");
    assert!(matches!(
        open.work.pane.current(),
        Some(WorkSubject::Decision { .. })
    ));
}

#[test]
fn the_pane_opens_empty_and_a_replayed_create_opens_its_document() {
    let empty = scene("pane empty");
    assert!(empty.work.side.open);
    assert!(empty.work.pane.current().is_none());
    assert!(shows_document(&scene("drive_create replayed")));
}

#[test]
fn a_destination_the_instance_does_not_admit_stops_its_state() {
    let refused = reading(&[]);
    for found in SCENES.iter().filter(|s| s.name != "pane empty") {
        assert!((found.build)(&refused).is_err(), "{}", found.name);
    }
}

#[test]
fn every_destination_state_keeps_the_native_rules() {
    let broken = hold_scenes(&reading(&ADMITTED), Embedded::Systemprompt, SCENES);
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}

#[test]
fn the_inbox_reads_unread_then_read_then_empty() {
    let unread = scene("inbox unread");
    assert_eq!(unread.notifications.unread(), 2);
    assert_eq!(unread_count(&unread), 2);
    assert_eq!(
        unread.notices.inbox.as_ref().map(|i| i.items().len()),
        Some(2)
    );
    let read = scene("inbox read");
    assert_eq!(unread_count(&read), 0);
    assert_eq!(
        read.notices.inbox.as_ref().map(|i| i.items().len()),
        Some(2)
    );
    let empty = scene("inbox empty");
    assert_eq!(unread_count(&empty), 0);
    assert!(
        empty
            .notices
            .inbox
            .as_ref()
            .is_some_and(|i| i.items().is_empty())
    );
}

// Why: an approval notice about a decision governance holds opens that
// decision, read from the same state the governance scene reaches.
#[test]
fn an_approval_notice_about_a_held_decision_leads_to_it() {
    let app = scene("governance denial");
    let model = app.governance.model(
        governance::admission(&app),
        governance::line(&app),
        chrono::Utc::now(),
    );
    let id = model
        .decisions
        .first()
        .map_or_else(|| panic!("a decision was read"), |d| d.id.0.clone());
    let notice: systemprompt_harness::members::notifications::Notification =
        serde_json::from_value(serde_json::json!({
            "id": "00000000-0000-4000-8000-000000000009",
            "recipient": "8b1d6f0e-2c4a-4f7e-9a51-3d2e6c7b9f10",
            "kind": "document.comment.mentioned",
            "stream": null,
            "actor": "2f6e8d4a-91b3-4c5e-8f07-6a1d3b9e2c45",
            "actor_is_agent": false,
            "via_agent": null,
            "subjects": [{ "kind": "approval", "id": id }],
            "attention": "silent",
            "attention_reason": "sender",
            "action": {
                "prompt": "p",
                "open_url": null,
                "kind": "document.comment.mentioned",
                "actor": "2f6e8d4a-91b3-4c5e-8f07-6a1d3b9e2c45"
            },
            "title": "A call was denied",
            "body": "p",
            "coalesce_count": 1,
            "first_event_at": "2026-01-01T00:00:00Z",
            "last_event_at": "2026-01-01T00:00:00Z",
            "created_at": "2026-01-01T00:00:00Z",
            "read_at": null,
            "escalated_from": null,
            "escalation_note": null,
            "held_until": null,
            "delivery_state": "delivered",
        }))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(lead(&app, &notice), Lead::Decision(id));
}

#[test]
fn the_switch_puts_the_conversation_in_the_centre_and_the_section_beside_it() {
    for (name, view) in [
        ("drive chat", DestinationView::Drive),
        ("brain chat", DestinationView::Brain),
        ("governance chat", DestinationView::Governance),
        ("inbox chat", DestinationView::Inbox),
    ] {
        let app = scene(name);
        assert_eq!(app.page, Page::Session, "{name}");
        assert_eq!(
            app.work.pane.current(),
            Some(&WorkSubject::Destination(view)),
            "{name}"
        );
        assert_eq!(app.work.pane.bound(), app.work.pane.current(), "{name}");
    }
}

#[test]
fn the_drive_s_document_holds_the_centre_with_its_drawer_beside_it() {
    let drawer = scene("drive document drawer");
    assert_eq!(drawer.page, Page::Section(DestinationView::Drive));
    assert!(matches!(
        drawer.work.pane.current(),
        Some(WorkSubject::DocumentSide { id, .. }) if id == DOCUMENT
    ));
    assert!(shows_document(&scene("drive document chat")));
}
