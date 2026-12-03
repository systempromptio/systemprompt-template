//! One paired desktop's sessions, under the state of the channel to it:
//! connecting, reconnecting, offline, or gone away.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::locale::{Elapsed, ago};
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::theme::rune::El;

use super::super::Ctx;
use super::frame::{button, desktop_name, not_ready, page, press, say, status, word};
use super::model::{RemoteSessionRow, RemoteStatus};
use super::words::PhoneRemoteWords as W;
use crate::state::remote::{PhoneRemoteHost, PhoneRemoteState, RemoteLink};

pub(super) fn status_words(r: &PhoneRemoteState, status: RemoteStatus) -> (&'static str, Tone) {
    match status {
        RemoteStatus::Working => (word(r, W::Working), Tone::Info),
        RemoteStatus::NeedsYou => (word(r, W::NeedsYou), Tone::Warning),
        RemoteStatus::Done => (word(r, W::Done), Tone::Neutral),
        RemoteStatus::Error => (word(r, W::Error), Tone::Danger),
    }
}

// Why: the channel's state above whatever the desktop last said; None while
// it is connected.
pub(super) fn link_banner<S: PhoneRemoteHost>(c: &Ctx<'_>, r: &PhoneRemoteState) -> Option<El> {
    let name = desktop_name(r).unwrap_or_default();
    let notice = |key: &str, message: String| {
        InlineNotice::new(key.to_owned(), message)
            .size_class(c.size)
            .action(word(r, W::Retry), press::<S>(PhoneRemoteState::reload))
            .build(c.t)
            .live_region(systemprompt_ui_components::theme::rune::LiveRegion::Polite)
    };
    match r.link {
        RemoteLink::Connected => None,
        RemoteLink::Connecting => Some(status(
            c,
            "link-connecting",
            say(r, W::Connecting, &[("name", &name)]),
            true,
        )),
        RemoteLink::Reconnecting { attempt } => {
            let attempt = attempt.to_string();
            Some(status(
                c,
                "link-reconnecting",
                say(
                    r,
                    W::Reconnecting,
                    &[("name", &name), ("attempt", &attempt)],
                ),
                true,
            ))
        },
        RemoteLink::Offline => Some(notice(
            "link-offline",
            say(r, W::LinkOffline, &[("name", &name)]),
        )),
        RemoteLink::Gone => Some(
            Callout::new(
                "link-gone",
                CalloutTone::Danger,
                word(r, W::NotOnline),
                say(r, W::Gone, &[("name", &name)]),
            )
            .size_class(c.size)
            .action(word(r, W::Retry), press::<S>(PhoneRemoteState::reload))
            .build(c.t),
        ),
    }
}

fn session_row<S: PhoneRemoteHost>(
    c: &Ctx<'_>,
    r: &PhoneRemoteState,
    row: &RemoteSessionRow,
) -> El {
    let (state, tone) = status_words(r, row.status);
    let seconds = u64::try_from((r.now - row.updated).num_seconds()).unwrap_or(0);
    let when = ago(r.locale, Elapsed::from_seconds(seconds));
    let mut subtitle = say(r, W::Updated, &[("project", &row.project), ("time", &when)]);
    if row.background > 0 {
        let count = row.background.to_string();
        subtitle = format!(
            "{subtitle}, {}",
            say(r, W::Background, &[("count", &count)])
        );
    }
    let id = row.id.clone();
    GroupedRow::new(format!("session-{}", row.id), row.title.clone())
        .subtitle(subtitle.clone())
        .meta(state)
        .leading(StatusDot::new(format!("session-dot-{}", row.id), tone, state).build(c.t))
        .label(format!("{}, {state}, {subtitle}", row.title))
        .chevron()
        .on_press(press::<S>(move |r| r.open_session(id.clone())))
        .build(c.t)
}

pub(super) fn sessions<S: PhoneRemoteHost>(c: &Ctx<'_>, r: &PhoneRemoteState) -> El {
    let mut children: Vec<El> = link_banner::<S>(c, r).into_iter().collect();
    if r.link == RemoteLink::Gone {
        children.push(button::<S>(
            c,
            ("link-gone-back".to_owned(), word(r, W::Back)),
            ButtonKind::Secondary,
            PhoneRemoteState::back,
        ));
    }
    if let Some(state) = not_ready::<S>(c, r, "sessions", &r.sessions_load) {
        children.push(state);
    } else if r.sessions.is_empty() {
        children.push(status(
            c,
            "sessions-empty",
            word(r, W::NoSessions).to_owned(),
            false,
        ));
    } else {
        children.push(grouped::section_label(
            c.t,
            "sessions-heading",
            word(r, W::Sessions),
        ));
        children.push(
            GroupedCard::new("sessions", grouped::inset(c.t, None))
                .rows(r.sessions.iter().map(|row| session_row::<S>(c, r, row)))
                .build(c.t),
        );
    }
    page::<S>(c, r, ("remote-sessions", true), children, None)
}
