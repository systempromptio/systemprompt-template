//! One session driven from the phone: its turns through the phone model's
//! groups, what blocks it, and the composer with stop at the foot.

use systemprompt_ui_components::composer::{Composer, ComposerActions, SendState};
use systemprompt_ui_components::theme::rune::{El, LiveRegion, Tx, col, row};
use systemprompt_ui_components::typography::{TextRole, role};

use super::super::Ctx;
use super::blocks::block;
use super::frame::{page, press, say, status, word};
use super::model::{RemoteTurn, RemoteTurnStatus};
use super::needs::{permission, question};
use super::sessions::{fault_notice, link_banner};
use super::words::PhoneRemoteWords as W;
use crate::state::remote::{PhoneRemoteHost, PhoneRemoteState};

fn mine(c: &Ctx<'_>, r: &PhoneRemoteState, key: String, text: &str) -> El {
    let sp = &c.t.layout.space;
    row()
        .key(key)
        .w_full()
        .justify_end()
        .label(say(r, W::You, &[("text", text)]))
        .child(
            col()
                .key("bubble")
                .px(sp.md)
                .py(sp.sm)
                .radius(c.t.kit.radius.xl)
                .fill(c.t.phone.user_bubble)
                .child(
                    role(c.t, c.size, TextRole::Body, text.to_owned())
                        .wrap()
                        .a11y_hidden(),
                ),
        )
}

fn turn<S: PhoneRemoteHost>(c: &Ctx<'_>, r: &PhoneRemoteState, turn: &RemoteTurn) -> El {
    let key = format!("turn-{}", turn.id);
    let mut el = col()
        .key(key.clone())
        .w_full()
        .gap(c.t.layout.space.sm)
        .busy(turn.status == RemoteTurnStatus::Running);
    if let Some(text) = &turn.user {
        el = el.child(mine(c, r, format!("{key}-user"), text));
    }
    el = el.children(
        turn.blocks
            .iter()
            .enumerate()
            .map(|(i, b)| block::<S>(c, r, format!("{key}-block-{i}"), b)),
    );
    match turn.status {
        RemoteTurnStatus::Interrupted => el.child(status(
            c,
            &format!("{key}-stopped"),
            word(r, W::Interrupted).to_owned(),
            false,
        )),
        RemoteTurnStatus::Error => el.child(status(
            c,
            &format!("{key}-failed"),
            word(r, W::TurnFailed).to_owned(),
            false,
        )),
        RemoteTurnStatus::Running | RemoteTurnStatus::Done => el,
    }
}

fn composer<S: PhoneRemoteHost>(c: &Ctx<'_>, r: &PhoneRemoteState) -> El {
    let running = r
        .session
        .as_ref()
        .is_some_and(super::model::RemoteSession::running);
    let state = if r.can_drive() {
        SendState::of(&r.draft.text, false, running, false)
    } else {
        SendState::Empty
    };
    Composer::new("remote-composer", word(r, W::Composer))
        .placeholder(word(r, W::ComposerPlaceholder))
        .state(state)
        .view(
            c.t,
            &r.draft,
            |s: &mut S| &mut s.remote().draft,
            ComposerActions {
                agent: |_: &mut S, _: &mut Tx| {},
                send: press::<S>(PhoneRemoteState::prompt),
                stop: press::<S>(PhoneRemoteState::stop),
            },
        )
}

pub(super) fn session<S: PhoneRemoteHost>(c: &Ctx<'_>, r: &PhoneRemoteState) -> El {
    let mut children: Vec<El> = link_banner::<S>(c, r).into_iter().collect();
    children.extend(fault_notice(c, r));
    let Some(open) = &r.session else {
        children.push(status(
            c,
            "session-opening",
            word(r, W::Opening).to_owned(),
            true,
        ));
        return page::<S>(c, r, ("remote-session", true), children, None);
    };
    if open.turns.is_empty() {
        children.push(status(
            c,
            "session-empty",
            word(r, W::Empty).to_owned(),
            false,
        ));
    }
    children.push(
        col()
            .key("remote-turns")
            .w_full()
            .gap(c.t.layout.space.md)
            .live_region(LiveRegion::Polite)
            .children(open.turns.iter().map(|t| turn::<S>(c, r, t))),
    );
    children.extend(open.permissions.iter().map(|p| permission::<S>(c, r, p)));
    children.extend(
        open.questions
            .iter()
            .filter(|q| q.pending)
            .take(1)
            .map(|q| question::<S>(c, r, q)),
    );
    page::<S>(
        c,
        r,
        ("remote-session", true),
        children,
        Some(composer::<S>(c, r)),
    )
}
