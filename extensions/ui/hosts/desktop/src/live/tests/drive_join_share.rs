//! The share panel joined to the window: opening it reads the grants,
//! invitations and links, a level set or a person removed is written and
//! the grants read again, and a public link is made, copied and revoked on
//! the second press.

use systemprompt_identifiers::PublicLinkId;
use systemprompt_models::documents::client::{DriveGrant, DriveInviteMade};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::drive::share::{Revoking, ShareIntent, ShareLevel, ShareOffer};
use systemprompt_ui_views::transcript::RowRef;

use super::super::accounts::InstancesEffect;
use super::super::drive::actions::{DriveAnswer, DriveRequest};
use super::super::drive::ui::{share_intent, share_panel};
use super::super::{Effect, Event, LiveApp};
use super::drive_join::{DOC, browsing, open_document};

const USER: &str = "3e4f5a6b-7c8d-4e9f-8a1b-2c3d4e5f6a7b";
const LINK: &str = "4f5a6b7c-8d9e-4fa0-9b1c-3d4e5f6a7b8c";

fn requests(app: &mut LiveApp) -> Vec<DriveRequest> {
    app.take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::DriveAction(request) => Some(request),
            _ => None,
        })
        .collect()
}

fn grant() -> DriveGrant {
    serde_json::from_value(serde_json::json!({
        "grant_id": "g-1", "subject_kind": "user", "subject_value": USER,
        "display_name": "Grace", "level": "edit",
        "granted_by": "me", "granted_at": "2026-01-01T00:00:00Z"
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn shared() -> LiveApp {
    let mut app = browsing("markdown", "text/markdown");
    open_document(&mut app, DOC);
    share_intent(&mut app, ShareIntent::Open);
    let asked = requests(&mut app);
    assert!(asked.iter().any(|r| matches!(r, DriveRequest::Grants(_))));
    assert!(asked.iter().any(|r| matches!(r, DriveRequest::Invites(_))));
    assert!(
        asked
            .iter()
            .any(|r| matches!(r, DriveRequest::PublicLinks(_)))
    );
    app
}

fn doc(app: &LiveApp) -> systemprompt_identifiers::DocumentId {
    app.drive
        .open
        .as_ref()
        .map_or_else(|| panic!("open"), |o| o.id.clone())
}

#[test]
fn the_panel_lists_who_has_access_and_a_level_change_reads_the_grants_again() {
    let mut app = shared();
    let id = doc(&app);
    app.on(Event::DriveAction(DriveAnswer::Grants {
        id: id.clone(),
        result: Ok(vec![grant()]),
    }));
    assert!(matches!(
        requests(&mut app).pop(),
        Some(DriveRequest::People { .. })
    ));
    let panel = share_panel(&app, &id, "Plan.md");
    assert!(panel.open);
    assert_eq!(panel.offer, ShareOffer::Live);
    assert_eq!(panel.people.len(), 1);
    assert_eq!(panel.people[0].level, ShareLevel::Edit);
    share_intent(
        &mut app,
        ShareIntent::SetRole {
            row: RowRef(USER.to_owned()),
            level: ShareLevel::Comment,
        },
    );
    assert!(matches!(
        requests(&mut app).pop(),
        Some(DriveRequest::Share { level, .. }) if level == "comment"
    ));
    app.on(Event::DriveAction(DriveAnswer::Shared {
        id: id.clone(),
        result: Ok(()),
    }));
    assert!(matches!(
        requests(&mut app).pop(),
        Some(DriveRequest::Grants(_))
    ));
    share_intent(&mut app, ShareIntent::Remove(RowRef(USER.to_owned())));
    assert!(matches!(
        requests(&mut app).pop(),
        Some(DriveRequest::Revoke { grant, .. }) if grant == "g-1"
    ));
    app.on(Event::DriveAction(DriveAnswer::Revoked {
        id,
        grant: "g-1".to_owned(),
        result: Ok(()),
    }));
    assert_eq!(app.drive.actions.grants.len(), 0);
}

#[test]
fn a_public_link_is_made_and_revoked_on_the_second_press() {
    let mut app = shared();
    share_intent(&mut app, ShareIntent::CreateLink);
    assert!(matches!(
        requests(&mut app).pop(),
        Some(DriveRequest::CreatePublicLink { .. })
    ));
    let row = RowRef(LINK.to_owned());
    share_intent(&mut app, ShareIntent::AskRevokeLink(row.clone()));
    let link = PublicLinkId::try_new(LINK.to_owned()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(app.drive.ui.share.revoking, Some(Revoking::Link(link)));
    assert_eq!(requests(&mut app).len(), 0);
    share_intent(&mut app, ShareIntent::RevokeLink(row));
    assert!(matches!(
        requests(&mut app).pop(),
        Some(DriveRequest::RevokePublicLink { .. })
    ));
    assert!(app.drive.ui.share.revoking.is_none());
    share_intent(&mut app, ShareIntent::Close);
    assert!(!share_panel(&app, &doc(&app), "Plan.md").open);
}

fn invite_made(id: &systemprompt_identifiers::DocumentId) -> DriveInviteMade {
    serde_json::from_value(serde_json::json!({
        "invite": {
            "id": "5a6b7c8d-9e0f-4a1b-8c2d-4e5f6a7b8c9d", "document_id": id.as_str(),
            "email": "guest@outside.org", "level": "view", "invited_by": USER,
            "created_at": "2026-12-05T00:00:00Z", "expires_at": "2027-01-04T00:00:00Z"
        },
        "token": "tok", "path": "/s/tok"
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn an_outside_address_is_invited_for_thirty_days_and_send_by_mail_opens_the_mailto() {
    let mut app = shared();
    let id = doc(&app);
    app.drive.ui.share.invite.edit = TextEdit::new("Guest@Outside.org");
    share_intent(&mut app, ShareIntent::InviteEmail);
    assert!(matches!(
        requests(&mut app).pop(),
        Some(DriveRequest::CreateInvite { request, .. })
            if request.email == "guest@outside.org" && request.days == Some(30)
    ));
    app.on(Event::DriveAction(DriveAnswer::InviteMade {
        id: id.clone(),
        result: Ok(Box::new(invite_made(&id))),
    }));
    let made = share_panel(&app, &id, "Plan.md").made_invite;
    assert!(made.is_some_and(|m| m.url.ends_with("/s/tok")));
    drop(app.take_effects());
    share_intent(&mut app, ShareIntent::MailInvite);
    let opened = app.take_effects().into_iter().any(|e| {
        matches!(e, Effect::Instances(InstancesEffect::OpenInstance(url))
            if url.starts_with("mailto:guest@outside.org?subject=Plan.md%2C%20shared%20with%20you&body=")
                && url.contains("%2Fs%2Ftok"))
    });
    assert!(opened, "Send by mail opens the mailto through the system");
    share_intent(&mut app, ShareIntent::HideInvite);
    assert!(share_panel(&app, &id, "Plan.md").made_invite.is_none());
}
