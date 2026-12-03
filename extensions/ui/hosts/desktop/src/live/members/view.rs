//! The Messages and Members pages as the working pane draws them, from their
//! state with the lenses their fields edit through.

use systemprompt_ui_views::business::{
    MembersEdits, MembersHost, MessagesHost, members_page, messages_page,
};
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, TextEdit};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::frame::work::Place;

use super::super::LiveApp;
use super::{messages, people};

const fn message_draft(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.members.messages.draft
}

const fn member_search(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.members.people.search
}

const fn group_name(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.members.people.group_name
}

const MESSAGES_HOST: MessagesHost<LiveApp> = MessagesHost {
    send: messages::intent,
    draft: message_draft,
};

const MEMBERS_HOST: MembersHost<LiveApp> = MembersHost {
    send: people::intent,
    search: member_search,
    group_name,
};

#[must_use]
pub fn messages_body(app: &LiveApp, t: &'static Tokens, size: SizeClass, place: Place) -> El {
    let held = &app.members.messages;
    let mut model = held.model(
        app.locale,
        app.drive.open.is_some(),
        &app.members.people.members,
    );
    model.place = place;
    messages_page(t, &model, &held.draft, MESSAGES_HOST, size)
}

#[must_use]
pub fn members_body(app: &LiveApp, t: &'static Tokens, size: SizeClass, place: Place) -> El {
    let held = &app.members.people;
    let mut model = held.model(app.locale);
    model.place = place;
    let edits = MembersEdits {
        search: &held.search,
        group: &held.group_name,
    };
    members_page(t, &model, edits, MEMBERS_HOST, size)
}
