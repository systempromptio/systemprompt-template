//! Scheduled on the phone: the section's pages drawn by the shared view at
//! the phone's size class, each press sent to the section through the
//! phone's port. The list is the root page; a schedule, the form and the
//! credentials are pushed over it, and while one is, the list stays drawn
//! under it. What a page opens (a confirmation, a picker) goes to the
//! overlay layer; a row's menu is a bottom sheet there.

pub(crate) mod words;

use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_sections::scheduled::{ScheduledIntent, ScheduledPage};
use systemprompt_ui_views::scheduled::list::{row_commands, row_menu_label};
use systemprompt_ui_views::scheduled::{scheduled_page, scheduled_root};

use self::words::ScheduledPhoneWords as W;
use super::overlay::Sheet;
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
        Screen::NewSchedule if s.scheduled.editing.is_some() => W::EditSchedule,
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
    scheduled_root::<PhoneState>(
        c.t,
        &s.scheduled,
        (c.size, send),
        (&mut unshown, Vec::new()),
    )
}

// Why: a row's menu on the phone is a sheet at the foot of the screen,
// listing the commands the shared list's menu lists.
fn row_menu(c: &Ctx<'_>, s: &PhoneState) {
    let open = s.scheduled.menu.as_ref();
    let shown = s.scheduled.shown();
    let Some(row) = open.and_then(|at| shown.iter().find(|row| &row.id == at)) else {
        return;
    };
    let close = |s: &mut PhoneState| send(s, ScheduledIntent::CloseMenu);
    let mut sheet = Sheet::new(
        format!("routine-{}-menu", row.id.as_str()),
        row_menu_label(row, s.locale),
        close,
    );
    for command in row_commands(row, s.locale) {
        sheet = if command.disabled {
            sheet.unavailable(c, command.key, command.label)
        } else {
            let intent = command.intent;
            sheet.action(c, command.key, command.label, move |s| {
                close(s);
                send(s, intent.clone());
            })
        };
    }
    c.overlay.sheet(c, s, sheet);
}

fn top(c: &Ctx<'_>, s: &PhoneState) -> El {
    if s.scheduled.page == ScheduledPage::List {
        row_menu(c, s);
    }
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
    states::scroll_page(c, s, "scheduled", W::Schedules.text(s.locale), vec![body])
}
