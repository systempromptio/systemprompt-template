//! The session list.
//!
//! The sessions a search keeps, grouped by day, each an avatar row with its
//! state as a mark the row also says in words. A press opens the session; a
//! held press (or a secondary one) opens its menu.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::feedback::Tone as Status;
use systemprompt_ui_components::grouped::{self, GroupedRow};
use systemprompt_ui_components::locale::{Catalogue, Locale, ago, ago_short};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Haptic, PointerPress, Tx};
use systemprompt_ui_components::typography::meta;
use systemprompt_ui_sections::conversation::model::{
    Day, SessionKind, SessionRow, SessionStanding,
};
use systemprompt_ui_sections::conversation::naming::Heading;
use systemprompt_ui_sections::conversation::{
    ConversationCapability, ConversationIntent as I, ConversationPort, ConversationState,
};

use super::Dispatch;
use super::strings::ConversationWords as W;

pub const SESSIONS_EMPTY_KEY: &str = "sessions-empty";
pub const ARCHIVED_KEY: &str = "sessions-archived";
pub const MORE_KEY: &str = "sessions-more";

/// How one row is drawn where it is listed.
#[derive(Debug, Clone, Copy)]
pub struct RowLook<'a> {
    pub prefix: &'a str,
    pub selected: bool,
    // Why: the one running mark that pulses, still under reduced motion.
    pub pulse: bool,
    // Why: the row's title is one end of the flight to the page it opens.
    pub flight: bool,
}

const fn day_words(day: Day) -> W {
    match day {
        Day::Today => W::Today,
        Day::Yesterday => W::Yesterday,
        Day::Earlier => W::Earlier,
    }
}

const fn day_key(day: Day) -> &'static str {
    match day {
        Day::Today => "day-today",
        Day::Yesterday => "day-yesterday",
        Day::Earlier => "day-earlier",
    }
}

// Why: the state a session's mark stands for, which its row also says in
// words, so the state is never the mark's colour alone.
const fn standing_words(standing: SessionStanding) -> Option<W> {
    match standing {
        SessionStanding::Running => Some(W::Running),
        SessionStanding::Waiting => Some(W::WaitingForYou),
        SessionStanding::Failed => Some(W::Failed),
        SessionStanding::Idle | SessionStanding::Done => None,
    }
}

fn mark(t: &Tokens, locale: Locale, standing: SessionStanding, pulse: bool) -> Option<El> {
    let words = standing_words(standing)?.text(locale);
    let (color, pulse) = match standing {
        SessionStanding::Waiting => (Status::Warning.colors(t).solid, false),
        SessionStanding::Failed => (Status::Danger.colors(t).solid, false),
        _ => (t.phone.signal, pulse),
    };
    Some(grouped::mark(t, "state", words, color, pulse))
}

fn spoken(locale: Locale, row: &SessionRow) -> String {
    let Heading { title, agent } = row.heading();
    let kind = match row.kind {
        SessionKind::Chat => W::ChatKind,
        SessionKind::Run => W::RunKind,
    };
    let when = ago(locale, row.updated);
    let updated = W::Updated.say(locale, &[("when", when.as_str())]);
    let state = standing_words(row.standing).map(|w| w.text(locale));
    [
        Some(title.as_str()),
        agent.as_deref(),
        state,
        Some(kind.text(locale)),
        Some(updated.as_str()),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(", ")
}

pub fn session_row<P: ConversationPort + 'static>(
    t: &Tokens,
    locale: Locale,
    row: &SessionRow,
    look: RowLook<'_>,
    send: Dispatch<P>,
) -> El {
    let Heading { title, agent } = row.heading();
    let state = standing_words(row.standing).map(|w| w.text(locale));
    let when = ago_short(locale, row.updated);
    // Why: whose it is, what it is doing and when it last moved, each only
    // where there is something to say.
    let subtitle = [agent.as_deref(), state, Some(when.as_str())]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ");
    let open = row.id.clone();
    let mut item = GroupedRow::new(format!("{}-{}", look.prefix, row.id), title.clone())
        .leading(Avatar::new(row.id.as_str(), title).build(t))
        .selected(look.selected)
        .label(spoken(locale, row))
        .on_press_tx(move |p: &mut P, tx: &mut Tx| {
            tx.haptic(Haptic::Selection);
            send(p, I::OpenSession(open.clone()));
        });
    item = item.subtitle(subtitle);
    if let Some(mark) = mark(t, locale, row.standing, look.pulse) {
        item = item.trailing(mark);
    }
    if look.flight {
        item = item.connected("row", row.id.as_str());
    }
    let built = item.build(t);
    if row.kind == SessionKind::Run {
        return built;
    }
    let menu = row.id.clone();
    built.on_secondary_press(move |p: &mut P, _: PointerPress, _: &mut Tx| {
        send(p, I::OpenMenu(menu.clone()));
    })
}

fn status(t: &Tokens, size: SizeClass, key: &'static str, words: String) -> El {
    let sp = &t.layout.space;
    meta(t, size, words.clone())
        .key(key)
        .role("status")
        .label(words)
        .color(t.phone.text_tertiary)
        .wrap()
        .px(sp.md)
        .py(sp.sm)
}

fn foot_row<P: ConversationPort + 'static>(
    t: &Tokens,
    key: &'static str,
    words: &str,
    send: Dispatch<P>,
    intent: I,
) -> El {
    GroupedRow::new(key, words)
        .title_ink(t.phone.text_secondary)
        .on_press(move |p: &mut P| send(p, intent.clone()))
        .build(t)
}

// Why: what the list's scroll area holds, top to bottom: a failed read's
// reason, each day's label over its rows, what an empty list says, the way
// to older rows and the way into (or out of) the archived view. `current`
// says which row is the page on top; `reduced` stills the running pulse.
pub fn session_list<P: ConversationPort + 'static>(
    t: &Tokens,
    state: &ConversationState,
    (size, send): (SizeClass, Dispatch<P>),
    current: impl Fn(&SessionRow) -> bool,
    reduced: bool,
) -> Vec<El> {
    let locale = state.locale;
    let sp = &t.layout.space;
    let list = &state.sessions;
    let mut out = Vec::new();
    if let Some(problem) = &list.read_failed {
        let why = problem.text(locale);
        let words = W::ListFailed.say(locale, &[("why", why.as_str())]);
        out.push(status(t, size, "sessions-failed", words));
    }
    let groups = list.grouped(&state.search.text);
    if groups.is_empty() && list.rows.is_some() {
        let none_listed = list.rows.as_ref().is_some_and(Vec::is_empty);
        let words = match (none_listed, list.archived) {
            (true, true) => W::NoArchived,
            (true, false) => W::NoSessions,
            (false, _) => W::NoMatches,
        };
        out.push(status(
            t,
            size,
            SESSIONS_EMPTY_KEY,
            words.text(locale).to_owned(),
        ));
    }
    let mut pulsed = false;
    for (day, rows) in groups {
        out.push(
            grouped::section_label(t, day_key(day), day_words(day).text(locale))
                .pt(sp.md)
                .pb(sp.xxs),
        );
        for row in rows {
            let pulse = row.standing == SessionStanding::Running && !pulsed;
            pulsed |= pulse;
            let look = RowLook {
                prefix: "session",
                selected: current(row),
                pulse: pulse && !reduced,
                flight: false,
            };
            out.push(session_row(t, locale, row, look, send));
        }
    }
    if list.more {
        let words = W::ShowMore.text(locale);
        out.push(foot_row(t, MORE_KEY, words, send, I::MoreSessions));
    }
    if state.can(ConversationCapability::Archive) {
        let (words, to) = if list.archived {
            (W::BackToChats, false)
        } else {
            (W::ShowArchived, true)
        };
        out.push(foot_row(
            t,
            ARCHIVED_KEY,
            words.text(locale),
            send,
            I::ShowArchived(to),
        ));
    }
    out
}
