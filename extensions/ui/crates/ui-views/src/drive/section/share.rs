//! The Share sheet: people found and added at a level, who holds access
//! with the way to remove them, the invites sent, and the public links.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::{RowKind, skeleton_list};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, el, row};
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::drive::model::Access;
use systemprompt_ui_sections::drive::sharing::{ShareState, Sharing};
use systemprompt_ui_sections::drive::{DriveIntent, DrivePort, DriveState};

use super::Cx;
use super::kit::{access_words, act, choice, failure, held, press, props};
use super::links::links;
use super::words::DriveWords as W;

// Why: the rows the sheet shows while the access is read.
const SHARE_ROWS: usize = 3;

fn people<P: DrivePort>(port: &mut P) -> &mut TextEdit {
    &mut port.drive().people
}

pub(super) fn heading(t: &Tokens, key: &str, words: &str, size: SizeClass) -> El {
    typography::item_title(t, size, words)
        .key(key.to_owned())
        .role("heading")
        .level(2)
}

// Why: one line of the sheet: who or what, a fact under it, and one action.
pub(super) fn line<P: DrivePort + 'static>(
    t: &Tokens,
    (key, title, fact): (&str, &str, &str),
    action: Option<(W, DriveIntent)>,
    (locale, busy): (Locale, bool),
    cx: Cx<P>,
) -> El {
    let (size, send) = cx;
    let s = &t.layout.space;
    let said = format!("{title}, {fact}");
    let mut out = row()
        .key(key.to_owned())
        .role("listitem")
        .label(said)
        .w_full()
        .gap(s.sm)
        .center_y()
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .child(typography::body(t, size, title).a11y_hidden())
                .child(typography::caption(t, size, fact).wrap().a11y_hidden()),
        );
    if let Some((words, intent)) = action {
        let button = props(
            (&format!("{key}-act"), words.text(locale), ButtonKind::Ghost),
            None,
            size,
        )
        .disabled(busy)
        .view(t, press(send, intent));
        out = out.child(held(t, size, button));
    }
    out
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
fn finder<P: DrivePort + 'static>(
    t: &Tokens,
    state: &DriveState,
    share: &ShareState,
    cx: Cx<P>,
) -> Vec<El> {
    let l = state.locale;
    let (size, send) = cx;
    let s = &t.layout.space;
    let field = TextFieldProps::new("drive-people-field", W::FindPeople.text(l))
        .placeholder(W::FindPeople.text(l))
        .labelless()
        .view_with(t, &state.people, people::<P>, |input| {
            input.on_submit(move |port: &mut P, _| send(port, DriveIntent::FindPeople))
        });
    let find = act(
        t,
        ("drive-people-find", W::Find.text(l), ButtonKind::Secondary),
        None,
        cx,
        DriveIntent::FindPeople,
    );
    let options = Access::GRANTABLE
        .iter()
        .map(|level| access_words(*level).text(l).to_owned())
        .collect();
    let held_level = Access::GRANTABLE.iter().position(|a| *a == share.level);
    let pick = move |port: &mut P, index: usize| {
        if let Some(level) = Access::GRANTABLE.get(index) {
            send(port, DriveIntent::SetLevel(*level));
        }
    };
    let level = choice(
        t,
        ("drive-share-level", W::Level.text(l)),
        (options, held_level),
        size,
        pick,
    );
    let mut out = vec![
        row()
            .key("drive-people-row")
            .w_full()
            .gap(s.xs)
            .center_y()
            .child(el().grow(1.0).shrink().min_w(s.none).child(field))
            .child(find),
        level,
    ];
    out.extend(share.found.iter().map(|person| {
        let fact = person.email.clone().unwrap_or_default();
        let held_level = person.access.map(|access| access_words(access).text(l));
        line(
            t,
            (
                &format!("drive-person-{}", person.id),
                &person.name,
                held_level.unwrap_or(&fact),
            ),
            Some((W::Add, DriveIntent::ShareWith(person.id.clone()))),
            (l, share.working),
            cx,
        )
    }));
    if let Some(email) = share.invitable(&state.people.text) {
        let invite = W::Invite.say(l, &[("email", email)]);
        out.push(act(
            t,
            ("drive-invite", &invite, ButtonKind::Secondary),
            None,
            cx,
            DriveIntent::InviteTyped,
        ));
    } else if share.found.is_empty() && !share.query.is_empty() {
        out.push(
            typography::meta(t, size, W::NobodyFound.text(l))
                .key("drive-nobody")
                .wrap(),
        );
    }
    out
}

fn held_access<P: DrivePort + 'static>(
    t: &Tokens,
    locale: Locale,
    (held_sharing, busy): (&Sharing, bool),
    cx: Cx<P>,
) -> Vec<El> {
    let l = locale;
    let (size, _) = cx;
    let mut out = vec![heading(t, "drive-people-heading", W::People.text(l), size)];
    out.push(line(
        t,
        ("drive-owner", &held_sharing.owner, W::Owner.text(l)),
        None,
        (l, busy),
        cx,
    ));
    out.extend(held_sharing.grants.iter().map(|grant| {
        let level = access_words(grant.level).text(l);
        let (fact, action) = grant.inherited_from.as_ref().map_or_else(
            || {
                (
                    level.to_owned(),
                    Some((W::Remove, DriveIntent::Revoke(grant.id.clone()))),
                )
            },
            |folder| {
                (
                    format!("{level} · {}", W::Inherited.say(l, &[("folder", folder)])),
                    None,
                )
            },
        );
        line(
            t,
            (&format!("drive-grant-{}", grant.id), &grant.name, &fact),
            action,
            (l, busy),
            cx,
        )
    }));
    if !held_sharing.invites.is_empty() {
        out.push(heading(
            t,
            "drive-invites-heading",
            W::Invites.text(l),
            size,
        ));
    }
    out.extend(held_sharing.invites.iter().map(|invite| {
        let state = if invite.claimed {
            W::InviteClaimed
        } else {
            W::InviteWaiting
        };
        let fact = format!("{} · {}", access_words(invite.level).text(l), state.text(l));
        let action =
            (!invite.claimed).then(|| (W::Revoke, DriveIntent::RevokeInvite(invite.id.clone())));
        line(
            t,
            (&format!("drive-invite-{}", invite.id), &invite.email, &fact),
            action,
            (l, busy),
            cx,
        )
    }));
    out
}

pub(super) fn body<P: DrivePort + 'static>(
    t: &Tokens,
    state: &DriveState,
    share: &ShareState,
    cx: Cx<P>,
) -> Vec<El> {
    let l = state.locale;
    let mut out = Vec::new();
    if let Some(problem) = share.failed {
        out.push(failure(
            t,
            ("drive-share-failed", W::ListFailed),
            (problem, l),
            cx,
            None,
        ));
    }
    let Some(held_sharing) = &share.held else {
        if share.failed.is_none() {
            out.push(skeleton_list(
                t,
                "drive-share-loading",
                W::ShareLoading.text(l),
                RowKind::Tall,
                SHARE_ROWS,
            ));
        }
        return out;
    };
    out.extend(finder(t, state, share, cx));
    out.extend(held_access(t, l, (held_sharing, share.working), cx));
    out.extend(links(t, state, share, cx));
    out
}
