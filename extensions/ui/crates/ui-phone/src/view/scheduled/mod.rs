//! Scheduled on the phone: the section's pages drawn by the shared view at
//! the phone's size class, each press sent to the section through the
//! phone's port. The list is the root page; a schedule, the form and the
//! credentials are pushed over it, and while one is, the list stays drawn
//! under it. What a page opens (a row's menu, a confirmation, a picker)
//! goes to the overlay layer.

pub(crate) mod words;

use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_sections::scheduled::{ScheduledIntent, ScheduledPage};
use systemprompt_ui_views::scheduled::{scheduled_page, scheduled_root};

use self::words::ScheduledPhoneWords as W;
use super::{Ctx, states};
use crate::live::scheduled::row_ref;
use crate::route::Screen;
use crate::state::PhoneState;

fn send(s: &mut PhoneState, intent: ScheduledIntent) {
    s.scheduled_intent(intent);
}

// Why: The bar's title for one of Scheduled's pages.
pub(super) fn title(s: &PhoneState, screen: &Screen) -> String {
    let words = match screen {
        Screen::Schedule(id) => {
            return s
                .scheduled
                .row(&row_ref(id))
                .map_or_else(|| W::Schedule.text(s.locale).to_owned(), |r| r.name.clone());
        },
        Screen::NewSchedule => W::NewSchedule,
        Screen::ScheduleCredentials => W::Credentials,
        _ => W::Schedules,
    };
    words.text(s.locale).to_owned()
}

// Why: the list under a pushed page opens nothing: what the section has
// open belongs to the page on top, which draws it.
fn under(c: &Ctx<'_>, s: &PhoneState) -> El {
    let mut unshown = Vec::new();
    scheduled_root::<PhoneState>(c.t, &s.scheduled, (c.size, send), (&mut unshown, Vec::new()))
}

fn top(c: &Ctx<'_>, s: &PhoneState) -> El {
    let drawn = scheduled_page::<PhoneState>(
        c.t,
        &s.scheduled,
        (c.size, send),
        (&mut c.overlay.layer(), Vec::new()),
    );
    drawn.unwrap_or_else(|| under(c, s))
}

// Why: The page of one of Scheduled's screens.
pub(super) fn page(c: &Ctx<'_>, s: &PhoneState, screen: &Screen) -> El {
    let covered = *screen == Screen::Schedules && s.scheduled.page != ScheduledPage::List;
    let body = if covered { under(c, s) } else { top(c, s) };
    states::page(
        c,
        s,
        "scheduled",
        W::Schedules.text(s.locale),
        vec![body],
    )
}
