//! The share panel's public links, invitations, copies and the ways out
//! of it, each carried out on the live state.

use chrono::Utc;
use systemprompt_drive::client::PublicLinkRequest;
use systemprompt_harness::client::screen::drive::web_link;
use systemprompt_identifiers::{DocumentId, DocumentInviteId, PublicLinkId};
use systemprompt_ui_views::accounts::AccountsIntent;
use systemprompt_ui_views::drive::share::{Revoking, ShareIntent};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::signin::SignInStage;

use super::super::super::destinations::governance;
use super::super::super::{Effect, Gate, LiveApp, accounts, intents};
use super::super::actions::DriveRequest;
use super::share::push;

fn days(app: &LiveApp) -> Option<u32> {
    let left = app.drive.ui.share.expiry.wall - Utc::now().naive_utc();
    u32::try_from(left.num_days()).ok().filter(|d| *d > 0)
}

fn copy(app: &mut LiveApp, path: Option<String>) {
    let (Some(path), Some(account)) = (path, app.accounts.active_account()) else {
        return;
    };
    let link = format!("{}{path}", account.url.trim_end_matches('/'));
    app.push(Effect::Copy(link));
}

pub(super) fn links(app: &mut LiveApp, id: &DocumentId, intent: ShareIntent) {
    let ui = &mut app.drive.ui.share;
    match intent {
        ShareIntent::CreateLink => {
            if ui.refused.is_some() {
                return;
            }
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
        ShareIntent::SignIn => {
            if app.accounts.active_account().is_some() {
                accounts::intent(app, AccountsIntent::RenewSession);
            } else {
                app.gate = Some(Gate::at(SignInStage::Instance {
                    checking: false,
                    problem: None,
                }));
            }
        },
        ShareIntent::OpenGovernance => {
            ui.open = false;
            intents::frame(app, FrameIntent::OpenDestination(governance::ID.to_owned()));
        },
        // Why: `person` took every other intent.
        _ => {},
    }
}
