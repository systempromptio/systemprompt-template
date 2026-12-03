//! The Messages and Members destinations as the live window holds them, read
//! from the messaging member of the signed-in instance over
//! [`client::MembersClient`].
//!
//! Each keeps its own state, answers its page's presses
//! ([`messages::intent`], [`people::intent`]) and queues what needs the
//! instance as a [`MemberEffect`]; [`run`] carries it out on the tokio side
//! and the answer comes back as a [`MemberEvent`] the reducer hands to
//! [`heard`]. They open in the working pane like Drive and the Brain, listed
//! for a signed-in window; whether the instance serves the member is learnt
//! from its routes, and the page says so in place of its content.

pub mod client;
pub mod error;
pub mod extension;
pub mod ids;
pub mod messages;
pub mod messages_model;
pub mod messages_run;
pub mod palette;
pub mod people;
pub mod people_model;
pub mod people_run;
pub mod view;
pub mod wire_messages;
pub mod wire_people;

use systemprompt_harness::client::screen::destinations::DestinationAdmission;
use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::frame::Destination;
use systemprompt_ui_views::frame::work::DestinationView;
use systemprompt_ui_views::governance::PageLoad;

use super::{Event, LiveApp, work};
use error::MembersError;
pub use extension::{MembersExtension, MembersHandle};

pub const MESSAGES_ID: &str = "messages";
pub const MEMBERS_ID: &str = "members";

/// What the Messages and Members destinations ask the instance for.
#[derive(Debug, Clone)]
pub enum MemberEffect {
    Messages(messages::MessagesEffect),
    People(people::PeopleEffect),
}

/// What comes back from the instance.
#[derive(Debug, Clone)]
pub enum MemberEvent {
    Messages(messages::MessagesEvent),
    People(people::PeopleEvent),
}

/// The destinations this window holds.
#[derive(Debug, Default)]
pub struct MembersState {
    pub messages: messages::MessagesState,
    pub people: people::PeopleState,
}

// Why: a read that failed keeps what was shown and says why above it only
// when nothing was shown yet.
#[must_use]
pub fn read_failed(was: &PageLoad, cause: &MembersError) -> PageLoad {
    match was {
        PageLoad::Ready | PageLoad::Stale { .. } => was.clone(),
        _ => PageLoad::Failed {
            cause: cause.to_string(),
        },
    }
}

// Why: listed for a signed-in window; the instance's routes say whether
// it serves the member, in the page.
#[must_use]
pub fn admission(app: &LiveApp) -> DestinationAdmission {
    if app.needs_sign_in() {
        DestinationAdmission::Unstated
    } else {
        DestinationAdmission::Admitted
    }
}

#[must_use]
pub fn admitted(app: &LiveApp) -> bool {
    admission(app) == DestinationAdmission::Admitted
}

// Why: the sidebar's two rows, Members then Messages. Members carries no
// count; Messages carries its own unread count, read from the messaging
// member, never from the notifications feed.
#[must_use]
pub fn entries(app: &LiveApp) -> Vec<Destination> {
    if !admitted(app) {
        return Vec::new();
    }
    let unread = app.members.messages.unread;
    let row = |view: DestinationView, id: &str, icon, count| Destination {
        id: id.to_owned(),
        label: view.name_in(app.locale).to_owned(),
        icon,
        count,
        selected: work::shows(app, view),
        unavailable: None,
    };
    vec![
        row(
            DestinationView::Members,
            MEMBERS_ID,
            &kit_glyphs::PEOPLE,
            None,
        ),
        row(
            DestinationView::Messages,
            MESSAGES_ID,
            &kit_glyphs::CHAT,
            (unread > 0).then_some(unread),
        ),
    ]
}

pub fn heard(app: &mut LiveApp, event: MemberEvent) {
    match event {
        MemberEvent::Messages(event) => messages::heard(app, event),
        MemberEvent::People(event) => people::heard(app, event),
    }
}

pub async fn run(handle: MembersHandle, effect: MemberEffect) -> Event {
    let Some(client) = handle.client() else {
        return Event::Members(refused(effect));
    };
    let heard = match effect {
        MemberEffect::Messages(effect) => {
            MemberEvent::Messages(messages_run::run(&client, effect).await)
        },
        MemberEffect::People(effect) => MemberEvent::People(people_run::run(&client, effect).await),
    };
    Event::Members(heard)
}

// Why: with no instance followed, every read answers so at once.
fn refused(effect: MemberEffect) -> MemberEvent {
    let no = MembersError::NoInstance;
    match effect {
        MemberEffect::Messages(effect) => MemberEvent::Messages(messages_run::refused(effect, no)),
        MemberEffect::People(effect) => MemberEvent::People(people_run::refused(effect, no)),
    }
}
