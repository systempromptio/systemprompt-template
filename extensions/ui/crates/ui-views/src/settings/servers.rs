//! The MCP servers section: every server the engine runs for the project,
//! each a row with its state as a dot, its name, where it is configured and
//! how it stands (its tool count once connected), and a failure's cause on
//! one line under it. The list follows the engine as a server's state
//! changes; the engine offers no reconnect or sign-in of its own, so the
//! rows are read only.

use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::strings::{self, Words};
use super::{ServerRow, ServerState, SettingsModel};
use crate::governance::{muted_line, touch_height};

const fn tone(state: &ServerState) -> Tone {
    match state {
        ServerState::Connecting => Tone::Info,
        ServerState::Connected { .. } => Tone::Success,
        ServerState::Failed { .. } => Tone::Danger,
        ServerState::NeedsSignIn => Tone::Warning,
        ServerState::Disabled => Tone::Neutral,
    }
}

fn server_row(
    t: &Tokens,
    (model, l): (&SettingsModel<'_>, Locale),
    r: &ServerRow,
    size: SizeClass,
) -> El {
    let s = &t.layout.space;
    let key = format!("server-{}", r.id.as_str());
    let words = strings::server_state(l, &r.state);
    let live = matches!(r.state, ServerState::Connecting) && !model.reduced_motion;
    let cause = match &r.state {
        ServerState::Failed { cause } => Some(
            typography::meta(t, size, cause.clone())
                .key(format!("{key}-cause"))
                .color(t.kit.c.danger.fg)
                .w_full()
                .wrap()
                .a11y_hidden(),
        ),
        _ => None,
    };
    // Why: the name holds one line so every row keeps one height, and a
    // failure's cause hangs under the name, on its leading edge.
    let text = col()
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .gap(s.xxs)
        .child(
            typography::body(t, size, r.name.clone())
                .key(format!("{key}-name"))
                .w_full()
                .min_w(s.none)
                .truncate(),
        )
        .children(cause);
    let stroke = row()
        .key(format!("{key}-line"))
        .w_full()
        .min_h(touch_height(t, size))
        .gap(s.sm)
        .center_y()
        .a11y_hidden()
        .child(
            StatusDot::new(format!("{key}-state"), tone(&r.state), words.clone())
                .pulse(live)
                .build(t),
        )
        .child(text)
        .child(
            typography::meta(t, size, strings::source_word(l, r.source))
                .key(format!("{key}-source")),
        )
        .child(typography::meta(t, size, words.clone()).key(format!("{key}-words")));
    let said = match &r.state {
        ServerState::Failed { cause } => {
            Words::ServerFailed.say(l, &[("state", &words), ("cause", cause)])
        },
        _ => words,
    };
    col()
        .key(key)
        .role("listitem")
        .label(strings::listed(l, &r.name, r.source, &said))
        .w_full()
        .px(s.sm)
        .py(s.xxs)
        .child(stroke)
}

pub(super) fn servers(t: &Tokens, (model, l): (&SettingsModel<'_>, Locale), size: SizeClass) -> El {
    let list = &model.catalog.servers;
    if list.is_empty() {
        return muted_line(t, "servers-empty", Words::NoServers.text(l), size);
    }
    let rows = list
        .iter()
        .map(|r| server_row(t, (model, l), r, size))
        .collect();
    let list = col()
        .key("servers")
        .role("list")
        .label(Words::Servers.text(l))
        .w_full()
        .children(super::layout::divided(t, "servers", rows));
    super::layout::card(t, "servers", None, vec![list])
}
