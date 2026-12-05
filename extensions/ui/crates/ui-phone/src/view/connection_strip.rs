//! The one connection strip, in the warning tone while it retries and the
//! danger tone while offline, and the connection a screen shows.

use systemprompt_ui_components::layout::hairline;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::CONNECTION_STRIP_KEY;
use systemprompt_ui_components::theme::rune::{El, row};
use systemprompt_ui_components::typography::{TextRole, role};

use super::Ctx;
use super::words::ShellWords as W;
use crate::clock::relative;
use crate::model::Connection;
use crate::route::Screen;
use crate::state::PhoneState;

pub(super) fn strip(c: &Ctx<'_>, connection: &Connection) -> Option<El> {
    let k = &c.t.kit.c;
    let (message, tone) = match connection {
        Connection::Online => return None,
        Connection::Reconnecting { attempt } => {
            let attempt = attempt.to_string();
            (
                W::ReconnectingTry.say(c.locale, &[("attempt", &attempt)]),
                k.warning,
            )
        },
        Connection::Offline => (W::OfflineWaits.text(c.locale).to_owned(), k.danger),
        Connection::Stale { since, why } => (
            W::ShownFrom.say(
                c.locale,
                &[("when", &relative(c.now, *since)), ("why", why)],
            ),
            k.warning,
        ),
    };
    let sp = &c.t.layout.space;
    Some(
        row()
            .key(CONNECTION_STRIP_KEY)
            .role("status")
            .label(message.clone())
            .w_full()
            .px(sp.md)
            .py(sp.xs)
            .center_y()
            .fill(tone.bg)
            .border_sides([sp.none, sp.none, hairline(c.t), sp.none], tone.border)
            .child(
                role(c.t, c.size, TextRole::BodyStrong, message)
                    .key("message")
                    .color(tone.fg)
                    .truncate()
                    .a11y_hidden(),
            ),
    )
}

pub(super) fn connection<'a>(s: &'a PhoneState, screen: &Screen) -> &'a Connection {
    let own = match screen {
        Screen::Run(_) => &s.run.connection,
        Screen::Chat => &s.chat_connection,
        _ => &Connection::Online,
    };
    if *own == Connection::Online {
        &s.connection
    } else {
        own
    }
}
