//! The Members page's states in place of its rows: loading as skeleton rows,
//! a failed read as the callout with its retry, and an empty, denied or
//! offline directory as one muted line (offline with its retry).

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};

use super::common::action;
use super::strings::{BizWords as W, say, word};
use super::{MembersIntent, MembersLoad, MembersModel};
use crate::governance::{Failure, failed_in, muted_line, skeleton_rows_in, two_line_height};

const SKELETON_ROWS: usize = 6;

pub(super) fn state<S: 'static>(
    t: &Tokens,
    (model, l): (&MembersModel, Locale),
    send: fn(&mut S, MembersIntent),
    size: SizeClass,
) -> Option<El> {
    match &model.load {
        MembersLoad::Loading => Some(skeleton_rows_in(
            t,
            "members-loading",
            (SKELETON_ROWS, two_line_height(t, size)),
            t.kit.c.layer_01,
            l,
        )),
        MembersLoad::Failed { cause } => {
            let title = say(l, W::ReadFailed, &[("what", word(l, W::Members))]);
            let again = ButtonProps::new("members-retry", word(l, W::Retry))
                .kind(ButtonKind::Secondary)
                .view(t, move |s: &mut S| send(s, MembersIntent::Retry));
            let failure = Failure {
                key: "members-failed-read",
                title: &title,
                cause,
            };
            Some(failed_in(t, &failure, size, again, l))
        },
        MembersLoad::Empty => Some(muted_line(t, "members-empty", word(l, W::NoMembers), size)),
        MembersLoad::Denied => Some(muted_line(
            t,
            "members-denied",
            word(l, W::MembersDenied),
            size,
        )),
        MembersLoad::Offline => Some(
            col()
                .key("members-offline-state")
                .w_full()
                .child(muted_line(
                    t,
                    "members-offline",
                    word(l, W::MembersOffline),
                    size,
                ))
                .child(action(
                    t,
                    ("members-offline-retry", word(l, W::Retry)),
                    (ButtonKind::Secondary, false),
                    send,
                    MembersIntent::Retry,
                    size,
                )),
        ),
        MembersLoad::Ready => None,
    }
}
