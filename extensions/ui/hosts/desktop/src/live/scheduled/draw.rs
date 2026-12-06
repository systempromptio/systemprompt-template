//! Scheduled's page in the centre: the section's shown page drawn by the
//! shared view, with this window's page links and proposal cards under the
//! list's title, and the runs and plans pages this window draws itself.

use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::El;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::scheduled::scheduled_page;

use super::super::LiveApp;
use super::{ScheduledPage, desks_draw, intent};

pub fn page(app: &LiveApp, t: &'static Tokens, size: SizeClass, layer: &mut Vec<El>) -> El {
    match &app.scheduled.page {
        ScheduledPage::Runs => return desks_draw::runs(app, t, size),
        ScheduledPage::Run if super::cloud_chat::is_open(app) => {
            return super::cloud_chat::page(app, t, size);
        },
        ScheduledPage::Run => return desks_draw::run(app, t, size),
        ScheduledPage::Plans => return desks_draw::plans(app, t, size),
        _ => {},
    }
    let under_title = std::iter::once(desks_draw::heads(t, app, size))
        .chain(desks_draw::cards(t, app, size))
        .collect();
    scheduled_page::<LiveApp>(t, &app.scheduled, (size, intent), (layer, under_title))
        .unwrap_or_else(|| desks_draw::runs(app, t, size))
}
