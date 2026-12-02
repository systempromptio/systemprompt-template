//! Scheduled's page in the centre: the list, a routine's detail, the form or
//! the credentials pane, each drawn by its own view over the window's state.

use systemprompt_ui_views::components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_views::components::glyphs;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, TextEdit, col};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::scheduled::credentials::credentials_pane;
use systemprompt_ui_views::scheduled::detail::scheduled_detail;
use systemprompt_ui_views::scheduled::form::routine_form;
use systemprompt_ui_views::scheduled::list::scheduled_list;
use systemprompt_ui_views::scheduled::strings::{ScheduledWords, word};
use systemprompt_ui_views::scheduled::{ScheduledHost, ScheduledIntent};

use super::super::LiveApp;
use super::{ScheduledPage, desks_draw, intent};

const fn search(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.scheduled.search
}

const HOST: ScheduledHost<LiveApp> = ScheduledHost {
    search,
    send: intent,
};

fn list(app: &LiveApp, t: &Tokens, size: SizeClass, layer: &mut Vec<El>) -> El {
    let mut model = app.scheduled.list();
    model.locale = app.locale;
    col()
        .w_full()
        .gap(t.layout.space.md)
        .child(desks_draw::heads(t, app))
        .children(desks_draw::cards(t, app, size))
        .child(scheduled_list(
            t,
            &model,
            (&app.scheduled.search, HOST),
            size,
            layer,
        ))
}

fn credentials(app: &LiveApp, t: &Tokens, size: SizeClass, layer: &mut Vec<El>) -> El {
    let mut pane = app.scheduled.credentials.clone();
    pane.locale = app.locale;
    let back = ButtonProps::new(
        "scheduled-credentials-back",
        word(app.locale, ScheduledWords::Back),
    )
    .kind(ButtonKind::Ghost)
    .glyph(&glyphs::CHEVRON_LEFT)
    .view(t, |s: &mut LiveApp| intent(s, ScheduledIntent::Back));
    col()
        .key("scheduled-credentials-page")
        .w_full()
        .gap(t.layout.space.md)
        .child(back)
        .child(credentials_pane::<LiveApp>(t, &pane, size, layer))
}

pub fn page(app: &LiveApp, t: &'static Tokens, size: SizeClass, layer: &mut Vec<El>) -> El {
    match &app.scheduled.page {
        ScheduledPage::List => list(app, t, size, layer),
        ScheduledPage::Detail(at) => match app.scheduled.detail_of(at, app.scheduled.load()) {
            Some(mut detail) => {
                detail.locale = app.locale;
                scheduled_detail(t, &detail, size, intent, layer)
            },
            None => list(app, t, size, layer),
        },
        ScheduledPage::Form => match &app.scheduled.form {
            Some(form) => routine_form::<LiveApp>(t, form, size, layer),
            None => list(app, t, size, layer),
        },
        ScheduledPage::Credentials => credentials(app, t, size, layer),
        ScheduledPage::Runs => desks_draw::runs(app, t, size),
        ScheduledPage::Run => desks_draw::run(app, t, size),
        ScheduledPage::Plans => desks_draw::plans(app, t, size),
    }
}
