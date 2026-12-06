//! The share panel built from the open document's grants, invitations and
//! public links, and each of its presses carried out as a client call.

use systemprompt_identifiers::{DocumentId, UserId};
use systemprompt_models::documents::access::AccessLevel;
use systemprompt_ui_views::components::mention_field::MentionState;
use systemprompt_ui_views::drive::share::{
    Grantee, LinkOpens, OwnerTransfer, PendingInvite, PublicLinkLine, ShareIntent, ShareLevel,
    ShareOffer, SharePanel,
};
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::{Effect, LiveApp};
use super::super::actions::{DriveAbility, DriveRequest};

fn level_of(raw: &str) -> ShareLevel {
    match raw {
        "comment" => ShareLevel::Comment,
        "edit" => ShareLevel::Edit,
        "share" => ShareLevel::Share,
        "own" | "owner" => ShareLevel::Owner,
        _ => ShareLevel::View,
    }
}

const fn access_of(level: AccessLevel) -> ShareLevel {
    match level {
        AccessLevel::View => ShareLevel::View,
        AccessLevel::Comment => ShareLevel::Comment,
        AccessLevel::Edit => ShareLevel::Edit,
        AccessLevel::Share => ShareLevel::Share,
        AccessLevel::Own => ShareLevel::Owner,
    }
}

pub(super) fn offer(app: &LiveApp, id: &DocumentId) -> ShareOffer {
    if app.accounts.active_account().is_none() {
        return ShareOffer::SignIn;
    }
    if app.drive.ui.share.refused.is_some() {
        return ShareOffer::Refused;
    }
    let abilities = app.drive.actions.abilities(id);
    if abilities.allows(DriveAbility::Share) {
        ShareOffer::Live
    } else {
        ShareOffer::Level(abilities.level.map_or(ShareLevel::View, access_of))
    }
}

fn people(app: &LiveApp) -> Vec<Grantee> {
    app.drive
        .actions
        .grants
        .iter()
        .filter(|g| g.subject_kind == "user")
        .filter_map(|g| {
            Some(Grantee {
                user: UserId::try_new(g.subject_value.clone()).ok()?,
                name: g
                    .display_name
                    .clone()
                    .unwrap_or_else(|| g.subject_value.clone()),
                email: None,
                level: level_of(&g.level),
                folder: g.inherited_from.as_ref().map(|f| f.name.clone()),
            })
        })
        .collect()
}

#[must_use]
pub(crate) fn panel(app: &LiveApp, id: &DocumentId, name: &str) -> SharePanel {
    let ui = &app.drive.ui.share;
    let actions = &app.drive.actions;
    let mut panel = SharePanel::new(id.clone(), name, app.locale);
    panel.open = ui.open && ui.document.as_ref() == Some(id);
    panel.mine = actions.abilities(id).level == Some(AccessLevel::Own);
    panel.owner = actions
        .open
        .as_ref()
        .filter(|d| &d.document.id == id)
        .map(|d| d.document.owner_user_id.to_string());
    panel.offer = offer(app, id);
    panel.refusal = ui.refused.map(|problem| problem.text(app.locale));
    panel.link_refused = ui.link_refused.map(|problem| problem.text(app.locale));
    panel.people = people(app);
    panel.invites = actions
        .invites
        .iter()
        .filter(|i| i.revoked_at.is_none())
        .map(|i| PendingInvite {
            id: i.id.clone(),
            email: i.email.clone(),
            level: access_of(i.level),
            expires: i.expires_at.clone(),
            claimed: i.claimed_at.is_some(),
        })
        .collect();
    panel.links = actions
        .links
        .iter()
        .filter(|l| l.revoked_at.is_none())
        .map(|l| PublicLinkLine {
            id: l.id.clone(),
            expires: l.expires_at.clone(),
            opened: (l.open_count > 0).then(|| LinkOpens {
                count: u32::try_from(l.open_count).unwrap_or(u32::MAX),
                last: l.last_opened_at.clone().unwrap_or_default(),
            }),
            password: l.has_password,
        })
        .collect();
    panel.links_offered = panel.live() || panel.offer == ShareOffer::Refused;
    panel.new_link = ui
        .link_shown
        .then(|| actions.made_link.as_ref().map(|m| m.path.clone()))
        .flatten();
    panel.roles.clone_from(&ui.roles);
    panel.revoking.clone_from(&ui.revoking);
    panel.transfer.clone_from(&ui.transfer);
    panel.person = super::share_links::person_state(app);
    panel.made_invite = super::share_links::made_invite(app, id);
    panel.link_rule = super::share_links::link_rule(app);
    panel
}

pub(super) fn push(app: &mut LiveApp, request: DriveRequest) {
    app.push(Effect::DriveAction(request));
}

// Why: the panel opened on a document reads who has it, its invitations
// and its links afresh.
pub(crate) fn open_on(app: &mut LiveApp, row: &RowRef) {
    let Ok(id) = DocumentId::try_new(row.0.clone()) else {
        return;
    };
    let ui = &mut app.drive.ui.share;
    ui.document = Some(id.clone());
    ui.open = true;
    ui.link_shown = false;
    ui.refused = None;
    ui.link_refused = None;
    ui.searched.clear();
    app.drive.actions.made_invite = None;
    push(app, DriveRequest::Grants(id.clone()));
    push(app, DriveRequest::Invites(id.clone()));
    push(app, DriveRequest::PublicLinks(id));
}

// Why: a panel the instance refused reads again as the person once their
// session is held.
pub(crate) fn person_held(app: &mut LiveApp) {
    let ui = &app.drive.ui.share;
    if !ui.open || ui.refused.is_none() {
        return;
    }
    if let Some(id) = ui.document.clone() {
        open_on(app, &RowRef(id.as_str().to_owned()));
    }
}

fn invite(app: &mut LiveApp, id: &DocumentId) {
    let typed = std::mem::take(&mut app.drive.ui.share.invite);
    let users: Vec<String> = typed
        .edit
        .pills()
        .map(|(_, user)| user.to_owned())
        .collect();
    for user in users.into_iter().filter_map(|u| UserId::try_new(u).ok()) {
        push(
            app,
            DriveRequest::Share {
                id: id.clone(),
                user,
                level: ShareLevel::View.key().to_owned(),
            },
        );
    }
    app.drive.ui.share.invite = MentionState::default();
}

fn grant_of(app: &LiveApp, user: &str) -> Option<String> {
    app.drive
        .actions
        .grants
        .iter()
        .find(|g| g.subject_kind == "user" && g.subject_value == user)
        .map(|g| g.grant_id.clone())
}

fn person(app: &mut LiveApp, id: &DocumentId, intent: ShareIntent) {
    match intent {
        ShareIntent::OpenRoles(row) => app.drive.ui.share.roles = UserId::try_new(row.0).ok(),
        ShareIntent::SetRole { row, level } => {
            app.drive.ui.share.roles = None;
            if let Ok(user) = UserId::try_new(row.0) {
                let level = level.key().to_owned();
                push(
                    app,
                    DriveRequest::Share {
                        id: id.clone(),
                        user,
                        level,
                    },
                );
            }
        },
        ShareIntent::Remove(row) => {
            if let Some(grant) = grant_of(app, &row.0) {
                push(
                    app,
                    DriveRequest::Revoke {
                        id: id.clone(),
                        grant,
                    },
                );
            }
        },
        ShareIntent::AskTransfer(row) => {
            let name = people(app)
                .into_iter()
                .find(|p| p.user.as_str() == row.0)
                .map(|p| p.name)
                .unwrap_or_default();
            app.drive.ui.share.transfer = UserId::try_new(row.0)
                .ok()
                .map(|to| OwnerTransfer { to, name });
        },
        ShareIntent::ConfirmTransfer => {
            let to = app.drive.ui.share.transfer.take().map(|t| t.to);
            if let Some(request) = to.and_then(|to| app.drive.actions.transfer(id, to)) {
                push(app, request);
            }
        },
        ShareIntent::CancelTransfer => app.drive.ui.share.transfer = None,
        other => super::share_links::links(app, id, other),
    }
}

pub(crate) fn share(app: &mut LiveApp, intent: ShareIntent) {
    tracing::debug!(surface = "drive-share", intent = ?std::mem::discriminant(&intent), "a press reaches the host");
    let Some(id) = app.drive.ui.share.document.clone() else {
        return;
    };
    match intent {
        ShareIntent::Open => open_on(app, &RowRef(id.to_string())),
        ShareIntent::Close => app.drive.ui.share.open = false,
        ShareIntent::Invite => invite(app, &id),
        other => person(app, &id, other),
    }
}
