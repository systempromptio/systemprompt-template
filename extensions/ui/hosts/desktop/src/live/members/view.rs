//! The Messages page as the working pane draws it, from its state with the
//! lens its composer edits through.

use systemprompt_ui_views::business::{MessagesHost, messages_page};
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, TextEdit};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::frame::work::Place;

use super::super::LiveApp;
use super::messages;

const fn message_draft(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.members.messages.draft
}

const MESSAGES_HOST: MessagesHost<LiveApp> = MessagesHost {
    send: messages::intent,
    draft: message_draft,
};

#[must_use]
pub fn messages_body(app: &LiveApp, t: &'static Tokens, size: SizeClass, place: Place) -> El {
    let held = &app.members.messages;
    let mut model = held.model(app.locale, app.drive.open.is_some());
    model.place = place;
    messages_page(t, &model, &held.draft, MESSAGES_HOST, size)
}
