//! One session's row, as the drawer and home both list it: the avatar, the
//! title over the agent, and its state as a mark the row also says in words.
//! A press is felt as a selection tick and opens the session.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::feedback::Tone as Status;
use systemprompt_ui_components::grouped::{self, GroupedRow};
use systemprompt_ui_components::theme::rune::{El, Haptic, Tx};

use super::Ctx;
use crate::clock::absolute;
use crate::model::{SessionRow, Tone};
use crate::route::Screen;
use crate::state::PhoneState;

// Why: the state a session's mark stands for, which its row also says in
// words, so the state is never the mark's colour alone.
const fn state_words(tone: Tone) -> Option<&'static str> {
    match tone {
        Tone::Active => Some("Running"),
        Tone::Waiting => Some("Waiting for you"),
        Tone::Bad => Some("Failed"),
        Tone::Neutral | Tone::Good => None,
    }
}

pub(super) fn session_mark(c: &Ctx<'_>, tone: Tone, pulse: bool) -> Option<El> {
    let t = c.t;
    let words = state_words(tone)?;
    let (color, pulse) = match tone {
        Tone::Waiting => (Status::Warning.colors(t).solid, false),
        Tone::Bad => (Status::Danger.colors(t).solid, false),
        _ => (t.phone.signal, pulse && !c.reduced),
    };
    Some(grouped::mark(t, "state", words, color, pulse))
}

#[must_use]
pub(super) fn is_current(s: &PhoneState, row: &SessionRow) -> bool {
    match s.routes.top() {
        Screen::Run(id) => row.run && *id == row.id,
        Screen::Chat => {
            let shown = s.chat.session.as_ref().or(s.chat.context.as_ref());
            !row.run && shown == Some(&row.id)
        },
        _ => false,
    }
}

// Why: a session's row before it is built, so home can make its title one
// end of the flight to the page it opens.
pub(super) fn session_row(
    c: &Ctx<'_>,
    s: &PhoneState,
    prefix: &str,
    row: SessionRow,
    pulse: bool,
) -> GroupedRow {
    let (title, agent) = row.heading();
    let words = match agent {
        Some(agent) => format!(
            "{title}, {agent}, {}, updated {}",
            row.mode,
            absolute(row.updated_at)
        ),
        None => format!(
            "{title}, {}, updated {}",
            row.mode,
            absolute(row.updated_at)
        ),
    };
    let mut item = GroupedRow::new(format!("{prefix}-{}", row.id), title)
        .leading(Avatar::new(row.id.as_str(), title).build(c.t))
        .selected(is_current(s, &row))
        .label(words);
    let subtitle = match (state_words(row.tone), agent) {
        (Some(state), Some(agent)) => Some(format!("{state} · {agent}")),
        (Some(state), None) => Some(state.to_owned()),
        (None, agent) => agent.map(str::to_owned),
    };
    if let Some(subtitle) = subtitle {
        item = item.subtitle(subtitle);
    }
    if let Some(mark) = session_mark(c, row.tone, pulse) {
        item = item.trailing(mark);
    }
    item.on_press_tx(move |s: &mut PhoneState, tx: &mut Tx| {
        tx.haptic(Haptic::Selection);
        s.open_session(&row);
    })
}
