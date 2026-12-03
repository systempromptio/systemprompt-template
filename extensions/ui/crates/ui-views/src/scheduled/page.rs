//! Scheduled drawn from its section.
//!
//! One entry for every host: the page the section shows (the list, a
//! routine's detail, the form or the credentials pane) at the host's size
//! class, each press sent back through the section's port, and the notice a
//! refused change left, with its stated reason, above the page.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col};
use systemprompt_ui_sections::scheduled::model::PageChrome;
use systemprompt_ui_sections::scheduled::{
    ScheduledIntent, ScheduledPage, ScheduledPort, ScheduledState,
};

use super::credentials::credentials_pane;
use super::detail::scheduled_detail;
use super::form::routine_form;
use super::list::scheduled_list_under;
use super::strings::{ScheduledWords, word};
use super::{Dispatch, ScheduledHost};

pub const SCHEDULED_NOTICE_KEY: &str = "scheduled-notice";
pub const SCHEDULED_CREDENTIALS_PAGE_KEY: &str = "scheduled-credentials-page";

fn search<P: ScheduledPort>(port: &mut P) -> &mut TextEdit {
    &mut port.scheduled().search
}

fn list<P: ScheduledPort + 'static>(
    t: &Tokens,
    state: &ScheduledState,
    (size, send): (SizeClass, Dispatch<P>),
    slots: (&mut Vec<El>, Vec<El>),
) -> El {
    let host = ScheduledHost {
        search: search::<P>,
        send,
    };
    scheduled_list_under(t, &state.list(), (&state.search, host), size, slots)
}

fn credentials<P: ScheduledPort + 'static>(
    t: &Tokens,
    state: &ScheduledState,
    (size, send): (SizeClass, Dispatch<P>),
    layer: &mut Vec<El>,
) -> El {
    let back = (state.chrome == PageChrome::InPage).then(|| {
        ButtonProps::new(
            "scheduled-credentials-back",
            word(state.locale, ScheduledWords::Back),
        )
        .kind(ButtonKind::Ghost)
        .glyph(&glyphs::CHEVRON_LEFT)
        .view(t, move |s: &mut P| send(s, ScheduledIntent::Back))
        .min_h(crate::frame::hit_target(t, size))
    });
    col()
        .key(SCHEDULED_CREDENTIALS_PAGE_KEY)
        .w_full()
        .gap(t.layout.space.md)
        .children(back)
        .child(credentials_pane::<P>(t, &state.credentials, size, layer))
}

// Why: a change that did not go through, said where the person is looking:
// what was not done and the reason the section states for it.
fn notice(t: &Tokens, state: &ScheduledState, size: SizeClass) -> Option<El> {
    let notice = state.notice?;
    Some(
        Callout::new(
            SCHEDULED_NOTICE_KEY,
            CalloutTone::Warning,
            notice.title.words().text(state.locale),
            notice.problem.text(state.locale),
        )
        .size_class(size)
        .build(t),
    )
}

fn shown<P: ScheduledPort + 'static>(
    t: &Tokens,
    state: &ScheduledState,
    cx: (SizeClass, Dispatch<P>),
    (layer, under_title): (&mut Vec<El>, Vec<El>),
) -> Option<El> {
    let (size, send) = cx;
    let page = match &state.page {
        ScheduledPage::List => list(t, state, cx, (layer, under_title)),
        ScheduledPage::Detail(_) => match state.detail() {
            Some(detail) => scheduled_detail(t, &detail, size, send, layer),
            None => list(t, state, cx, (layer, under_title)),
        },
        ScheduledPage::Form => match &state.form {
            Some(form) => routine_form::<P>(t, form, size, layer),
            None => list(t, state, cx, (layer, under_title)),
        },
        ScheduledPage::Credentials => credentials(t, state, cx, layer),
        ScheduledPage::Runs | ScheduledPage::Run | ScheduledPage::Plans => return None,
    };
    Some(page)
}

// Why: the list alone, whatever page the section shows: what a phone keeps
// drawn under a page pushed over it.
pub fn scheduled_root<P: ScheduledPort + 'static>(
    t: &Tokens,
    state: &ScheduledState,
    cx: (SizeClass, Dispatch<P>),
    slots: (&mut Vec<El>, Vec<El>),
) -> El {
    list(t, state, cx, slots)
}

// Why: `None` is a page the host draws itself (its runs and plans);
// `under_title` is what the host adds to the list under its title, and
// `send` is how a press reaches the section: its own `dispatch` unless the
// host wraps it.
pub fn scheduled_page<P: ScheduledPort + 'static>(
    t: &Tokens,
    state: &ScheduledState,
    cx: (SizeClass, Dispatch<P>),
    slots: (&mut Vec<El>, Vec<El>),
) -> Option<El> {
    let page = shown(t, state, cx, slots)?;
    Some(match notice(t, state, cx.0) {
        Some(notice) => col()
            .key("scheduled-page")
            .w_full()
            .gap(t.layout.space.md)
            .child(notice)
            .child(page),
        None => page,
    })
}
