//! The share panel's public links, invitations, copies and the ways out
//! of it, each carried out on the live state.

use chrono::Utc;
use systemprompt_drive::client::{InviteRequest, PublicLinkRequest};
use systemprompt_harness::client::instances::PersonSession;
use systemprompt_identifiers::{DocumentId, DocumentInviteId, PublicLinkId};
use systemprompt_models::documents::access::AccessLevel;
use systemprompt_ui_screens::build::drive::web_link;
use systemprompt_ui_views::accounts::AccountsIntent;
use systemprompt_ui_views::drive::share::mail::invite_mail;
use systemprompt_ui_views::drive::share::rules::{
    INVITE_DAYS, LinkRule, link_draft, outside_email,
};
use systemprompt_ui_views::drive::share::{MadeInvite, PersonState, Revoking, ShareIntent};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::signin::SignInStage;

use super::super::super::accounts::InstancesEffect;
use super::super::super::destinations::governance;
use super::super::super::{Effect, Gate, LiveApp, accounts, intents};
use super::super::actions::DriveRequest;
use super::share::push;
use systemprompt_ui_views::components::mention_field::MentionState;

// Why: less than a day ahead counts as one; a date already past as none.
fn link_days(app: &LiveApp) -> i64 {
    let left = app.drive.ui.share.expiry.wall - Utc::now().naive_utc();
    if left.num_seconds() <= 0 {
        0
    } else {
        left.num_days().max(1)
    }
}

fn days(app: &LiveApp) -> Option<u32> {
    link_draft("", Some(link_days(app))).ok().map(|d| d.days)
}

// Why: the expiry picked keeps the instance's rule of 1 to 30 days; a
// date past or further out is said in place and Create stays shut.
pub(super) fn link_rule(app: &LiveApp) -> Option<LinkRule> {
    link_draft("", Some(link_days(app))).err()
}

pub(super) fn person_state(app: &LiveApp) -> PersonState {
    let Some(account) = app.accounts.active_account() else {
        return PersonState::Unavailable;
    };
    match app.instances.seen.person(&account.id) {
        PersonSession::Unavailable => PersonState::Unavailable,
        PersonSession::Ended => PersonState::Ended,
        PersonSession::On { .. } => PersonState::On,
        PersonSession::Renewing { .. } => PersonState::Renewing,
    }
}

// Why: the invitation just made, for this document; its link lives in
// the answer alone and goes when the person presses Done or reopens.
pub(super) fn made_invite(app: &LiveApp, id: &DocumentId) -> Option<MadeInvite> {
    let made = app.drive.actions.made_invite.as_ref()?;
    if &made.invite.document_id != id {
        return None;
    }
    let account = app.accounts.active_account()?;
    Some(MadeInvite {
        email: made.invite.email.clone(),
        url: format!("{}{}", account.url.trim_end_matches('/'), made.path),
    })
}

fn document_name(app: &LiveApp, id: &DocumentId) -> String {
    app.drive
        .actions
        .open
        .as_ref()
        .filter(|d| &d.document.id == id)
        .map(|d| d.document.name.clone())
        .or_else(|| {
            app.drive
                .open
                .as_ref()
                .filter(|o| &o.id == id)
                .map(|o| o.name.clone())
        })
        .unwrap_or_default()
}

fn outside(app: &mut LiveApp, id: &DocumentId, intent: &ShareIntent) {
    match intent {
        ShareIntent::InviteEmail => {
            let Some(email) = outside_email(&app.drive.ui.share.invite) else {
                return;
            };
            app.drive.ui.share.invite = MentionState::default();
            let request = InviteRequest {
                email,
                level: AccessLevel::View,
                days: Some(INVITE_DAYS),
            };
            push(
                app,
                DriveRequest::CreateInvite {
                    id: id.clone(),
                    request,
                },
            );
        },
        ShareIntent::MailInvite => {
            let name = document_name(app, id);
            let mail = made_invite(app, id).and_then(|m| invite_mail(app.locale, &name, &m));
            if let Some(url) = mail {
                app.push(Effect::Instances(InstancesEffect::OpenInstance(url)));
            }
        },
        ShareIntent::CopyInvite => {
            if let Some(made) = made_invite(app, id) {
                app.push(Effect::Copy(made.url));
            }
        },
        ShareIntent::HideInvite => app.drive.actions.made_invite = None,
        _ => {},
    }
}

fn copy(app: &mut LiveApp, path: Option<String>) {
    let (Some(path), Some(account)) = (path, app.accounts.active_account()) else {
        return;
    };
    let link = format!("{}{path}", account.url.trim_end_matches('/'));
    app.push(Effect::Copy(link));
}

fn sign_in(app: &mut LiveApp) {
    if app.accounts.active_account().is_some() {
        accounts::intent(app, AccountsIntent::RenewSession);
    } else {
        app.gate = Some(Gate::at(SignInStage::Instance {
            checking: false,
            problem: None,
        }));
    }
}

pub(super) fn links(app: &mut LiveApp, id: &DocumentId, intent: ShareIntent) {
    let ui = &mut app.drive.ui.share;
    match intent {
        ShareIntent::CreateLink => {
            if ui.refused.is_some() || link_rule(app).is_some() {
                return;
            }
            let ui = &mut app.drive.ui.share;
            ui.link_shown = true;
            ui.link_refused = None;
            let request = PublicLinkRequest {
                password: None,
                days: days(app),
            };
            push(
                app,
                DriveRequest::CreatePublicLink {
                    id: id.clone(),
                    request,
                },
            );
        },
        ShareIntent::CopyNewLink => {
            let path = app.drive.actions.made_link.as_ref().map(|m| m.path.clone());
            copy(app, path);
        },
        ShareIntent::HideNewLink => ui.link_shown = false,
        ShareIntent::AskRevokeLink(row) => {
            ui.revoking = PublicLinkId::try_new(row.0).ok().map(Revoking::Link);
        },
        ShareIntent::AskRevokeInvite(row) => {
            ui.revoking = DocumentInviteId::try_new(row.0).ok().map(Revoking::Invite);
        },
        ShareIntent::CancelRevoke => ui.revoking = None,
        ShareIntent::RevokeLink(row) => {
            ui.revoking = None;
            if let Ok(link) = PublicLinkId::try_new(row.0) {
                push(
                    app,
                    DriveRequest::RevokePublicLink {
                        id: id.clone(),
                        link,
                    },
                );
            }
        },
        ShareIntent::RevokeInvite(row) => {
            ui.revoking = None;
            if let Ok(invite) = DocumentInviteId::try_new(row.0) {
                push(
                    app,
                    DriveRequest::RevokeInvite {
                        id: id.clone(),
                        invite,
                    },
                );
            }
        },
        ShareIntent::CopyDocumentLink => {
            if let Some(account) = app.accounts.active_account() {
                let link = web_link(&account.url, Some(id));
                app.push(Effect::Copy(link));
            }
        },
        // Why: with an instance applied the sign-in opens the person's
        // session on it; the panel reads again once that session is held.
        ShareIntent::SignIn => sign_in(app),
        ShareIntent::OpenGovernance => {
            ui.open = false;
            intents::frame(app, FrameIntent::OpenDestination(governance::ID.to_owned()));
        },
        ShareIntent::InviteEmail
        | ShareIntent::MailInvite
        | ShareIntent::CopyInvite
        | ShareIntent::HideInvite => outside(app, id, &intent),
        // Why: `person` took every other intent.
        _ => {},
    }
}
