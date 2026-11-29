//! The sidebar with no row to list: skeleton rows in the final row shape while
//! sessions load, else an empty state that offers its primary action.

use systemprompt_harness::client::screen::sidebar::EmptyList;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};

use super::super::size::SizeClass;
use super::super::{Dispatch, FrameIntent, strings};

// Why: enough placeholder rows to fill the first screen of a session list
// without claiming more sessions than a new project tends to have.
const SKELETON_ROWS: usize = 6;

pub(super) fn empty<S: 'static>(
    t: &Tokens,
    why: EmptyList,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let (title, body) = strings::empty(why);
    match why {
        EmptyList::Loading => skeleton(t, size),
        EmptyList::NoSessions => EmptyState::new("sessions-empty", title)
            .description(body)
            .action(
                ButtonProps::new("empty-new-session", strings::NEW_SESSION)
                    .kind(ButtonKind::Primary)
                    .view(t, move |state: &mut S| send(state, FrameIntent::NewSession)),
            )
            .build(t),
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
    let height = size.row_height(t);
    let line = |i: usize| {
        row()
            .key(format!("skeleton-row-{i}"))
            .w_full()
            .min_h(height)
            .px(s.sm)
            .center_y()
            .child(
                Skeleton::new(format!("skeleton-{i}"), strings::LOADING_SESSIONS)
                    .build(t)
                    .a11y_hidden(),
            )
    };
    col()
        .key("sessions-loading")
        .role("status")
        .label(strings::LOADING_SESSIONS)
        .busy(true)
        .w_full()
        .children((0..SKELETON_ROWS).map(line))
}
