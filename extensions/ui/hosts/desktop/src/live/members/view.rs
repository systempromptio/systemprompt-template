//! The Messages and Members pages as the working pane draws them, from their
//! state with the lenses their fields edit through.

use systemprompt_ui_views::business::{
    MembersEdits, MembersHost, MessagesEdits, MessagesHost, members_page, messages_page,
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

const fn message_group_name(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.members.messages.group_name
}

const fn message_opening(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.members.messages.opening
}

const fn message_search(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.members.messages.search
}

const fn people_search(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.members.people.search
}

const fn people_group_name(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.members.people.group_name
}

const MEMBERS_HOST: MembersHost<LiveApp> = MembersHost {
    send: people::intent,
    search: people_search,
    group_name: people_group_name,
};

const MESSAGES_HOST: MessagesHost<LiveApp> = MessagesHost {
    send: messages::intent,
    draft: message_draft,
    name: message_group_name,
    opening: message_opening,
    search: message_search,
};

#[must_use]
pub fn messages_body(app: &LiveApp, t: &'static Tokens, size: SizeClass, place: Place) -> El {
    let held = &app.members.messages;
    let knows = |id: &str| {
        systemprompt_engine::store::SessionId::parse(id).is_ok_and(|s| app.sessions.contains(&s))
    };
    let mut model = held.model_in(app.locale, app.drive.open.is_some(), &knows);
    model.place = place;
    let edits = MessagesEdits {
        draft: &held.draft,
        name: &held.group_name,
        opening: &held.opening,
        search: &held.search,
    };
    messages_page(t, &model, edits, MESSAGES_HOST, size)
}

#[must_use]
pub fn members_body(app: &LiveApp, t: &'static Tokens, size: SizeClass, place: Place) -> El {
    let held = &app.members.people;
    let edits = MembersEdits {
        search: &held.search,
        group: &held.group_name,
    };
    members_page(
        t,
        &people::model(app, app.locale, place),
        edits,
        MEMBERS_HOST,
        size,
    )
}
