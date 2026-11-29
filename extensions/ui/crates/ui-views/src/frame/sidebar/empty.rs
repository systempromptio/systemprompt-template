//! The sidebar with no row to list: skeleton rows in the session row's own
//! frame while sessions load, else an empty state that offers its primary
//! action and names its key.

use systemprompt_harness::client::screen::sidebar::EmptyList;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};

use super::super::commands::command;
use super::super::{Dispatch, FrameIntent, SizeClass, strings};
use super::row::frame;

// Why: enough placeholder rows to fill the first screen of a session list
// without claiming more sessions than a new project tends to have.
const SKELETON_ROWS: usize = 8;

// Why: the share of the title slot each placeholder line takes, uneven so
// the column reads as titles of different lengths rather than a grid.
const SHARES: [f32; 4] = [0.7, 0.5, 0.85, 0.6];

pub(super) fn empty<S: 'static>(
    t: &Tokens,
    why: EmptyList,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let (title, body) = strings::empty(why);
    match why {
        EmptyList::Loading => skeleton(t, size),
        EmptyList::NoSessions => {
            let keys = command(FrameIntent::NewSession.command_id())
                .and_then(super::super::FrameCommand::keybind_label);
            EmptyState::new("sessions-empty", title)
                .description(strings::no_sessions_body(keys.as_deref()))
                .action(
                    ButtonProps::new("empty-new-session", strings::NEW_SESSION)
                        .kind(ButtonKind::Primary)
                        .view(t, move |state: &mut S| send(state, FrameIntent::NewSession)),
                )
                .build(t)
        },
        EmptyList::NoMatches => EmptyState::new("sessions-no-matches", title)
            .description(body)
            .action(
                ButtonProps::new("clear-search", strings::CLEAR_SEARCH)
                    .kind(ButtonKind::Secondary)
                    .view(t, move |state: &mut S| {
                        send(state, FrameIntent::ClearSearch)
                    }),
            )
            .build(t),
    }
}

fn skeleton(t: &Tokens, size: SizeClass) -> El {
    let s = &t.layout.space;
    let line = |i: usize| {
        let share = SHARES[i % SHARES.len()];
        frame(t, format!("skeleton-row-{i}"), 0, size).child(
            row()
                .key("title-slot")
                .grow(1.0)
                .child(
                    col().grow(share).child(
                        Skeleton::new(format!("skeleton-{i}"), strings::LOADING_SESSIONS)
                            .build(t)
                            .a11y_hidden(),
                    ),
                )
                .child(el().grow(1.0 - share)),
        )
    };
    col()
        .key("sessions-loading")
        .role("status")
        .label(strings::LOADING_SESSIONS)
        .busy(true)
        .w_full()
        .pt(s.sm)
        .px(s.xs)
        .children((0..SKELETON_ROWS).map(line))
}
